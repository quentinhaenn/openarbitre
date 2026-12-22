# Anvil MVP — execution graph and autonomy protocol

[General orchestrator's log](README.md) · [Contracts](contracts.md) · [Scenarios](scenarios/README.md) · 20 December 2026 · Owner: general orchestrator

The single source for what starts when, who runs it and where the pilot stops the line (DA-F06). The README keeps the board and the log; it does not restate this graph. Framing sources: A `cycle/05-breakdown.md` (3.7), B `decision-diff/05-breakdown.md` (2.5), C `workshop/07-breakdown.md`.

## 1. Execution graph

The orchestrator reads only this table to know what may run. **Start after**: units merged on `main` (or, where marked *fixtures*, published on a branch) before work may begin. **Merge after**: units that must be on `main` before this one merges (shared files, integration). "plan" means the pilot's batch validation of the wave's plans (§2). The wave is the depth in the graph, for reporting only. Critical path: **K0.1 → S-A1 → S-A2 → S-A3 → S-A4 PR 1, PR 2 → S-A6 → B.3 wiring → C.3 wiring → R6**.

| Unit | Stream | Start after | Merge after | Wave | Pilot stop before merge |
|---|---|---|---|---|---|
| K0.1 `line_map` in `anvil-core`, fixture `F-AB04` | B | plan | — | 0 | — |
| K0.2 fixture `F-476` (open synthetic PR, hostile Git config) | B | plan | — | 0 | — |
| K0.3 fixture `F-ATLAS` (generator; heads for S1, S2, S4; #33 in one and two hunks) | A | plan | — | 0 | — |
| K0.4 fixture `F-STORE` (store snapshot, fault-injecting launcher sim) | A | plan | — | 0 | — |
| C.1 foundations and the G shell | C | plan; fonts amendment | — | 0 | fonts (vendored files) |
| C.4 T-0 CodeMirror spike (measures only, nothing merged but its report) | C | launch | — | 0 | CodeMirror amendment, before C.4 T-1 |
| C.6 T-1 Markdown reader | C | plan | — | 0 | — |
| Pilot task: label B's corpus | pilot | launch | — | 0 | it is the pilot's |
| S-A5 PR 1: engine, `law.status` v2, `law.check` | A | plan | — | 1 | — |
| S-A1 bound transitions | A | plan; K0.1, K0.3, K0.4 | — | 1 | merge gate (gesture merges, `prs.merge`) |
| B.1 facts and evidence, `diff.excerpt`, `repo.files`, `repo.file` | B | plan; K0.1, K0.2 | — | 1 | — |
| B.2 T-adapter, T-data-policy | B | plan; RB-D7 written in B.2's specs | B.1 | 1 | adapter confinement (data leaving the machine) |
| S-A2 recovery | A | plan; S-A1 | S-A1 | 2 | — |
| S-A3 blocking view | A | plan; S-A2 | S-A2 | 2 | — |
| S-A4 PR 1, PR 2: work state and documents in the store | A | plan; S-A1 | S-A3 (`agents_chantier.rs` order) | 2 | restore drill result |
| B.2 interpretation (grouping, correspondence, scored run) | B | plan; B.1; B.2 T-adapter, T-data-policy; pilot labels | B.1 | 2 | thresholds frozen before the scored run |
| C.2 Needs you, C.5 Work, C.6 Knowledge (T-2 on) | C | plan; C.1 (fixtures) | C.1 | 2 | — |
| C.4 law reader and editor (T-1 on) | C | plan; C.1; C.4 T-0 and the CodeMirror amendment | C.1 | 2 | new dependency (amendment recorded) |
| S-A5 PR 2: bound checks, test lock, `law.save` (**frozen**, [scope decision](scope-reduction-2026-12-21.md)) | A | plan; S-A5 PR 1, S-A3, S-A4 PR 2 | S-A4 PR 2 | 3 | `law.save` (pilot write, presence) |
| B.3 review and governance, joint task Q-B1 | B | plan; B.2; S-A1; state functions may start on K0 fixtures | B.2, S-A1 | 3 | merge gate on every path (`prs.rs`, `serve/gate.rs`) |
| S-A6 delivery of B's requests | A | plan; S-A3; B.3 state functions (fixtures) | S-A4 PR 2 (`agents_chantier.rs` order; S-A5 PR 2 frozen, scope decision 2026-12-21), B.3 | 3 | — |
| C.3 review by decision | C | plan; C.1; B.1 fixtures | B.3, S-A1, S-A6 (wiring task only) | 3 | verdicts (pilot writes) |
| Wiring tasks of C.2, C.4, C.5, C.6 | C | the story; its engine units below | C.2 ← S-A3, S-A6, B.3 · C.4 check ← S-A5 PR 1, save ← S-A5 PR 2 (frozen) · C.5 ← S-A2, S-A3 · C.6 documents ← B.1, store documents ← S-A4 PR 2 | 3 | — |
| R0–R6 rehearsals | all | R0: C.1 and fixtures; R6: every unit above | — | 4 | every rehearsal is with the pilot |
| Polish | C (A, B fixes) | R6 | — | 5 | — |

`agents_chantier.rs` merges in A's order S-A1 → S-A2 → S-A3 → S-A4 → S-A6 (S-A5 PR 2 frozen; it rejoins before S-A6 if unfrozen). Integrators of shared files: README "Integrators of shared files".

## 2. Autonomy protocol

Decided by the pilot on 2026-12-20: **plans validated by wave; three stream sessions in parallel**.

**Roles.**
- *General orchestrator* (one session): owns this graph, the README board and log; dispatches units; checks each report against `main`, the PR and `state.json`; merges; escalates. Never writes a stream's code.
- *Stream leads A, B, C* (each an independent `claude --bg` session on Opus, at most three at once): run their units in graph order, one story at a time, each phase in a fresh subagent (`AGENTS.md`, "Agents and tokens"). An idle lead may take a unit of another stream that shares no file with running work (candidates: S-A5 PR 1, K0 fixtures); the owning lead reviews it.
- *Fresh subagents per role and story* (pilot, 2026-12-22): Sonnet for implementation on an established mandate; Haiku for mechanical work; Opus (effort medium) for design and architectural arbitration and for critical independent review (devil's advocate, review pass on a Full zone or the merge gate).

**Delegation granted by a wave's validation** (DA-F12). When the pilot validates the plans of a wave in chat, that validation is the go on **logic** for exactly those units, and it lasts until each of them merges or the pilot withdraws it. It overrides, for these units only, the rule of `AGENTS.md` that a go on a plan covers scaffolding only. Within it, agents run every later phase without asking: skeleton and red tests, implementation by a fresh coder, review (reviewer and ponytail-review, `07_review.md` present), local checks, merge. A unit not in a validated wave gets nothing. The mandatory stops below take precedence over this delegation: when one applies, the unit stops at that point even if its plan is validated. Wave 0 is validated like any other wave (its plans in one batch at launch), except the CodeMirror spike, which produces measures only and merges nothing but its report, and the pilot's own labelling task. The orchestrator records each validation in the README log with the list of units it covers.

**What the pilot validates.** The plans (story, specs, architecture, plan and its devil's-advocate) of all units of a wave, in one batch, before any code of that wave; and every row of column "Pilot stop" above.

**Mandatory stops** (the lead stops the unit, the orchestrator asks the pilot in chat):
1. A change to a Full zone, the merge gate, authorization or presence, or `docs/contract/`.
2. A new dependency or a vendored asset (foundation amendment).
3. A change of scope, of a contract row in [contracts.md](contracts.md) or of a scenario's expected outcome. An implementer who finds a test or a scenario wrong reports it; nobody bends the state machine to pass it.
4. A push refused by a guard, or local checks still red after two fix rounds.
5. A unit over twice its size, or a dependency late enough to move the critical path.

**Independent reviews at the borders**: Q-B1 (A's cycle row in B's gate), `law.save` (S-A5 PR 2), S-A6 ↔ B.3 delivery, each C wiring task. The reviewer reads the contract row and the scenario, not the implementer's summary.

**Merge.** Local checks of `AGENTS.md` on the touched crates under its verification policy (A to D: proportionate tests, no rerun on an identical tree, conformance only when affected, one heavy suite at a time), `main` merged into the branch first, `anvil diff summarize` before push, merge commit. The orchestrator merges; a PR changing CI waits for the pilot's label.

**State and resumption.** Task status lives in each story's `state.json` (`tasks`, `started`, `pr`); the README log gets a row per merge, stop or decision. A lead's report: unit, PR and head, what was demonstrated, next unit, blocker, decision needed. After an interruption the orchestrator rebuilds its view from: this file, the README log, `gh pr list`, each open story's `state.json`, and `git log origin/main`; it never infers completion from an agent's exit.

**Delivery notices and proportionate experiments** ([product direction §6, §7](../../../docs/product-direction.md)). The orchestrator notifies the pilot at once when a result he asked for is usable, even mid-stream: result, location, decision expected, one to three lines; progress reports stay optional. An experiment starts with one pass per relevant case and stops when the decision has what it needs; repetitions and extra regimes only to settle an ambiguity that could change the decision.

**Budget.** Three stream sessions; one subagent at a time inside each. Mutation testing stays suspended until the sprint's catch-up session.

## 3. Launch

The gate opens when the pilot says so in chat. Then: the CodeMirror spike and the corpus labelling start; the stream leads write the plans of wave 0 (K0.1–K0.4, C.1, C.6 T-1) and submit them in one batch; once validated, wave 0 runs and the plans of wave 1 (S-A5 PR 1, S-A1, B.1, B.2 adapter tasks) are prepared for the next batch.
