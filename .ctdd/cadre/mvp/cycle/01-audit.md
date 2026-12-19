# A · Framing 1 — Audit of the existing cycle

[Brief](../cycle.md) · Revision 3.2 · Audited on `origin/main` `225e5c23` (2026-12-19) · B read at `d6d627a7` (rev 2.1 of #486; the brief cited `50340734`), then re-read at its pilot-validated revision `f9129cfa` (see §8)

Evidence tags: **R** read in code at the cited line, **X** executed (command and result given), **I** inferred from several reads, **D** declared in a document only. Line numbers are at `225e5c23`. Paths are relative to the repository root; `AC` = `crates/cli/src/wiring/agents_chantier.rs`, `AS` = `crates/cli/src/wiring/agents_session.rs`, `AE` = `crates/cli/src/wiring/agents_end.rs`, `CH` = `crates/agents/src/chantier.rs`.

## 1. Repository state

| Fact | Evidence |
|---|---|
| `main` = `225e5c23` (#485). No local change except the untracked `brand-inbox/` (not ours). | X `git status`, `git log` |
| Open PRs: #486 (B framing, draft), #483 and #482 (E-1, draft), #466 (ST-190 story, draft), #268 (mutation gate, draft). | X `gh pr list` |
| `story/st-197-work-state-in-store` has **no commit outside `main`**: its tip `e78871bb` is in `main` through #477. | X `git log origin/main..origin/story/st-197-…` empty; `git merge-base --is-ancestor e78871bb origin/main` |
| Stories in flight on `state.json`: ST-196 (branch tip `13d8f3a3`, one commit ahead), ST-190 (story only, #466), ST-197 (PR 1, 2, 4 left). ST-197 D-14 says they finish by hand on `state.json`. | X `git log`; D ST-197 D-14 |

## 2. ST-197: declared, delivered, missing

#477 (merged 2026-12-13, `699dac6c`) is "ST-197 PR 3: store backup and close at merge". Files: `crates/sqlite` backup, `crates/cli/src/backup.rs`, `anvil_backup.rs`, `agents_end.rs` (`close_merged`), `prs.rs`, `call.rs`, contract and glossary (X `gh pr view 477`).

| ST-197 part | State at `225e5c23` | Evidence |
|---|---|---|
| T-14 backup (`SqliteStore::backup_to`, `anvil.store.backup`, one per UTC day at `serve` start, 7 kept) | **Delivered** | R `crates/sqlite/src/lib.rs:227`, `crates/sqlite/tests/backup.rs` |
| T-15 close at merge (`close_merged`, `close_not_ready`) | **Delivered**, on the `prs.merge` action only (CLI, MCP and GUI all go through `call::call_as`) | R `agents_end.rs:774-840`, `call.rs:134-137`, `serve/mod.rs:312` |
| T-16 contract, glossary | **Delivered** (PR 3 part); `docs/contract/ST-197.md` says "PR 1 and PR 2 parts: to come" | R `docs/contract/ST-197.md` |
| `laws/task.law`, `laws/document.law` and their `.spec` | **Removed** by `e78871bb` ("hold … for PR 1/PR 2"); recoverable at `3abf5d7a` | X `git log --all -- laws/task.law` |
| T-1..T-7 (PR 1: tasks, plan meta, lock, progress in the store) | **Not started**, on no branch | X no branch; R no `story_task` / `task.set` symbol in `crates/` |
| T-8..T-13 (PR 2: documents as revisions) | **Not started** | R no `story_doc` / `doc.submit` symbol |
| T-17..T-19 (PR 4: generated `zones.toml`, hooks) | **Not started** | R no `story files` command |
| `state.json` of ST-197 itself | `current_phase` 6, skeleton `in_progress`; T-14..T-16 `done`, T-1..T-13 and T-17..T-19 `todo`: consistent with the code | X `python3 -c 'json.load(…)["tasks"]'` |

ST-197's sheet (D-1..D-19, RG-197-1..18, DA-1..21) is the most detailed existing design for tasks and documents. It was approved by the pilot (D-19) but written before this MVP framing and before B. §8 of [04](04-architecture.md) says which parts are kept.

## 3. Execution paths

### 3.1 Work item ("chantier")

The pure rules are complete and tested: `CH` (`State` Closed, InProgress, ToValidate, Validated, `CH:20-25`; 30 tests in `crates/agents/tests/chantier.rs`, 107 in `AC` tests). The record `agents/chantier/<p-hex>/<name>` holds `phases`, `history` (append-only entries), `review` (PR locator), `end`, `alert`, `decision` (open decision item id), `lightened`, `cap_da`, `failed_base`, `project` (R `CH:690-725`, `AC:1623-1657`).

| Step | Path | Facts |
|---|---|---|
| Create | First `agents.session.launch` on a new name → `launch_gate` creates the record in the same apply as the session record | R `AC:1940-1960`, `AS:1143-1171` |
| Submit | `agents.chantier.submit` (session caller) → `submit` → `submit_by`: **prechecks outside the lock**, then `transition` under the global lock re-reads and applies `CH::submit_with` | R `AC:1685-1730` |
| Who may submit | Any verified session whose record names the work item, of a role of the current phase. **No check that it is the session of the current round, nor that it is live** | R `AC:1690`, `CH:392-405` |
| Decide | `agents.chantier.decide` (pilot route, presence) → `decide_write` under the lock → `CH::decide_in` → one `pilot::write` batch (record, close old `ph-` item, open new one, note push) | R `AC:1403-1411`, `AC:1441-1535`, `AC:1623-1657` |
| Decide input | `Ask {option, note, project, digest, cycle, size, extend_cap}`: **no decision id, round, seq or head**. Only `validate` of `sheet` is bound (to `sha256(commit, sheet text)`) | R `AC:892-900`, `AC:1485-1489` |
| Launch owed | `next_launch` (pure): last history entry by `pilot`, kind validated/resumed/reopened, phase in progress | R `crates/agents/src/machine.rs:30-52` |
| Launch effect | `launch_next` runs **after** the decision is written and after the lock is released; a refusal or a crash leaves the decision written and no session. Nothing re-evaluates an owed launch later: `next_launch` has one caller | R `AC:1413-1437`; X grep `next_launch` |
| Duplicate launch | `launch_gate` refuses `launch_exists` if any session (live or dead) has the same `(phase, round+1)` | R `AC:1929-1932` |
| Launch while waiting | `launch_allowed(role)` checks the role of the current phase, **not its state**: a hand launch is accepted while the phase is `to_validate` | R `CH:372-389` |
| Reopen / back | `CH::reopen_with`: target in progress, later phases closed. Sessions of later phases are not stopped | R `CH:590-608`; R no stop in `AC` reopen path |
| End | `agents.chantier.end` reads the PR (`review` locator) and applies `end_for`; `abandon` ends without stopping live sessions; `close_merged` on `prs.merge` | R `AE:514-560`, `CH:665-687` |
| Merge outside Anvil | Detected only when someone calls `end` and the work item has a `review` locator; a merge by an executed gesture or on the forge never calls `close_merged` | R `AE:545-560`, `call.rs:134` (only caller of `with_close`) |

### 3.2 Session

| Step | Facts | Evidence |
|---|---|---|
| Launch | checks (card, tier, quota) → `reserve` under the lock (record **without `tool_ref`**) → copy (`worktree_add`) → `claude --bg` → `started` writes `tool_ref` | R `AS:899-976`, `AS:1143-1171`, `AS:1260` |
| Observation | No pid. The `serve` loop calls `agents.session.refresh` every 10 s; `plan_poll` maps `claude agents --json --all` to a stored state | R `serve/refresh.rs:195-238`, `crates/agents/src/session.rs:368-396` |
| Stored vs shown | Stored `State` is the last poll; `state_now` turns anything not ended into `unknown` after 30 s without a good read; `unknown` counts as live | R `session.rs:47`, `session.rs:69-84` |
| Phantom | A record with no `tool_ref` is skipped by the poll (`session.rs:374-376`), its stored state is `None` → `unknown` → live, forever. It holds the cap, the `(phase, round)` and blocks `resume` (`idle` needs no live session). The code knows it: `ponytail:` at `AS:763-764` says the end of the work item returns it | R |
| Orphan | A `claude --bg` that started but whose launch call returned an error is undone in Anvil (record and copy deleted) and keeps running | I `claude_code.rs:376-403` + `undo` |
| Death | No code changes a work item, task or question when a session dies. The phase stays `in_progress`; `ended without returning` is computed at list time only | R `AS:1305-1316`, `session.rs:159-166` |
| Restart | `serve` start runs `agents.exec.recover` (gesture runs only), not a session or launch reconciliation | R `serve/refresh.rs:167`, `agents_exec.rs:386-409` |
| Resume | `reserve_resume` under the lock sets `unknown` and `resuming`; a second resume is refused `session_running` | R `agents_wake.rs:269-337` |
| Limits | `limit_scan` records a limit hit and an alert; no state change, no automatic resume | R `agents_limit.rs:344-399` |

### 3.3 Questions, answers, pushes

Agent → pilot requests are gesture records `agents/gesture/<id>` plus a core item (forms `decision`, `by_hand`, `authorize`, `point`). They survive restarts. The deposit key hashes the content, not the session, so the same question asked again by a new session replays onto the old item, whose `session` still names the old session (R `crates/agents/src/gesture.rs:569-607`, `agents.rs:433-446`). Answers reach a session by `agents.reply` (read, matched on session, tool and copy, R `crates/agents/src/reply.rs:19`) or by a push record delivered by resume when the session is idle (R `agents_wake.rs:615-829`). A push to a released session is `skipped`; a push whose resume keeps failing retries every tick without a count (R `agents_wake.rs:733-761`). Pilot → agent notes after `resume`/`back-<phase>` are pushes to the project's orchestrator or the last submitter (R `AC:1559-1620`). There is no pilot → agent clarification object today.

### 3.4 Prechecks at submit

| Phase | Check | Kind | Evidence |
|---|---|---|---|
| `sheet` | rule not planned, task bullet incomplete, file without zone; `law_findings`; `sheet_missing` | refusal (`precheck_failed`) | R `crates/agents/src/precheck.rs:27-49`, `AC:1767-1790` |
| `da`, `review` | none | — | R `AC:1744-1748` |
| `skeleton` | `seal_skeleton` runs the sealed tests and computes the lock; the lock is written into the copy's `state.json` with `drop(store_lock(..))`: a failed write is ignored | refusal on violation; lock write silent | R `AC:1792-1812`, `AC:1802` |
| `code` | `tasks_not_done` (from `state.json` at the copy head), `file_not_planned`, `ignore_without_reason`, `weak_assertions_only`, `full_zone_in_light`; lock check (`verify_task_bounds`, sealed tests) | refusal (warning for `full_zone_in_light` when lightened) | R `precheck.rs:105-160`, `AC:1813-1850`, `AC:991`, `AC:1105` |
| Every phase | `.ctdd/stories/<story>/` is excluded from `file_not_planned` | — | R `precheck.rs:82-92` |

### 3.5 Prerequisites between stories

Epic rows carry `after` dependencies, checked for unknown ids and cycles (R `agents_epic.rs:266-300`). They are enforced only in `agents.session.launch` (`story_blocked`, R `AS:722-760`, `AS:791-797`). `launch_machine` calls `launch_of` directly (R `AS:878-897`): **a machine launch after a decision skips the dependency check**. "Finished" comes from the progress rows, themselves partly from `state.json` (§4). Nothing reacts when a finished dependency is reopened.

## 4. Sources of truth

| Fact | Sources | How they meet | Evidence |
|---|---|---|---|
| Phase state | (1) `agents/chantier` record; (2) `state.json` `phases` in each copy | Progress takes the store row first, else the `state.json` with the newest mtime among checkout and worktrees, matched by lowercase name only. Unknown phase words read as `validated`. The phase verdict (`agents.story.verdict`) checks the **file** phase (`phase_not_waiting`), not the record | R `agents_progress.rs:150-160`, `:344-366`, `:492-510`; `agents_phase_docs.rs:392` |
| Tasks, plan meta | `state.json` in the newest session copy | A store row takes its phases from the store and its tasks from a file: "N of M done" can disagree with the phase | R `agents_progress.rs:402-426` |
| Skeleton lock | `state.json` of the skeleton copy at the validated base | Read at code submit through git at that base | R `AC:991-1031` |
| Open pilot decision | `decision` field of the record **and** the `ph-` item | Closed only through `close_item(st.decision)`; never re-checked | R `AC:2040-2049` |
| Phase verdict | `phase_verdict/<project>/<story>.<phase>` bound to a digest of `state.json` + 8 files | Independent of the record's decision | R `agents_phase_docs.rs:20`, `:345-445` |
| Story documents | Markdown files in each copy; newest mtime wins, `disagree[]` lists other copies | — | R `agents_phase_docs.rs:23-32`, `:198-231` |
| Session liveness | Stored poll state, aged at read; `shown` derived; `ended_without_return` derived | Orchestrator line uses the stored word, Sessions panel `shown` | R `session.rs:69-84`; D `ST-70-session-states.md` |
| Allowed actions | Server rules at call time; UI computes `stateOf`, `canReview`, the Needs-you queue and card actions itself | No endpoint returns the allowed actions | R `crates/web/ui/src/progress.ts:102`, `:166`; `cockpit.ts:12-20`; `card.ts:110-121` |

Production readers of `state.json` at `225e5c23`: `precheck.rs:60-108`, `agents_progress.rs:379, 418-423`, `agents_phase_docs.rs:168-169`, `AC:826, 990-1031, 1829, 1849`, `law.rs:394` (X `grep -rln 'state\.json\|state_json' crates --include='*.rs'`). UI: `Story.tsx:308` tells the pilot "The agent writes them in the story's state.json".

## 5. Cycle definitions: five texts, one machine

| Source | Full | Light | Who writes the red tests |
|---|---|---|---|
| Machine (`CH:90-109`, `confirm_at` `CH:567-582`) | sheet → da → skeleton → code → review, each pilot-validated | sheet → code → review (Light drops `da`, `skeleton` when the pilot confirms Light at sheet validation) | Full: the `skeleton` role. Light: **no phase**; the `codeur` card is the `skeleton` card (`card.rs:270-271`) |
| `AGENTS.md` l.8-10 | story → specs → architecture → plan → DA → skeleton → implementation → review (8 phases) | "runs in one session": sheet → red tests → fresh coder → review | the story session |
| `light-cycle.md` | — | "in one session": `01_story.md` → implementation → review | not stated (amended) |
| `tests-first-coder.md` | skeleton phase | "right after `01_story.md`" | the session owning the intent; the coder must not touch a test |
| ST-197 D-10 | one `sheet` document for both cycles | same | — |

Consequences (I): in Light no lock is sealed, so "the coder does not touch a test" is a convention (`verify_task_bounds` runs only with a skeleton lock, `AC:1813-1850`); `AGENTS.md` still prescribes `state.json` and closing phases in it (l.10), which ST-197 replaces; the machine sends agents to `.ctdd/stories/<ST>/01_story.md`, `arbitrations.md`, `05_da_review.md`, `07_review.md` (`machine.rs:63-79`), which ST-197 PR 2 replaces.

## 6. C-TDD tooling and guarantees

Pipeline (`crates/cli/src/wiring/law.rs:194-334`): parse (diagnostics with line and column) → canonical form and `rule_hash`/`law_hash` → sorts → bounded model check → name resolution in the code graph → traceability (`no_check`, `unknown_rule_tag`, `spec_drift`, `rule_not_planned`, `unknown_rule`) → `.spec` printing → runtime hits (`rt::when`, `rt::examples`, feature `rt`, written to `$LAW_HITS_DIR/hits.tsv`) → verdicts. Rules are tied to tests by `// CTDD: <id>` comments read by the code graph (R).

| Fact | Evidence |
|---|---|
| `law compile --check` passes at `225e5c23`; `law verify` fails: `INV-01..03`, `REF-01..03` all `VACUOUS 0 of 10` | X `cargo run -p anvil --all-features -- law compile --check` (rc 0); `… law verify` (output as quoted) |
| Cause: no test outside `crates/ctdd/tests/rt.rs` and `law_tests.rs` fixtures calls `rt::when`; `anvil-agents` does not depend on `anvil-ctdd`; `anvil` depends on it without feature `rt` | X `grep -rn 'rt::when' crates`; R `crates/cli/Cargo.toml:13` |
| Verdict order: `Fail` (a tagged test failed) → `Missing` (no tagged test) → `Drift` → `Vacuous` (hits below the rigor minimum, or an `\example` never read) → `Pass`. `Vacuous` blocks only at rigor `Full`; minimums Full 10, Std 3, Gen 1 | R `crates/ctdd/src/verdict.rs:82-134`, `crates/ctdd/src/spec.rs:53-56` |
| Hits are raw lines: ten identical `when(id, true)` calls pass a Full rule | R `verdict.rs:111`; fixture `law_tests.rs:92` |
| `verify` passes `drift = &[]`; drift is refused earlier (`law_drift`) by the embedded `compile --check`, so a `Drift` verdict is never produced | R `law.rs:654-664`, `law.rs:753` |
| Verdicts are stored in one file `law-verdicts.json` beside the store, keyed by repository path, with `git rev-parse HEAD` and a time; no law hash, no spec hash, no dirty-tree mark, last write wins; `law status` shows them without comparing to the current head | R `law.rs:337-382`, `law.rs:415-498` |
| No gate runs `law verify` or reads a verdict: not the prechecks, not the merge gate, not `scripts/ci.sh` | R `AC:1735-1864`; X `grep 'law verify' scripts Makefile` |
| Model check: only domains with `\transition` or `\temporal` rules and an `\initial` state; breadth-first, bound 8, cap 10⁶ states. `agents.law` has only invariants and refusals: nothing is explored | R `crates/ctdd/src/check.rs:46`, `:202-242` |
| Skeleton lock: sealed at skeleton submit when the sheet cites rules; tests must be red (`vacuous_red`, `not_compiling`, `not_run` refuse); at code submit `verify_task_bounds` and sealed bodies refuse `sealed_changed`, `sealed_removed`, `law_locked`, `file_outside`. Rust only; none in Light; none without cited rules | R `crates/ctdd/src/lock.rs:76-125`, `AC:1061-1229`, `crates/diff/src/bounds.rs` |
| A `.law` edit after the skeleton is validated refuses the code submit (`law_locked`) for cited domains only; before the seal, nothing re-checks the validated sheet; stored verdicts and validated phases are never invalidated | R `AC:1775`, `AC:1844-1854` |
| Code submit does not run the tests: green is not checked; "wrong case tried" is not checked; mutation is suspended | R `AC:1813-1850`; D `AGENTS.md` |
| Diagnostics: `{code, line, col, message}` 1-based, start only, no end, no file in the struct; model-check findings use the rule's line and column 1; `unknown_rule_tag` has line 0 and no file; precheck and lock findings line 0 | R `crates/ctdd/src/diag.rs:4-10`, `law.rs:160-228`, `crates/ctdd/src/trace.rs:96`, `AC:1222-1229` |

Four levels must stay distinct: a **test passed** (tagged tests are green today), a **rule exercised** (0 activations today), a **model checked** (bounded exploration of enumerated state machines, never of the Rust code), a **formal proof** (none exists).

**E-1 branches (read only, not modified).** #482 (`exp/e1-anvil`, `c7d1f419`, +1012/−32): `when(id, case, guard)` writes `hit<TAB>id<TAB>case` and verdicts count distinct cases; `tools/list` filtered through `listed_for` (INV-02 resolved to a function production never called); generated card cases with independent labels; dev-dependency `anvil-ctdd/rt` in `anvil`. #483 (`exp/e1-engineer`, `14f48506`, +260): engine unchanged, one seeded property test per law, de-duplication in a test helper, dev-dependency in `anvil-agents`. Both add `\checks` to `agents.spec`; `git merge-tree` shows small conflicts in `law_tests.rs` and `agents.spec` (X, sub-audit). Their claims (`law verify` exits 0, 10 of 10 mutants detected) were not re-run here. They are experimental arms of the December protocol: reuse is a pilot decision ([05](05-breakdown.md), AR-A8).

## 7. Responsibilities today

| Actor | Can do | Evidence |
|---|---|---|
| Pilot (GUI route, presence) | decide, reopen, amend, cycle-set, settle, abandon, verdict, launch, attach, send, gesture grant/revoke/send-back | R `crates/cli/tests/pilot_only/base.txt`; `serve/routes.rs:462-499` |
| Any non-untrusted caller, a session included | `agents.chantier.end` (declared `mutating`, not `pilot`) | R `AE:100-105` |
| Cycle session | submit its work item's current phase, deposit questions, read replies; **full shell and file access** (`Mode::Auto`, `tools: None`) | R `card.rs:249-258` |
| Orchestrator session | launch, stop, resume sessions, read progress | R `card.rs:202-222` |
| Nobody | reconcile owed launches, reap phantom sessions, detect a forge merge, notify the pilot (the bell is "not implemented yet") | R `crates/web/ui/src/App.tsx:278` |

## 8. Differences with B rev 2.1 (`d6d627a7`) vs the reviewed `50340734`

Rev 2.1 changes only B's documents: the comparison holds facts only, report context revision, merge freshness on context, qualifications list, adapter confinement (X `git diff --stat 50340734 d6d627a7`). For A the relevant parts are unchanged: the four events of [04 §Review events](https://github.com/quentinhaenn/openarbitre/blob/d6d627a7/.ctdd/cadre/mvp/decision-diff/04-architecture.md), RB-L3/L4 (request id, idempotent answers, no-session rule), `cycle_doc_revision` as a reference type (RB-E1), and the boundary table giving A "transitions, routing clarification and rework, cycle documents in the store (ST-197)".

**Revision 2 re-read B at `f9129cfa`** (rev 2.2 `a07d77b8` plus the pilot's validation; R `git log d6d627a7..origin/docs/mvp-b-framing`). What changes for A: a rejection belongs to the decision's lineage, survives `stale`, `withdrawn` and ambiguous successors, and only a later human verdict on that decision clears it (RB-L6); `rejected` is never overridable at B's gate (new "Rejections" row). B's gate has no dimension for the cycle's phases (R B 04, merge gate table). The four events and RB-L3/L4 are unchanged. B's boundary table gives B "events to agents" and the `call.rs` injection, and A "routing clarification and rework". [04 §5](04-architecture.md#5-contract-with-b) follows this revision.
