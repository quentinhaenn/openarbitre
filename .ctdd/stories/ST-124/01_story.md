# ST-124: edges from a project to its global notes, and contradictions across them (chantier 3, epic 3C)

Audit 2026-12-09 ch.3.1 points 1, 4, 5; Design A point 1. Follows epic 3A (same files, `ops.rs`, `reconcile.rs`).

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| 3.1.1 no edge `project -> global:<E>` | confirmed | `ops.rs:253-258` `k.scope != scope` refuses any target of another scope (`memory_scope_mismatch`); `edge_name` (`validate.rs:49`) restricts nothing else. Global notes exist (ST-55: `Scope::global`, `record.rs:74-81`) |
| 3.1.4 contradictions per partition only | confirmed | `reconcile.rs:259-280` `pairs()` groups nodes by `k.scope.partition()` and calls `contradictions` once per partition; keyed individuals have partition-bound ids (`key.rs:93`), so the same `repo:path` in `P` and `global:E` is two individuals compared nowhere |
| 3.1.5 UI cannot show both sides | confirmed (server and UI) | `web/ui/src/questions.ts:57-58` `sidesOf` needs `motif === 'explicit'` and one project; the server gives `examples` per project, up to three statements (`answer.rs` `by_scope`), no order tied to `keep_first`/`keep_second`. The UI part is chantier 6 (`Knowledge.tsx`, `Questions`); here the server gives the data |
| audit names `graph.rs` in `crates/memory` | false path | no such file; graph code is `crates/core/src/graph.rs` and memory's graph logic is in `ops.rs`, `reconcile.rs`, `part.rs`; the finding itself stands |

## Acceptance criteria
- AC-1 An edge may go from a note of `project:P` (environment E) to a note of `global:E` when its name is one of `applies`, `refines`, `overrides_locally`, `contradicts`, `motivated_by`, `promoted_to`. Never from global to a project, never to another environment, never to another project, never another name. Refusals: `memory_scope_mismatch` (wrong direction or scope), `memory_edge_cross_name` (name). The five names join the built-in vocabulary (version 1) so they type, `Ends::Any`.
- AC-2 `contradictions` run on `ABox(P) U ABox(global:E)` for each project of E, plus `global:E` alone; the same pair is reported once; keyed individuals compare by key text across the two scopes (`r1:src/a` in both).
- AC-3 A pair has a stable order `[first, second]` = `(a, b)` of `Pair`; `question.show` returns `sides: [{id, kind: "knowledge"|"edge", scope: {project, environment}, statements: [..]}, {..}]` in that order, for every motif, and `keep_first` drops side `b`, `keep_second` side `a` (unchanged semantics, now observable).
- AC-4 A write on `global:E` or a cross-scope edge reconciles in full (`commit_full`), not through `Part`.
