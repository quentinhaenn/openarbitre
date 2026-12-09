---
title: "Knowledge graph v2: traversal"
subtitle: "Chantier 3, memory v2. Draft for the pilot, after the data model (kg-model.pdf)."
geometry: "a4paper, margin=18mm"
mainfont: "Helvetica Neue"
monofont: "Menlo"
fontsize: 10pt
---

# 1. What is traversed, and for whom

| Read | Caller | Shape |
|---|---|---|
| `neighbourhood(n, hops)` | any principal | stored nodes around `n`, every relation, both directions |
| `context_for(anchors, budget)` | agents (prompt pack, `code.slice`) | the $k$ most relevant stored nodes for a set of code anchors |
| `lineage(d)` | any principal | why a decision exists: its ancestry |
| `validate(batch)` | the store, at write and after a merge | constraint checks of section 7 |

Every read is bounded by a result budget $k$ and never returns an edge the caller may not read (INV-KG-4).

Notation: $V$ stored nodes, $E$ stored triples, $R(c)$ the scopes caller $c$ may read, $d^{+}_{c}(u)$ the readable degree of $u$ for $c$.

# 2. Data structures

## 2.1 Facts and the adjacency index

Triples are facts (the store's records). Traversal never reads them directly: it reads an **adjacency index**, derived from the facts and rebuildable at any time. An index is not a fact, so caching derived data in it does not break INV-KG-11.

```sql
-- one row per (triple, direction): a symmetric triple stored once gets two rows
CREATE TABLE adj (
  node        TEXT NOT NULL,   -- the end we stand on
  scope_other TEXT NOT NULL,   -- scope of the other end ('' = environment, or a project)
  rel         TEXT NOT NULL,
  dir         INTEGER NOT NULL,-- 0 = out (node is subject), 1 = in
  class_other TEXT NOT NULL,   -- class of the other end
  other       TEXT NOT NULL,   -- the other end: stored id or referenced id
  PRIMARY KEY (node, scope_other, rel, dir, class_other, other)
) WITHOUT ROWID;

CREATE TABLE node (
  id     TEXT PRIMARY KEY,     -- stored nodes only
  class  TEXT NOT NULL,
  scope  TEXT NOT NULL,
  head   TEXT NOT NULL         -- active head of its supersedes chain (itself when active)
) WITHOUT ROWID;
```

Referenced ids are prefixed by kind and ordered so a prefix is a range: `sym:<repo>:<symbol_id>`, `file:<repo>:<path>`, `repo:<repo>`, `slot:<id>`, `spec:<id>`, `project:<name>`. A directory `file:r1:src/` is one range scan.

The primary key is clustered (`WITHOUT ROWID`): the rows of one **bucket** `(node, scope_other, rel, dir, class_other)` are contiguous and sorted by `other`. Choosing buckets by `class_other` turns the class filter of a step into a choice of buckets: no row of an unwanted class is read.

## 2.2 Readable buckets

$R(c)$ has at most two scopes for an agent (its project, the environment), and every project plus the environment for the pilot. A step from $u$ reads only the buckets $(u, s, r, d)$ with $s \in R(c)$. An unreadable edge is never enumerated, so INV-KG-4 holds by construction and costs nothing.

```text
fn next(u, s, r, d, cl, after) -> other | none
  -- one seek on the clustered key: O(log E)
  SELECT other FROM adj
   WHERE node = u AND scope_other = s AND rel = r AND dir = d AND class_other = cl
     AND other > after
   ORDER BY other LIMIT 1
```

## 2.3 Active heads

`supersedes` is functional and inverse functional (INV-KG-8): its triples form disjoint chains. `node.head` maps every version to the chain's active head. Traversal reaching an old version continues at its head and reports the head only; a triple written against an old version keeps its meaning without being rewritten. The index updates `head` for one chain on each `supersedes` write: $O(\text{chain length})$.

# 3. Usages as path automata

A usage is a small automaton over steps. A step is `(relation, direction)` with a cost $\ge 0$. A state says whether reaching it **emits** the node into the result and whether the walk may **continue** from it. Traversal runs on the product graph $(\text{node}, \text{state})$.

Two structural rules hold for every usage:

1. **Referenced nodes are not transit nodes.** A Symbol, File, Repository, Slot, SpecItem or Project is entered only as a seed or as a final step; a path never continues through it. This removes hub explosion: all notes about one file are never neighbours of each other through that file.
2. **`contradicts` is terminal.** A contradicting decision is emitted, flagged, and not expanded.

![Usage `context`: the automaton](context.png)

## 3.1 `context`: what an agent should know before touching these anchors

| From state | Step | Cost | To state | Emit | Continue |
|---|---|---|---|---|---|
| Seed (Symbol) | `concerns` in | 0 | Hit | yes | yes |
| Seed (File, Repository) | `concerns` in | 1 | Hit | yes | yes |
| Seed (any anchor, Project) | `applies_to` in | 1 | Applies | yes (Convention) | no |
| Hit | `derives_from` out | 2 | Why | yes | yes |
| Why | `derives_from` out | 2 | Why | yes | yes |
| Hit, Why | `about` in | 1 | Hit | yes (Finding, Hypothesis on that decision) | yes |
| Hit, Why | `motivates` in | 2 | Motive | yes (Finding) | no |
| Hit | `complements` both | 2 | Compl | yes (Decision) | no |
| Hit, Why | `contradicts` both | 1 | Conflict | yes, flagged | no |
| Hit | `violates` out | 1 | Spec | yes (SpecItem id) | no |

`derives_from` is followed transitively here (state `Why` loops), bounded by the budget: the ancestry of a decision is part of its context. It is not followed transitively in `neighbourhood`.

## 3.2 `lineage(d)`

`derives_from` out (cost 1, loop), `answers` out (cost 1, emit the Question, stop), `motivates` in (cost 1, emit the Finding, stop). Transitive by construction; acyclicity (INV-KG-8) makes it finite.

## 3.3 `neighbourhood(n, hops)`

Every relation, both directions, cost 1 per step, `hops` from 0 to 3; rule 1 still applies (referenced nodes are listed, never crossed).

# 4. The search: best-first on the product graph, lazy successors

Breadth-first with a cut by id returns an arbitrary subset when the frontier is larger than the budget. With non-negative costs, a best-first search pops entries by increasing path cost: **the first $k$ nodes emitted are exactly the $k$ cheapest**, ties broken by id. The cut is meaningful and deterministic.

Expanding a node by reading all its readable neighbours would still cost its full degree. Instead each bucket enters the heap as a **cursor**: all neighbours of one bucket share the same cost $g + w$ and the same next state, and the bucket is sorted by id, so the bucket's next neighbour is always its best remaining one. A cursor yields one neighbour when popped and goes back in the heap positioned after it. A bucket is read only as far as the search actually needs.

```text
entry := Node(cost, id, state)                          -- a settled candidate
       | Cursor(cost, next_id, u, s, r, d, cl, state')    -- the rest of a bucket

fn search(caller c, usage A, seeds S, budget k) -> [(node, cost, why)]
  pq      := min-heap on (cost, id)                      -- id: node id or cursor's next_id
  settled := set of (node, state)
  emitted := set of nodes
  out     := []
  for (x, q0) in S: push pq Node(0, x, q0)
  while pq not empty and |out| < k:
    e := pop pq
    if e is Cursor(g, v, u, s, r, d, cl, q'):
      w := next(u, s, r, d, cl, after = v)               -- O(log E)
      if w: push pq Cursor(g, w, u, s, r, d, cl, q')     -- the bucket's next, same cost
      e := Node(g, v, q')
    Node(g, u, q) := e
    u := head(u)                                          -- section 2.3
    if (u, q) in settled: continue
    settled += (u, q)
    if A.emit(q, class(u)) and u not in emitted:
      out += (u, g, A.why(q)); emitted += u
    if not A.continue(q) or (is_referenced(u) and (u, q) not in S): continue   -- rule 1
    for (r, d, w, classes, q') in A.steps(q):
      for s in R(c):
        for cl in classes:
          v := next(u, s, r, d, cl, after = "")
          if v: push pq Cursor(g + w, v, u, s, r, d, cl, q')
  return out
```

**Correctness.** Costs are non-negative and a cursor's key is the cost of its best remaining neighbour, so entries leave the heap in non-decreasing `(cost, id)` order, as in Dijkstra's algorithm. A `(node, state)` pair is settled at its cheapest cost; a node is emitted at its cheapest emitting state. The first $k$ emitted nodes are the $k$ cheapest, with no assumption on how many neighbours of a bucket are already emitted or of a non-emitted class.

**Termination.** Each `(node, state)` pair settles once; each cursor advances strictly in id order inside a finite bucket.

## 4.1 Complexity

Let $|Q|$ be the number of states of the usage's automaton (8 for `context`), $B$ the number of `(relation, direction, class)` buckets per state of the usage, $|R(c)| \le 2$ for an agent, $P$ the number of settled pairs and $D$ the number of pops that hit an already settled pair (a node reached again by another path).

- Pops: $P + D$ node entries, each preceded by at most one cursor advance.
- Per settled pair: $B \cdot |R(c)|$ cursor openings, one seek each.
- Each pop and push: $O(\log E)$ for the seek, $O(\log H)$ for the heap of size $H \le P \cdot B \cdot |R(c)|$.

Total: $O\big((P + D) \cdot B \cdot |R(c)| \cdot (\log E + \log H)\big)$, with $P \le k \cdot |Q|$ plus non-emitting seeds. **Output-sensitive: no term in $V$, and no node is ever read past what the budget needs**, whatever its degree. $D$ is the only term not bounded by $k$: it counts re-arrivals at settled pairs inside the explored region; a plain BFS pays the full degree of every visited node instead.

# 5. `context_for`: seeds and results

```text
fn context_for(caller c, symbols Sy, files F, dirs D, project p, budget k) -> [Pick]
  seeds := {(sym:x, Seed) for x in Sy}                       -- anchors computed by codegraph
         ∪ {(file:x, Seed) for x in F}
         ∪ {(file:y, Seed) for y in range_scan(adj.other, prefix d) for d in D}
         ∪ {(project:p, Seed)}
  picks := search(c, context, seeds, k)
  return [(n, why, freshness(n)) for (n, _, why) in picks]
```

Freshness is computed on the returned nodes only, after the search: for each code anchor of each pick, compare its current hash (one codegraph lookup) with the `revision` annotation. $O(k \cdot a)$ lookups, $a$ anchors per pick. Freshness reports; it does not reorder (the search stays free of codegraph I/O).

Codegraph's own relations (`calls`, `imports`, ...) are not traversed here: the caller asks codegraph for the impacted symbols first, then passes them as seeds.

# 6. Search with inheritance

Not a traversal: full-text search over the statements of $R(c)$, merged into one list ordered by `(rank, id)`, paged by the cursor `(rank, id)` of the last row. Stable across pages since both keys are total.

# 7. Validation

At write, a batch is checked against the facts plus the batch; after a merge, against the merged facts. Any violation after a merge becomes a `Question` that `raises` the nodes involved.

| Check | Algorithm | Cost |
|---|---|---|
| domain and range | class lookup of both ends | $O(1)$ per triple |
| acyclic `derives_from`, `refines` | adding $(s, p, o)$ makes a cycle iff $s$ is reachable from $o$ by $p$: DFS from $o$ on `adj(.., p, out)` | $O(\lvert \text{reach}_p(o)\rvert)$ per triple |
| `supersedes` chains | functional and inverse functional: one `out` and one `in` bucket count; cycle check walks one chain | $O(\text{chain})$ |
| one active `answers` per Question | count the `in` bucket of the Question, active heads only | $O(\log E)$ |
| `confirms` and `refutes` on one Hypothesis | both `in` buckets non-empty | $O(\log E)$ |
| `violates` from a negative Finding, Finding has `concerns` | node attribute and one bucket | $O(\log E)$ |
| no triple across projects or environments | compare `scope_s`, `scope_o` | $O(1)$ |

After a merge only the triples new to this device are checked: the merge gives that set, so validation is incremental.

# 8. Points for the pilot

1. Costs in table 3.1 are a first guess. They only order results; tuning them changes no correctness property.
2. The tie-break is the id because buckets are sorted by id. A tie-break on recency (`at`) would put `at` before `other` in the key; ids are not time-ordered today.
3. Rule 1 forbids reaching "other notes about the same file" through the file. `context_for` gets them anyway, because the file is a seed. `neighbourhood` does not: is that the intended reading?
4. The `head` column caches a derived state in the index. Acceptable under the rule "facts are never derived states; indexes may be"?
