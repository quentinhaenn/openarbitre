---
title: "Knowledge graph v2: traversal"
subtitle: "Chantier 3, memory v2. Revision 3: standard weighted path automata."
geometry: "a4paper, margin=18mm"
mainfont: "Helvetica Neue"
monofont: "Menlo"
fontsize: 10pt
header-includes:
  - \usepackage{algorithm}
  - \usepackage{algpseudocode}
  - \algrenewcommand\algorithmicrequire{\textbf{Input:}}
  - \algrenewcommand\algorithmicensure{\textbf{Output:}}
---

# 1. What is traversed, and for whom

| Read | Caller | Shape |
|---|---|---|
| `neighbourhood(n, hops)` | any principal | stored nodes around `n`, every relation, both directions |
| `context_for(anchors, k)` | agents (prompt pack, `code.slice`) | the $k$ most relevant stored nodes for a set of code anchors |
| `lineage(d)` | any principal | why a decision exists: its ancestry |
| `validate(batch)` | the store, at write and after a merge | constraint checks of section 7 |

Every read is bounded by a result budget $k$ and never returns an edge the caller may not read (INV-KG-4).

Notation: $V$ stored nodes, $E$ stored triples, $R(c)$ the scopes caller $c$ may read, $\mathcal{A} = (Q, \Sigma, \delta, I, F, w, \lambda)$ the automaton of a usage (section 3).

# 2. Data structures

## 2.1 Facts and index

Triples are facts: records of the store's write log, synced between devices, identified by text ids. Traversal never reads them; it reads an **index** derived from them, kept by the store in its own database and updated **in the same transaction as the write**, like the store's full-text and facet indexes. It is never stale and needs no catch-up. Because it is derived and local, it may use local integers and cache derived values (`head`) without breaking INV-KG-11, which forbids derived states among facts. The module reads it through a foundation port (`next(bucket, after)`, `head(node)`), with an in-memory version for tests; the algorithms stay in the module.

```sql
CREATE TABLE key (                     -- interning: one local integer per text id
  k    INTEGER PRIMARY KEY,            -- rowid alias, assigned locally
  text TEXT NOT NULL UNIQUE            -- stored id, or referenced id 'sym:..', 'file:..', ..
);

CREATE TABLE node (                    -- stored nodes only
  k     INTEGER PRIMARY KEY,           -- key.k
  class INTEGER NOT NULL,
  scope INTEGER NOT NULL,              -- key.k of `env:<e>` or `project:<p>`
  head  INTEGER NOT NULL               -- active head of its supersedes chain
) WITHOUT ROWID;

CREATE TABLE adj (                     -- one row per (triple, direction)
  node        INTEGER NOT NULL,        -- the end we stand on
  scope_other INTEGER NOT NULL,
  rel         INTEGER NOT NULL,
  dir         INTEGER NOT NULL,        -- 0 out (node is subject), 1 in
  class_other INTEGER NOT NULL,
  at_l        INTEGER NOT NULL,        -- HLC stamp of the triple: physical part
  at_c        INTEGER NOT NULL,        --                          logical part
  other       INTEGER NOT NULL,
  PRIMARY KEY (node, scope_other, rel, dir, class_other, at_l DESC, at_c DESC, other)
) WITHOUT ROWID;
```

- **`WITHOUT ROWID`**: rows are stored in the primary-key B-tree itself, in key order. A lookup is one descent instead of two (index, then table), and the key columns are not stored twice.
- **Integers**: text ids from the write log and from the sources are interned once into `key`. The index compares integers and its pages hold many more rows. Integers are local to a device; facts keep their text ids, so sync is unaffected.
- **No foreign key on `other`**: codegraph keeps no row per symbol (its cache holds one serialized index per file content, keyed by blob hash), the specs are files of the repository, the plan is the write log; so a referenced end has no row to point at. And the model requires a reference to keep its target's identity after the target disappears (state *unresolved*), which `ON DELETE SET NULL` would erase. Integrity is checked on facts at write (section 7).
- **Referenced ids are prefixed** (`sym:<repo>:<symbol_id>`, `file:<repo>:<path>`, `repo:`, `slot:`, `spec:`, `project:`), so a directory `file:r1:src/` is one range scan on `key.text`.

## 2.2 Buckets

A **bucket** is the set of rows sharing `(node, scope_other, rel, dir, class_other)`. Its rows are contiguous and sorted by recency of the triple, newest first, then by `other`. That order is the tie-break among neighbours of equal cost: the most recent link first, deterministic across devices since HLC stamps are.

A step reads only the buckets whose `scope_other` is in $R(c)$. An edge the caller may not read is never enumerated: INV-KG-4 holds by construction, at no cost.

\begin{algorithm}[H]
\caption{Advance in a bucket}
\begin{algorithmic}[1]
\Require bucket $b = (u, s, r, d, \kappa)$, position $p$ (a row of $b$) or $\bot$
\Ensure the row of $b$ that follows $p$ in key order, or $\bot$
\Function{Next}{$b, p$}
  \State \Return the first row of $b$ strictly after $p$ \Comment{one B-tree descent: $O(\log E)$}
\EndFunction
\end{algorithmic}
\end{algorithm}

## 2.3 Active heads

`supersedes` is functional and inverse functional (INV-KG-8), so its triples form disjoint chains. `node.head` maps every version to the active head of its chain. A walk reaching an old version continues at its head and reports the head. The rows of every version of a chain are indexed under the chain's active head (`adj.node` is the head of the end we stand on), so the walk sees the triples of the whole chain: a triple written against an old version keeps its meaning, and no fact is copied or rewritten. A `supersedes` write updates `head` along the chain and re-keys the rows of the superseded versions to the new head: $O(\text{rows of the chain})$, once, at write.

# 3. Usages as weighted path automata

A usage says which paths of the graph matter, as a regular expression over edge labels; its automaton is that expression compiled. The formalism is the standard one of regular path queries, with costs.

## 3.1 Definitions

**Alphabet.** A letter is one step: $\sigma = (r, d, \kappa) \in \Sigma = \text{Rel} \times \{\text{out}, \text{in}\} \times \text{Class}$, relation $r$ followed in direction $d$ towards a node of class $\kappa$. We write $r_{\kappa}$ for $(r, \text{out}, \kappa)$ and $r^{-}_{\kappa}$ for $(r, \text{in}, \kappa)$; a set of classes as subscript stands for the union of the letters.

**Labelled graph.** For caller $c$, $G_c$ has an arc $u \xrightarrow{(r, d, \kappa)} v$ when a triple joins $u$ and $v$ by $r$ in direction $d$, $v$ has class $\kappa$, and the scope of $v$ is in $R(c)$. This is exactly the content of the readable buckets of section 2.2.

**Automaton.** $\mathcal{A} = (Q, \Sigma, \delta, I, F, w, \lambda)$:

- $Q$ a finite set of states;
- $\delta \subseteq Q \times \Sigma \times Q$ the transitions, $w : \delta \to \mathbb{R}_{\ge 0}$ their costs;
- $I \subseteq Q$ the initial states, $F \subseteq Q$ the **accepting** states;
- $\lambda : F \to \text{Reason}$ the label reported with a node accepted in that state (`symbol`, `file`, `ancestor`, `conflict`, ...).

**Product graph.** $G_c \times \mathcal{A}$ has the vertices $(v, q)$ and an arc $(u, q) \to (v, q')$ of cost $w(t)$ for each $t = (q, \sigma, q') \in \delta$ with $u \xrightarrow{\sigma} v$ in $G_c$.

**Answer.** For seeds $S \subseteq \text{Node} \times I$, the score of a node $v$ is the least cost of a path in the product from a seed to some $(v, f)$, $f \in F$; $\lambda(f)$ is reported for the cheapest such $f$. A usage returns the $k$ nodes of least score, ties broken by recency then id.

A state with no outgoing transition ends the walk there. So "`contradicts` is terminal" is not a rule of the algorithm: it is the state `Conflict`, accepting, with no outgoing transition. Every node may be crossed, referenced ones included; how far a walk goes through a shared symbol, file or concept is set by costs. Section 4 shows that crossing a node of any degree costs only what the budget needs.

## 3.2 `lineage(d)`

$$\big(\textit{derives\_from}_{\text{Decision}}\big)^{*} \cdot \big(\varepsilon \mid \textit{answers}_{\text{Question}} \mid \textit{motivates}^{-}_{\text{Finding}}\big)$$

States $\{\text{Start}, \text{Anc}, \text{Q}, \text{M}\}$, $I = \{\text{Start}\}$, $F = \{\text{Anc}, \text{Q}, \text{M}\}$; every transition costs 1; $\text{Anc}$ loops on $\textit{derives\_from}$. Finite by INV-KG-8 (acyclic).

## 3.3 `neighbourhood(n, hops)`

$$\Sigma^{\le \textit{hops}}, \quad \textit{hops} \in [0, 3]$$

States $\{0, \dots, \textit{hops}\}$, $I = \{0\}$, $F = \{1, \dots, \textit{hops}\}$, a transition $i \xrightarrow{\sigma} i+1$ of cost 1 for every letter. With $\textit{hops} = 0$, $F$ is empty and the answer is empty: the node itself is read by `read`, not by this walk. `derives_from` is not followed transitively here.

## 3.4 `context`: what an agent should know before touching these anchors

![Usage `context`: accepting states are reported](context.png)

$I = \{\text{Seed}\}$; $F = Q \setminus \{\text{Seed}, \text{Anchor}\}$. Class sets: $K_1 = \{\text{Decision, Finding, Hypothesis}\}$, $K_2 = \{\text{Finding, Hypothesis}\}$, $K_3 = \{\text{Decision, Convention}\}$, $K_*$ every stored class; $r^{\pm}$ stands for $r \mid r^{-}$. Cost $w_0$: 0 from a Symbol seed, 1 from a File or Repository seed.

| From | Letter | Cost | To | $\lambda$ of the target |
|---|---|---|---|---|
| Seed | $\textit{concerns}^{-}_{K_1}$ | $w_0$ | Hit | `symbol` or `file` |
| Seed | $\textit{applies\_to}^{-}_{\text{Convention}}$ | 1 | Applies | `convention` |
| Hit | $\textit{about}_{\text{Decision}}$ | 1 | Hit | `about` |
| Hit | $\textit{motivates}_{\text{Decision}}$ | 1 | Hit | `motivated` |
| Hit, Why | $\textit{about}^{-}_{K_2}$ | 1 | Hit | `about` |
| Hit | $\textit{derives\_from}_{\text{Decision}}$ | 2 | Why | `ancestor` |
| Why | $\textit{derives\_from}_{\text{Decision}}$ | 2 | Why | `ancestor` |
| Hit, Why | $\textit{motivates}^{-}_{\text{Finding}}$ | 2 | Motive | `motive` |
| Hit | $\textit{complements}^{\pm}_{\text{Decision}}$ | 2 | Compl | `complement` |
| Hit, Why | $\textit{contradicts}^{\pm}_{\text{Decision}}$ | 1 | Conflict | `conflict` |
| Hit | $\textit{violates}_{\text{SpecItem}}$ | 1 | Spec | `violates` |
| Hit | $\textit{concerns}_{\text{CodeAnchor}}$ | 0 | Anchor | (not accepting) |
| Anchor | $\textit{concerns}^{-}_{K_1}$ | 3 | Sibling | `same code` |
| Hit | $\textit{uses}_{\text{Concept}}$ | 1 | Concept | `concept` |
| Concept | $\textit{defines}^{-}_{K_3}$ | 1 | Def | `definition` |
| Concept | $\textit{uses}^{-}_{K_*}$ | 3 | Sibling | `same concept` |

States without a row as source (Applies, Motive, Compl, Conflict, Spec, Sibling, Def) have no outgoing transition: the walk stops there.

**Worked example** (graph of figure 3 of the model): `f1 concerns sym:with_checkout`, `f1 motivates d2`, `d2 derives_from d1`; seed $(\texttt{sym:with\_checkout}, \text{Seed})$.

1. $\textit{concerns}^{-}_{\text{Finding}}$ reaches $(f1, \text{Hit})$ at cost 0: $f1$ reported, `symbol`.
2. $\textit{motivates}_{\text{Decision}}$ reaches $(d2, \text{Hit})$ at cost 1: $d2$ reported, `motivated`.
3. $\textit{derives\_from}_{\text{Decision}}$ reaches $(d1, \text{Why})$ at cost 3: $d1$ reported, `ancestor`.

Result $[f1\,(0), d2\,(1), d1\,(3)]$. Without the transition of step 2 (absent from revision 2), the walk stopped at $f1$: the decision this finding motivated was never reached.

# 4. Best-first search with lazy successors

A breadth-first walk cut at $k$ results keeps an arbitrary part of its last frontier. A best-first walk with non-negative costs reports nodes by increasing path cost, so **the first $k$ reported nodes are exactly the $k$ cheapest**, ties broken by recency then id.

Reading every neighbour of a node would still cost its full degree. Instead a bucket enters the heap as a **cursor**: all its rows lead to the same next state at the same cost, and they are sorted in tie-break order, so the bucket's next row is always its best remaining candidate. Popping a cursor yields that row and pushes the cursor back, advanced by one. A bucket is read only as far as the search needs.

\begin{algorithm}[H]
\caption{Best-first search on the product graph}
\begin{algorithmic}[1]
\Require caller $c$, automaton $\mathcal{A}$, seeds $S \subseteq \text{Node} \times I$, budget $k$
\Ensure up to $k$ triples $(v, g, \ell)$: node, score, reason $\lambda$; ordered by $(g, \text{recency}, \text{id})$
\Function{Search}{$c, \mathcal{A}, S, k$}
  \State $H \gets$ min-heap of entries keyed by $(g, -\textit{at}, \textit{id})$
  \State $\textit{Settled} \gets \emptyset$; \quad $\textit{Seen} \gets \emptyset$; \quad $\textit{Out} \gets [\,]$
  \For{$(x, q) \in S$} \State \textsc{Push}$(H, \textsc{Node}(0, x, q))$ \EndFor
  \While{$H \neq \emptyset$ \textbf{and} $|\textit{Out}| < k$}
    \State $e \gets \textsc{Pop}(H)$
    \If{$e = \textsc{Cursor}(g, b, p, q')$} \Comment{$p$: current row of bucket $b$}
      \State $p' \gets \textsc{Next}(b, p)$
      \If{$p' \neq \bot$} \State \textsc{Push}$(H, \textsc{Cursor}(g, b, p', q'))$ \EndIf
      \State $e \gets \textsc{Node}(g, p.\textit{other}, q')$
    \EndIf
    \State $\textsc{Node}(g, v, q) \gets e$; \quad $v \gets \textit{head}(v)$ \Comment{section 2.3}
    \If{$(v, q) \in \textit{Settled}$} \textbf{continue} \EndIf
    \State $\textit{Settled} \gets \textit{Settled} \cup \{(v, q)\}$ \Comment{$g$ is the cheapest cost of $(v, q)$}
    \If{$q \in F$ \textbf{and} $v \notin \textit{Seen}$}
      \State append $(v, g, \lambda(q))$ to $\textit{Out}$; \quad $\textit{Seen} \gets \textit{Seen} \cup \{v\}$
    \EndIf
    \For{$t = (q, (r, d, \kappa), q'') \in \delta$, \ $s \in R(c)$} \Comment{none if $q$ has no outgoing transition}
      \State $b \gets (v, s, r, d, \kappa)$; \quad $p \gets \textsc{Next}(b, \bot)$ \Comment{readable buckets only}
      \If{$p \neq \bot$} \State \textsc{Push}$(H, \textsc{Cursor}(g + w(t), b, p, q''))$ \EndIf
    \EndFor
  \EndWhile
  \State \Return $\textit{Out}$
\EndFunction
\end{algorithmic}
\end{algorithm}

**Correctness.** A cursor's key is the key of its best remaining row, and costs are non-negative, so entries leave the heap in non-decreasing key order, as in Dijkstra's algorithm. Each pair $(v, q)$ is settled at its cheapest cost; each node is reported once, at its cheapest accepting state, which is its score (section 3.1). The first $k$ reported nodes are the $k$ cheapest, whatever share of a bucket is already reported or of a class not reported.

**Termination.** Each pair settles once; each cursor advances strictly inside a finite bucket.

## 4.1 Complexity

Let $B = \max_q |\{t \in \delta : t \text{ leaves } q\}|$ be the number of buckets a state opens per readable scope, $P$ the pairs settled, $D$ the pops that find their pair already settled (a node reached again by another path), and $|H| \le P \cdot B \cdot |R(c)|$.

$$O\big((P + D) \cdot B \cdot |R(c)| \cdot (\log E + \log |H|)\big), \qquad P \le k \cdot |Q| + |S|.$$

No term in $V$ and none in the degree of any node: a node of degree $10^5$ crossed by the walk costs one seek per bucket opened plus one per row actually consumed. $D$ is the only term not bounded by $k$; it counts re-arrivals inside the explored region. A breadth-first walk pays instead the full degree of every node it visits.

# 5. `context_for`

\begin{algorithm}[H]
\caption{Context for a set of code anchors}
\begin{algorithmic}[1]
\Require caller $c$, symbols $Sy$, files $F$, directories $Di$, project $p$, budget $k \le 50$
\Ensure up to $k$ picks $(v, \textit{reason}, \textit{freshness})$
\Function{ContextFor}{$c, Sy, F, Di, p, k$}
  \State $S \gets \{(\texttt{sym:}x, \text{Seed}) : x \in Sy\} \cup \{(\texttt{file:}x, \text{Seed}) : x \in F\}$ \Comment{$Sy$ computed by codegraph}
  \For{$d \in Di$} \State $S \gets S \cup \{(y, \text{Seed}) : y \in \textsc{RangeScan}(\textit{key.text}, \texttt{file:}d)\}$ \EndFor
  \State $S \gets S \cup \{(\texttt{project:}p, \text{Seed})\}$
  \State $\textit{Out} \gets \textsc{Search}(c, \mathcal{A}_{\text{context}}, S, k)$
  \State \Return $[(v, \ell, \textsc{Freshness}(v)) : (v, g, \ell) \in \textit{Out}]$ \Comment{$O(k \cdot a)$ codegraph lookups}
\EndFunction
\end{algorithmic}
\end{algorithm}

`Freshness` compares, for each code anchor of a pick, its current hash in codegraph with the pick's `revision` annotation. It reports and never reorders: the search itself performs no codegraph I/O. Codegraph's own relations (`calls`, `imports`, ...) are not walked here: the caller asks codegraph for the impacted symbols and passes them as seeds.

# 6. Search with inheritance

Not a walk: full-text search on the statements of the scopes in $R(c)$, one list ordered by `(rank, id)`, paged by the `(rank, id)` of the last row returned. Both keys are total, so pages neither repeat nor skip a row.

# 7. Validation

Checks on single facts (classes, polarity, scopes) run in the module before the write. Checks that need the graph run **inside the write's transaction**, during the index update, against the committed state: the constraints are declared per relation as data (acyclic, functional, inverse functional, at most one active in), so the store checks them without knowing the model. A local write that violates one is rolled back whole: no race between check and write. A write received by a merge cannot be refused without blocking sync: it is kept, and the violation is returned to the module, which writes one `Question` (as `system`, id = hash of the sorted conflicting triple ids, so two devices merging the same writes produce the same Question) that `raises` the nodes involved.

\begin{algorithm}[H]
\caption{Acyclicity of a relation on insertion}
\begin{algorithmic}[1]
\Require new triple $(s, r, o)$ with $r$ acyclic (\texttt{derives\_from}, \texttt{refines}, \texttt{supersedes})
\Ensure \textbf{true} iff adding it closes a cycle
\Function{ClosesCycle}{$s, r, o$}
  \State $\textit{stack} \gets [o]$; \quad $\textit{seen} \gets \{o\}$
  \While{$\textit{stack} \neq [\,]$}
    \State $x \gets \textsc{Pop}(\textit{stack})$
    \If{$x = s$} \Return \textbf{true} \EndIf
    \For{each row of the buckets $(x, \cdot, r, \text{out}, \cdot)$ with $y = \textit{other} \notin \textit{seen}$} \Comment{all scopes}
      \State $\textit{seen} \gets \textit{seen} \cup \{y\}$; \quad \textsc{Push}$(\textit{stack}, y)$
    \EndFor
  \EndWhile
  \State \Return \textbf{false}
\EndFunction
\end{algorithmic}
\end{algorithm}

Cost $O(|\text{reach}_r(o)| \cdot \log E)$; for `supersedes` the reach is one chain.

| Check | Algorithm | Cost |
|---|---|---|
| domain and range | class of both ends | $O(\log E)$ |
| acyclic `derives_from`, `refines`, `supersedes` | \textsc{ClosesCycle} | $O(\lvert\text{reach}\rvert \log E)$ |
| `supersedes` functional and inverse functional | one `out` and one `in` bucket non-empty | $O(\log E)$ |
| one active `answers` per Question; one active `defines` per Concept | first two rows of the `in` bucket, active heads only | $O(\log E)$ |
| `confirms` and `refutes` on one Hypothesis | both `in` buckets non-empty | $O(\log E)$ |
| `violates` from a negative Finding; Finding has `concerns` | node attribute; one bucket | $O(\log E)$ |
| no triple across projects or environments | compare the two scopes | $O(1)$ |

# 8. Settled with the pilot

1. Costs in table 3.4 are a first guess, tuned with use; they order results and change no correctness property.
2. Recency in the bucket key is the triple's stamp (when the link was written).
3. `head` is a derived value cached in the local index, allowed because the index is not a fact.
4. The codegraph cache and this index stay in separate local databases (rebuild by file deletion); no foreign key between them, since codegraph has no row per symbol.
