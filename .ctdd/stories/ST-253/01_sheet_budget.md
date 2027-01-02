# ST-253 · What a work item really costs, and the limits the pilot sets (first part)

Work item st-2531 · Full cycle (sheet → da → skeleton → code → review) · under the pilot's delegation · 2026-12-30. First part of ST-253; choice of model by difficulty and retry by kind of error stay out of scope. One delivery: the seven tasks below in one PR.

**Need.** The limits of one Vibe run are constants in the adapter (20000000 tokens, 3600 seconds); nothing bounds what a work item spends; after a session's files are cleaned nobody can read what the item cost; and a Vibe session Anvil stopped after a good run still reads idle, holding a cap place for ever. The pilot wants to set the run limits, give an item a token budget, read its real cost, and see stopped sessions leave the cap.

**What exists and stays.** The launcher port and the Vibe adapter (ST-251), `RunReport`/`RunEnd` and `agents.session.result`, the delegation's `after_run`, its holds and the view that asks the pilot (ST-252), the reconciliation and its owed launch (ST-216), the pushes that wake a session, the session cap. No second state machine, no new background action, no new dependency, no screen change. Rules are pure functions in `crates/agents`; reads and writes in the wiring of `crates/cli`. Every new field is optional and every new setting defaults to today's value: records written before stay readable without a migration. The skeleton phase writes the red tests of every rule, wiring included, with the helpers of `crates/cli/tests`.

## Rules

**RG-253-1 Run limits are a pilot setting.** The two constants of `tool_args` in `crates/agents/src/adapters/vibe.rs` (`--max-tokens 20000000`, `--time-limit 3600`) become one pilot-only action `agents.settings.run-limits {max_tokens, time_limit_secs}` (integers ≥ 1; listed in `crates/cli/tests/pilot_only/ST-253.txt`), stored as `run_max_tokens` and `run_time_limit_secs` of the pilot settings record `settings/pilot` — the record `agents.settings.session-limit` already writes. Pure `RunLimits::from_texts` in `crates/agents/src/settings.rs`, beside `SessionSettings`: an absent or invalid value reads as the default (20000000, 3600). The wiring reads the setting at each launch and at each resume and passes it to the launcher: `LaunchSpec` gains `max_tokens` and `time_limit_secs` (optional; absent reads as today's constants, so old constructors and tests keep their meaning) and `Launcher::resume` takes a `RunLimits` (its `Default` is today's constants); the Vibe adapter argues `--max-tokens` and `--time-limit` from them, never from literals. The Claude adapters ignore both. A run keeps the limits it started with; no other limit changes.

**RG-253-2 A session's figures are kept in its record.** When the wiring reads a session's report (`Read::Seen`) whose end is not `working`, it writes the report's figures into the session record: `runs`, `input`, `cached`, `output`, `cost_usd`, `ran_ms` — new optional fields, each absent when the report gives none, never 0; an old record decodes with all absent. The same keep happens once before a session's private files are removed at its release (`release_session`, `crates/cli/src/wiring/agents_end.rs`), so the figures survive the cleaning. The writes sit at the sites that already read a report — the session list, `agents.session.result`, the delegation's `ended_of`, the wake's continue check — through one shared helper; the pure part (what a report gives, how the fields encode) lives in `crates/agents/src/provider.rs`. A report sums over all the session's runs, so a later ended run overwrites the figures with its own sums; while a run works, nothing is written. `agents.session.result` is unchanged: it reads the live report. The kept figures serve the cost read (RG-253-6) and the spend (RG-253-4).

**RG-253-3 The budget of a work item.** Pilot-only action `agents.chantier.budget {chantier, rev, tokens, project?}` (listed in `crates/cli/tests/pilot_only/ST-253.txt`): `tokens` is an integer ≥ 1. Under the item lock the record is re-read, a stale `rev` is refused `rev_stale`, and the budget field of the work item is written back in one apply: no history entry, no phase move, no decision item; a second call replaces the value. The budget is a new optional field of the `Chantier` record (`crates/agents/src/chantier.rs`); an old record reads as no budget. `agents.chantier.show` serves `budget` when set, beside `intention`. Who may decide what does not change: the pilot sets and raises the budget, nobody else.

**RG-253-4 Spent, the hold word, the pilot asked.** Pure functions in `crates/agents/src/cost.rs` (new module): `spent_of` sums over every session record of the item (released and lost included) the `input − cached + output` (saturating) of the sessions whose figures are kept (RG-253-2); a session without figures adds nothing. `budget_hold(budget, spent)` holds when a budget is set and `spent ≥ budget`. While it holds, `agents.chantier.show` and `.list` serve `hold` = `budget` — before any other hold word — and the view asks the pilot through the same fact as the holds of RG-252-9 (`After::Hold("budget")`, owner `pilot`). The hold is derived, never stored: raising the budget above the spend clears it and the item goes on. A running session is never killed.

**RG-253-5 No start while the budget is spent.** Every path that starts a session, run or continuation for the item checks `budget_hold` (RG-253-4) first; `after_run` (pure, `crates/agents/src/delegation.rs`) gains the fact and its row order becomes: working or waiting → nothing; stopped by the pilot → hold `stopped`; end `quota` → hold `quota`; budget spent → hold `budget`; continuations exhausted → hold `runs`; else continue.

| Path | Where | While spent |
|---|---|---|
| hand launch `agents.session.launch` | `reserve` (gate branch), `agents_session.rs` | refused `budget_spent` (new id, `crates/agents/src/refusal.rs`); a hand launch stores no refusal |
| owed launch of the reconciliation | `gather`, `agents_reconcile.rs` | not planned; the item is reported in `skipped` with why `budget_spent` |
| launch after a pilot decision (`launch_next`) | `reserve` via `launch_machine` | refused `budget_spent`; `store_refusal` excludes the id; the output shows it |
| continuation of an ended run | `ended_of` / `after_run`, `agents_delegation.rs` | hold `budget`; no push queued |
| wake or resume of a pending push or question | `push_tick` and the question delivery, `agents_wake.rs` | not delivered; it stays pending and raises no late alert |

`budget_spent` is never stored (neither `store_refusal` nor `launch_owed` records it), so nothing accumulates against the item: once the pilot raises the budget, the next reconciliation plans the owed launch, `ended_of` queues the continuation and a later tick delivers the pending push. A pilot decision (validate, resume, back) moves the item but starts no run by itself; every run it causes flows through the paths above. Setup, triage and orchestrator launches start no session of an item and are unchanged.

**RG-253-6 The cost read.** `agents.chantier.cost {chantier, project?}`: a read open to the same callers as `agents.chantier.show` (neither pilot-only nor mutating), dispatched beside `SHOW` in `crates/cli/src/wiring/agents_chantier.rs`. It serves the kept figures (RG-253-2) of every session record of the item, then per role, then in total. Per session: `id`, `role`, and `runs`, `input_not_cached` (`input − cached`, saturating), `input_cached`, `output`, `cost_usd` (text, as `agents.session.result` serves it), `ran_ms` — each absent when not reported, never 0. Per role and in total: the sums over the group's sessions, absent when none reported the figure, plus `lacking`: for each of the six figures, how many sessions of the group do not report it. The aggregation is pure (`crates/agents/src/cost.rs`); the wiring only reads records. A Claude session without a report contributes no figure and counts as lacking.

**RG-253-7 A stopped session leaves the cap.** In `words` (`crates/agents/src/adapters/vibe.rs`), a session Anvil stopped reads `stopped` whatever the end of its last run: the `finished` row becomes no status, state `stopped`, when the state says stopped — the other ended rows already read so, and `working` stays `busy`. The report is unchanged: `agents.session.result` still says `finished`. `map_observation` already reads the `stopped` state as `State::Stopped`, which is not live: the session leaves the session cap (`check_cap`). A resume makes it live again: `next_run` clears `stopped` (unchanged) and the new run reads by its own end.

## Tasks

**T-1 Run limits setting**
- Rules: RG-253-1
- Files: crates/agents/src/settings.rs, crates/agents/src/launcher.rs, crates/agents/src/adapters/vibe.rs, crates/agents/src/adapters/providers.rs, crates/agents/src/adapters/claude_code.rs, crates/cli/src/wiring/agents_session.rs, crates/cli/src/wiring/agents_wake.rs, crates/cli/tests/pilot_only/ST-253.txt, crates/agents/tests/adapter_vibe.rs, crates/cli/tests/agents_session.rs
- Reuse: `SessionSettings::from_texts`, `settings()`, `LaunchSpec`, `tool_args`, the descriptor pattern of `SESSION_LIMIT`

**T-2 Figures kept in the record**
- Rules: RG-253-2
- Files: crates/agents/src/provider.rs, crates/cli/src/wiring/agents_session.rs, crates/cli/src/wiring/agents_run.rs, crates/cli/src/wiring/agents_delegation.rs, crates/cli/src/wiring/agents_wake.rs, crates/cli/src/wiring/agents_end.rs, crates/cli/src/wiring/agents_run_tests.rs, crates/cli/tests/agents_session.rs
- Reuse: `RunReport`, `Tokens`, `Read::Seen`, `record()`, `recs`

**T-3 Budget action, spend and hold**
- Rules: RG-253-3, RG-253-4
- Files: crates/agents/src/chantier.rs, crates/agents/src/cost.rs, crates/agents/src/lib.rs, crates/agents/src/refusal.rs, crates/cli/src/wiring/agents_chantier.rs, crates/cli/tests/pilot_only/ST-253.txt, crates/agents/tests/cost.rs, crates/agents/tests/chantier.rs, crates/cli/src/wiring/agents_chantier_tests.rs
- Reuse: `rev_of`, `write_stored`, `writes`, `mine_of`, `After::Hold`, `show_of`

**T-4 The gate at every start path**
- Rules: RG-253-5
- Files: crates/agents/src/delegation.rs, crates/agents/src/refusal.rs, crates/cli/src/wiring/agents_session.rs, crates/cli/src/wiring/agents_reconcile.rs, crates/cli/src/wiring/agents_chantier.rs, crates/cli/src/wiring/agents_delegation.rs, crates/cli/src/wiring/agents_wake.rs, crates/agents/tests/delegation.rs, crates/cli/src/wiring/agents_delegation_tests.rs, crates/cli/src/wiring/agents_bound_tests.rs, crates/cli/tests/agents_wake.rs
- Reuse: `after_run`, `ended_of`, `continue_ended`, `plan_reconcile`, `budget_hold`, `push_tick`, `reserve`

**T-5 The cost read**
- Rules: RG-253-6
- Files: crates/agents/src/cost.rs, crates/agents/src/lib.rs, crates/cli/src/wiring/agents_chantier.rs, crates/agents/tests/cost.rs, crates/cli/src/wiring/agents_chantier_tests.rs, crates/cli/tests/agents_chantier.rs
- Reuse: `mine_of`, `read_stored`, `scope::rows`, the `SHOW` descriptor pattern

**T-6 A stopped session leaves the cap**
- Rules: RG-253-7
- Files: crates/agents/src/adapters/vibe.rs, crates/agents/tests/adapter_vibe.rs
- Reuse: `words`, `next_run`, `map_observation` (`crates/agents/src/session.rs`, unchanged)

**T-7 Contract document**
- Rules: RG-253-1, RG-253-2, RG-253-3, RG-253-4, RG-253-5, RG-253-6, RG-253-7
- Files: docs/contract/ST-253.md
- Reuse: docs/contract/ST-252.md

## Out of scope

Dollar pricing per model (the cost read serves what the tools report); killing a running session at the budget; budgets per phase or per role; any screen change; the rest of ST-253 (choice of model by difficulty, retry by kind of error); machine resources and several items at once (ST-254).

## Acceptance

1. Pure tests of every row above — `RunLimits` defaults and invalid values, `spent_of` and `budget_hold`, the `after_run` rows with the budget fact, the `words` rows, the cost aggregation with its `lacking` counts — each seen red at the skeleton, each with a wrong case tried.
2. Wiring tests with the helpers of `crates/cli/tests`: the two new actions are pilot-only (`ST-253.txt`); a launch and a resume carry the setting; a spent item refuses the hand launch, plans no owed launch, queues no continuation, delivers no push, and goes on when the budget is raised; the cost read serves per session, per role and in total with `lacking`; a released session keeps its figures.
3. With a fake launcher on a throwaway store: a Vibe session stopped after a finished run reads `stopped` and leaves the cap, its result still says `finished`, and a resume makes it live again.
