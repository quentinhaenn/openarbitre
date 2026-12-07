# ST-71 phase 8: review (one short pass, berzerk mode 2026-12-07)

Mode change from Quentin (quota): no second pass, no mutation, smallest diff, something usable end to end first. One pass by hand over the diff on the two axes of the `reviewer` and `ponytail-review` skills (correctness and authorization; what to delete). The skills were not invoked as separate agents.

## Findings and fixes
- **Authorization**: `pass` is `pilot_only` (descriptor), takes only the message id, reads the stored `relay_text`, and runs under the launch lock; the push key `push-relay-<message id>` makes it once-only. `say` writes no push. Reads: `reads_all` is derived per call from `orchestrates = my:agent` and `!released`; writes refused by `reach::everywhere`; launch refused. Checked by `memory_my_agent.rs` and the tests in `agents_orchestrator_tests.rs`.
- **Fixed in review**: clippy redundant closure in the thread row builder.
- **Spec deviation recorded**: `withdraw`, `restore`, `withdraw-edge` take no `project`, so my agent gets `memory_scope_required` (row 13 said `memory_scope_forbidden`); refusal either way, nothing written (`docs/decisions/ST-71-my-agent.md`, 2). Launch is refused for a released my agent too (stricter than row 62).
- **Over-engineering**: none added; no `agents/relay` category (M9), no new start action, no new crate or dependency.

## Wrong cases tried (watched fail, restored)
- `everywhere` allows `Write` (unit test and `memory_my_agent`); relay accepted when the caller is not my agent; cite split at the last `@`.
- `reads_all` without `!released`; `reads_all` from "has any orchestrates" (an orchestrator of A reads B); launch guard removed; `everywhere` result ignored in `project_of`.
- `pass` without the `relay_done` check; `say` relay-owner check replaced by `true`.

## Mutation catch-up files
`crates/agents/src/orchestrator.rs`, `crates/memory/src/reach.rs`, `crates/cli/src/wiring/arbitre_memory.rs`, `crates/cli/src/wiring/agents_orchestrator.rs`.

## Debt (berzerk 2026-12-07)
- debt (berzerk 2026-12-07): devil's advocate iteration 4 was written before the mode change (short, amendment only); no further pass.
- debt (berzerk 2026-12-07): `reviewer` and `ponytail:ponytail-review` not run as skills; one by-hand pass.
- debt (berzerk 2026-12-07): no test for two `pass` calls racing (the lock covers check and write; the sequential `relay_done` test is the only guard); no test that a story orchestrator cannot call `pass` through the proven door (`pilot_only` is the front doors' check, as for `start`).
- debt (berzerk 2026-12-07): no timing of a 200-row thread with cites (R-4); each chip reads its note on render.
- debt (berzerk 2026-12-07): panel is above the Projects list, not in the two-column layout of the frame; no keyboard test, no screenshot; the thread is not read for `thread_forbidden`-style sessions beyond ST-50's.
- debt (berzerk 2026-12-07): UI tests cover `splitCite`, `relayWords`, `suggestions` and the thread fields; no test of the 60-character chip label (done inline in `MyAgent.tsx`), no wrong case tried on the seven relay sentences; no `URLSearchParams` row (chips pass an object, never a built string).
- debt (berzerk 2026-12-07): `thread` row builder reads every push and chat record (ST-50's ponytail); ST-55 decision file has no pointer line to the amendment; wireframe README item 2 of 01a still says "Stub".
- debt (berzerk 2026-12-07): the end-to-end binary scenario of T-4 (`crates/cli/tests/agents_orchestrator.rs`) is not written; `memory_my_agent.rs` and the in-process tests cover its steps separately.
