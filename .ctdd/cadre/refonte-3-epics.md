# Chantier 3: `crates/memory` v2, epics, stories, tasks

Source: `.ctdd/cadre/audit-2026-12-09.md` (chapter 3.1, 3.2, Design A, Part III chantier 3). Decisions: `docs/decisions/engine-first-refonte.md`, `docs/decisions/tests-first-coder.md`. Ids ST-120 to ST-129 (ST-127 to ST-129 spare). Planning only: no code.

## Verdicts (13 claims checked)
Confirmed 11, confirmed with a nuance 2, false 0 (one wrong path), by design 2 sub-points.
- 3.1.1 to 3.1.5, 3.2.1, 3.2.2, 3.2.4, 3.2.5 (both halves): confirmed.
- 3.2.3: confirmed for multi-repo; partly false for `serve` (it is refused `memory_no_copy`, not corrupted).
- 3.1 names `crates/memory/src/graph.rs`: no such file (path wrong, finding stands).
- 3.2.1 `None == pilot`: was by design until ST-106 types the caller.
- "transitive closure of code impact": belongs to codegraph (chantier 2), by design.
- `Locator::Spec` freshness: by design later (chantier 4).

## Epic 3A: trust and freshness (audit 3.2)
| Story | Content | Tasks |
|---|---|---|
| ST-120 Principal in memory | `reach::allowed` on `Principal`; alerts need a verified pilot; `verified` on `Trace`; reserved ids | T-1 reach, T-2 alerts, T-3 trace field, T-4 identity |
| ST-121 multi-repo confirm and repo identity | `evidence` per cited repository; `set_project` identity | T-1 evidence, T-2 set_project |
| ST-122 version ids and edge alerts | collision-free `tbox-version` id; `retired_at` on edges | T-1 version ids, T-2 retired_at |
Coder receives (one batch ST-120 -> ST-121 -> ST-122): the red-test commit (skeletons plus tests), the three plans, nothing else; contest path and local diff guard as in `tests-first-coder.md`.

## Epic 3B: symbol anchors (Design A point 2)
| Story | Content | Tasks |
|---|---|---|
| ST-123 `Locator::Symbol` and `Spec` | parse and key, pure freshness over anchors, wiring with codegraph hashes | T-1 locators, T-2 freshness, T-3 wiring |
Coder receives: ST-123 red commit, skeletons, plan, the codegraph API doc of chantier 2.

## Epic 3C: two-stage graph (audit 3.1, Design A point 1, Part III point 2)
| Story | Content | Tasks |
|---|---|---|
| ST-124 cross edges and contradictions | project to `global:E` edges; contradictions on the union; `sides` of a question | T-1 edges, T-2 contradictions, T-3 sides |
| ST-125 note promotion | `propose_promotion`, accept and refuse, `promoted_to` | T-1 proposal, T-2 answer, T-3 action |
| ST-126 reading the graph | `read hops`, `search inherit`, `context_for` | T-1 neighbours, T-2 inherit, T-3 context_for |
Coder receives (batch ST-124 -> ST-125 -> ST-126): red commit, skeletons, three plans.

## Dependencies on other chantiers
- ST-120 hard-blocked by chantier 1 ST-106 (`Principal`). ST-122 does not need ST-105 (it uses `ctx.seed`).
- ST-123 blocked by chantier 2 (`symbol_id`, `body_hash`); its last test needs the real index. Order inside the chantier: 3A, 3B, 3C; 3C needs ST-120 (reach on global) and ST-123 (symbol keys in `context_for`).
- Consumers: chantier 2 `code.slice` and chantier 4 prompt pack call `arbitre.memory.context_for`; chantier 4 `crates/ctdd` gives `Spec` anchors their freshness; chantier 5 reads `question.show.sides` through `/api/pilot/`; chantier 6 uses `sides` in `questions.ts` and shows promotion and cross links in `Knowledge.tsx`.

## Open questions for the pilot
1. `LocalCli` reads and writes any scope (today's terminal behaviour); stricter (write only with a named project) if you want.
2. `search inherit` default true changes result shape (a `scope` per row).
3. Cross-scope edge names are a closed list of six; any other name is refused.
4. A legacy pilot trace (`by == "user"` without `verified`) is trusted as verified, no rewrite.
