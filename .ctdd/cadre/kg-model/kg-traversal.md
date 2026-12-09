---
title: "Knowledge graph v2: traversal"
subtitle: "Chantier 3, memory v2. Revision 2, after the pilot's review."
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

Notation: $V$ stored nodes, $E$ stored triples, $R(c)$ the scopes caller $c$ may read, $\mathcal{A} = (Q, \Delta, \textit{emit}, \textit{cont})$ the automaton of a usage (section 3).

# 2. Data structures

## 2.1 Facts and index

Triples are facts: records of the store's write log, synced between devices, identified by text ids. Traversal never reads them; it reads a **local index** derived from them and rebuildable at any time. Because the index is derived and local, it may use local integers and cache derived values (`head`) without breaking INV-KG-11, which forbids derived states among facts.

```sql
CREATE TABLE key (                     -- interning: one local integer per text id
  k    INTEGER PRIMARY KEY,            -- rowid alias, assigned locally
  text TEXT NOT NULL UNIQUE            -- stored id, or referenced id 'sym:..', 'file:..', ..
);

CREATE TABLE node (                    -- stored nodes only
  k     INTEGER PRIMARY KEY,           -- key.k
  class INTEGER NOT NULL,
  scope INTEGER NOT NULL,              -- key.k of the project, 0 = environment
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

`supersedes` is functional and inverse functional (INV-KG-8), so its triples form disjoint chains. `node.head` maps every version to the active head of its chain. A walk reaching an old version continues at its head and reports the head; a triple written against an old version keeps its meaning without being rewritten. A `supersedes` write updates `head` along one chain: $O(\text{chain length})$.

# 3. Usages as path automata

A usage is an automaton $\mathcal{A} = (Q, \Delta, \textit{emit}, \textit{cont})$:

- $\Delta \subseteq Q \times \text{Rel} \times \{\text{out}, \text{in}\} \times 2^{\text{Class}} \times \mathbb{R}_{\ge 0} \times Q$: a transition $(q, r, d, K, w, q')$ follows relation $r$ in direction $d$ towards a node of a class in $K$, at cost $w$;
- $\textit{emit}(q) \subseteq \text{Class}$: classes reported when reached in state $q$;
- $\textit{cont}(q)$: whether the walk continues from $q$.

The walk runs on the product graph $(\text{node}, \text{state})$. Every node may be crossed, referenced ones included; how far a walk goes through a shared symbol, file or concept is set by costs, not by a structural ban. Section 4 shows that crossing a node of any degree costs only what the budget needs. One rule holds for every usage: **`contradicts` is terminal** (the contradicting node is reported, flagged, and not expanded).

![Usage `context`](context.png)

## 3.1 `context`: what an agent should know before touching these anchors

| From | Step | Towards | Cost | To | Emit | Continue |
|---|---|---|---|---|---|---|
| Seed | `concerns` in | Decision, Finding, Hypothesis | 0 from a Symbol, 1 from a File or Repository | Hit | yes | yes |
| Seed | `applies_to` in | Convention | 1 | Applies | yes | no |
| Hit | `derives_from` out | Decision | 2 | Why | yes | yes |
| Why | `derives_from` out | Decision | 2 | Why | yes | yes |
| Hit, Why | `about` in | Finding, Hypothesis | 1 | Hit | yes | yes |
| Hit, Why | `motivates` in | Finding | 2 | Motive | yes | no |
| Hit | `complements` both | Decision | 2 | Compl | yes | no |
| Hit, Why | `contradicts` both | Decision | 1 | Conflict | yes, flagged | no |
| Hit | `violates` out | SpecItem | 1 | Spec | yes | no |
| Hit | `concerns` out | CodeAnchor | 0 | Anchor | no | yes |
| Anchor | `concerns` in | Decision, Finding, Hypothesis | 3 | Sibling | yes | no |
| Hit | `uses` out | Concept | 1 | Concept | yes | yes |
| Concept | `defines` in | Decision, Convention | 1 | Def | yes | no |
| Concept | `uses` in | any stored class | 3 | Sibling | yes | no |

`derives_from` is followed transitively in `context` (state Why loops) and in `lineage`, not in `neighbourhood`.

## 3.2 `lineage(d)` and `neighbourhood(n, hops)`

`lineage`: `derives_from` out (cost 1, loop), `answers` out (cost 1, report the Question, stop), `motivates` in (cost 1, report the Finding, stop). Finite by INV-KG-8.

`neighbourhood`: every relation, both directions, cost 1 per step, $\textit{hops} \in [0, 3]$, i.e. states $0..\textit{hops}$.

# 4. Best-first search with lazy successors

A breadth-first walk cut at $k$ results keeps an arbitrary part of its last frontier. A best-first walk with non-negative costs reports nodes by increasing path cost, so **the first $k$ reported nodes are exactly the $k$ cheapest**, ties broken by recency then id.

Reading every neighbour of a node would still cost its full degree. Instead a bucket enters the heap as a **cursor**: all its rows lead to the same next state at the same cost, and they are sorted in tie-break order, so the bucket's next row is always its best remaining candidate. Popping a cursor yields that row and pushes the cursor back, advanced by one. A bucket is read only as far as the search needs.

\begin{algorithm}[H]
\caption{Best-first search on the product graph}
\begin{algorithmic}[1]
\Require caller $c$, automaton $\mathcal{A}$, seeds $S \subseteq \text{Node} \times Q$, budget $k$
\Ensure up to $k$ triples $(v, g, q)$: node, path cost, state reached; ordered by $(g, \text{recency}, \text{id})$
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
    \If{$\textit{class}(v) \in \textit{emit}(q)$ \textbf{and} $v \notin \textit{Seen}$}
      \State append $(v, g, q)$ to $\textit{Out}$; \quad $\textit{Seen} \gets \textit{Seen} \cup \{v\}$
    \EndIf
    \If{\textbf{not} $\textit{cont}(q)$} \textbf{continue} \EndIf
    \For{$(q, r, d, K, w, q'') \in \Delta$, \ $s \in R(c)$, \ $\kappa \in K$}
      \State $b \gets (v, s, r, d, \kappa)$; \quad $p \gets \textsc{Next}(b, \bot)$ \Comment{readable buckets only}
      \If{$p \neq \bot$} \State \textsc{Push}$(H, \textsc{Cursor}(g + w, b, p, q''))$ \EndIf
    \EndFor
  \EndWhile
  \State \Return $\textit{Out}$
\EndFunction
\end{algorithmic}
\end{algorithm}

**Correctness.** A cursor's key is the key of its best remaining row, and costs are non-negative, so entries leave the heap in non-decreasing key order, as in Dijkstra's algorithm. Each pair $(v, q)$ is settled at its cheapest cost; each node is reported once, at its cheapest reporting state. The first $k$ reported nodes are the $k$ cheapest, whatever share of a bucket is already reported or of a class not reported.

**Termination.** Each pair settles once; each cursor advances strictly inside a finite bucket.

## 4.1 Complexity

Let $B = \max_q |\{(r, d, \kappa)\}|$ be the number of buckets a state opens per readable scope, $P$ the pairs settled, $D$ the pops that find their pair already settled (a node reached again by another path), and $|H| \le P \cdot B \cdot |R(c)|$.

$$O\big((P + D) \cdot B \cdot |R(c)| \cdot (\log E + \log |H|)\big), \qquad P \le k \cdot |Q| + |S|.$$

No term in $V$ and none in the degree of any node: a node of degree $10^5$ crossed by the walk costs one seek per bucket opened plus one per row actually consumed. $D$ is the only term not bounded by $k$; it counts re-arrivals inside the explored region. A breadth-first walk pays instead the full degree of every node it visits.

# 5. `context_for`

\begin{algorithm}[H]
\caption{Context for a set of code anchors}
\begin{algorithmic}[1]
\Require caller $c$, symbols $Sy$, files $F$, directories $Di$, project $p$, budget $k \le 50$
\Ensure up to $k$ picks $(v, \textit{why}, \textit{freshness})$
\Function{ContextFor}{$c, Sy, F, Di, p, k$}
  \State $S \gets \{(\texttt{sym:}x, \text{Seed}) : x \in Sy\} \cup \{(\texttt{file:}x, \text{Seed}) : x \in F\}$ \Comment{$Sy$ computed by codegraph}
  \For{$d \in Di$} \State $S \gets S \cup \{(y, \text{Seed}) : y \in \textsc{RangeScan}(\textit{key.text}, \texttt{file:}d)\}$ \EndFor
  \State $S \gets S \cup \{(\texttt{project:}p, \text{Seed})\}$
  \State $\textit{Out} \gets \textsc{Search}(c, \mathcal{A}_{\text{context}}, S, k)$
  \State \Return $[(v, \textit{why}(q), \textsc{Freshness}(v)) : (v, g, q) \in \textit{Out}]$ \Comment{$O(k \cdot a)$ codegraph lookups}
\EndFunction
\end{algorithmic}
\end{algorithm}

`Freshness` compares, for each code anchor of a pick, its current hash in codegraph with the pick's `revision` annotation. It reports and never reorders: the search itself performs no codegraph I/O. Codegraph's own relations (`calls`, `imports`, ...) are not walked here: the caller asks codegraph for the impacted symbols and passes them as seeds.

# 6. Search with inheritance

Not a walk: full-text search on the statements of the scopes in $R(c)$, one list ordered by `(rank, id)`, paged by the `(rank, id)` of the last row returned. Both keys are total, so pages neither repeat nor skip a row.

# 7. Validation

At write, a batch is checked against the facts plus the batch. After a merge, the triples new to this device (the merge returns them) are checked against the merged facts; a violation there becomes a `Question` that `raises` the nodes involved.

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

# 8. Points for the pilot

1. Costs in table 3.1 are a first guess; they order results and change no correctness property.
2. Recency in the bucket key uses the triple's stamp (when the link was written), not the stamp of the node at the other end. The node's stamp would rank the newest knowledge first, at the price of re-indexing its rows when it is superseded.
3. `head` is a derived value cached in the local index, allowed because the index is not a fact.
4. The codegraph cache and this index are both derived and local. They could share one local database (ST-112 put the cache in its own file so that a rebuild is a file deletion); no foreign key would follow from it, since codegraph has no row per symbol.
