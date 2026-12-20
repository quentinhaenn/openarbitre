# Anvil MVP — execution graph and autonomy protocol

[General orchestrator's log](README.md) · [Contracts](contracts.md) · [Scenarios](scenarios/README.md) · 20 December 2026 · Owner: general orchestrator

The single source for what starts when, who runs it and where the pilot stops the line (DA-F06). The README keeps the board and the log; it does not restate this graph. Framing sources: A `cycle/05-breakdown.md` (3.7), B `decision-diff/05-breakdown.md` (2.5), C `workshop/07-breakdown.md`.

## 1. Execution graph

A unit starts when every unit in "Waits on" has merged on `main` (or, where marked *fixtures*, when its fixtures are published on a branch). The wave is the unit's depth in the graph, for reporting only. Critical path: **K0.1 → S-A1 → S-A2 → S-A3 → S-A4 (2 PRs) → S-A5 PR 2 → S-A6 → B.3 wiring → C.3 wiring → R6**.

| Unit | Stream | Waits on | Wave | Pilot stop before merge |
|---|---|---|---|---|
| K0.1 `line_map` in `anvil-core`, fixture `F-AB04` | B | launch | 0 | — |
| K0.2 fixture `F-476` (open synthetic PR, hostile Git config) | B | launch | 0 | — |
| K0.3 fixture `F-ATLAS` (generator, heads for S1, S2, S4, #33 in one and two hunks) | A | launch | 0 | — |
| K0.4 fixture `F-STORE` (store snapshot, fault-injecting launcher sim) | A | launch | 0 | — |
| C.1 foundations and the G shell | C | launch; fonts amendment | 0 | fonts (vendored files, a dependency amendment) |
| C.4 T-0 CodeMirror spike | C | launch | 0 | CodeMirror amendment (new dependency) before C.4 T-1 |
| C.6 T-1 Markdown reader (tables, links, images) | C | launch | 0 | — |
| Pilot task: label B's corpus | pilot | launch | 0 | it is the pilot's |
| S-A1 bound transitions | A | K0.1, K0.3, K0.4 | 1 | gesture merges and `prs.merge` (merge gate) |
| S-A5 PR 1 honest guarantees: engine, `law.status` v2, `law.check` | A | launch | 1 | — |
| B.1 facts and evidence, `diff.excerpt`, `repo.files`, `repo.file` | B | K0.1, K0.2 | 1 | — |
| B.2 T-adapter, T-data-policy | B | RB-D7 written in B.2's specs | 1 | adapter confinement (data leaving the machine) |
| S-A2 recovery | A | S-A1 | 2 | — |
| S-A4 PR 1, PR 2 work state and documents in the store | A | S-A1 (after S-A2 and S-A3 for the `agents_chantier.rs` order) | 2 | restore drill result |
| B.2 interpretation (grouping, correspondence, scored run) | B | B.1; pilot labels | 2 | thresholds frozen before the scored run |
| C.2 Needs you, C.4 law reader and editor, C.5 Work, C.6 Knowledge | C | C.1 (each on fixtures) | 2 | — |
| S-A3 blocking view | A | S-A2 | 2 | — |
| S-A5 PR 2 bound checks, test lock, `law.save` | A | S-A3, S-A4 PR 2 | 3 | `law.save` (pilot write, presence) |
| B.3 review and governance, joint task Q-B1 | B | B.2; S-A1's cycle-gate function; B.3 state functions may start on K0 fixtures | 3 | merge gate on every path (`prs.rs`, `serve/gate.rs`) |
| S-A6 delivery of B's requests | A | S-A3; B.3 state functions | 3 | — |
| C.3 review by decision | C | C.1; B.1 fixtures (start); B.3, S-A1, S-A6 (wiring) | 3 | verdicts (pilot writes) |
| Wiring: C.2 ← S-A3, S-A6, B.3; C.4 check ← S-A5 PR 1, save ← S-A5 PR 2; C.5 ← S-A2, S-A3; C.6 documents ← B.1, store documents ← S-A4 | C | as listed | 3 | — |
| R0–R6 rehearsals | all | see README "Rehearsals"; R6 needs S-A5 PR 2 | 4 | every rehearsal is with the pilot |
| Polish | C (A, B fixes) | R6 | 5 | — |

`agents_chantier.rs` merges in A's order S-A1 → S-A2 → S-A3 → S-A4 → S-A5 PR 2 → S-A6. Integrators of shared files: README "Integrators of shared files".

## 2. Autonomy protocol

Decided by the pilot on 2026-12-20: **plans validated by wave; three stream sessions in parallel**.

**Roles.**
- *General orchestrator* (one session): owns this graph, the README board and log; dispatches units; checks each report against `main`, the PR and `state.json`; merges; escalates. Never writes a stream's code.
- *Stream leads A, B, C* (one long-lived session each, at most three at once): run their units in graph order, one story at a time, each phase in a fresh subagent (`AGENTS.md`, "Agents and tokens"). An idle lead may take a unit of another stream that shares no file with running work (candidates: S-A5 PR 1, K0 fixtures); the owning lead reviews it.
- *Fresh subagents per role and story*: Sonnet for story, specs, plan, skeleton, implementation, review; Haiku for mechanical work; Opus at effort medium for one devil's-advocate or review pass on a Full zone or the merge gate.

**What agents validate alone.** Every phase after the plan: skeleton and red tests, implementation by a fresh coder, review (reviewer and ponytail-review, `07_review.md` present), local checks, merge. **What the pilot validates.** The plans (story, specs, architecture, plan and its devil's-advocate) of all units of a wave, in one batch, before any code of that wave; and every row of column "Pilot stop" above.

**Mandatory stops** (the lead stops the unit, the orchestrator asks the pilot in chat):
1. A change to a Full zone, the merge gate, authorization or presence, or `docs/contract/`.
2. A new dependency or a vendored asset (foundation amendment).
3. A change of scope, of a contract row in [contracts.md](contracts.md) or of a scenario's expected outcome. An implementer who finds a test or a scenario wrong reports it; nobody bends the state machine to pass it.
4. A push refused by a guard, or local checks still red after two fix rounds.
5. A unit over twice its size, or a dependency late enough to move the critical path.

**Independent reviews at the borders**: Q-B1 (A's cycle row in B's gate), `law.save` (S-A5 PR 2), S-A6 ↔ B.3 delivery, each C wiring task. The reviewer reads the contract row and the scenario, not the implementer's summary.

**Merge.** Local checks of `AGENTS.md` on the touched crates (and `npm test` for the UI), `main` merged into the branch first, `anvil diff summarize` before push, merge commit. The orchestrator merges; a PR changing CI waits for the pilot's label.

**State and resumption.** Task status lives in each story's `state.json` (`tasks`, `started`, `pr`); the README log gets a row per merge, stop or decision. A lead's report: unit, PR and head, what was demonstrated, next unit, blocker, decision needed. After an interruption the orchestrator rebuilds its view from: this file, the README log, `gh pr list`, each open story's `state.json`, and `git log origin/main`; it never infers completion from an agent's exit.

**Budget.** Three stream sessions; one subagent at a time inside each. Mutation testing stays suspended until the sprint's catch-up session.

## 3. Launch

The gate opens when the pilot says so in chat. Then: K0.1–K0.4, C.1 (after the fonts amendment), C.4 T-0, C.6 T-1, the corpus labelling, and the plans of wave 1 (S-A1, S-A5 PR 1, B.1, B.2 adapter tasks) for the pilot's batch validation.
