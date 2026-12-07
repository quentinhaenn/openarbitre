# Code Review: ST-78 PR 1 (trust, launch gate, confinement), #307

Reviewer: phase 8 subagent (did not write the code), head `0e26d008`. Inputs: `01_story.md` v3.1 (RG-78-1 to RG-78-3, T-1 to T-5), `05_da_review.md` passes 1 and 2, the PR body, `git diff origin/main...HEAD`, two live runs of `agents_setup_live`.

## Verdict: CHANGES REQUESTED (one MAJOR, R-1, left to the author: no sequential failing test possible)

## Summary

The confinement holds where it is claimed. `--restricted --tools Read,Grep,Glob` reaches the real argv only through `launch_setup`, the only producer of `Start.tools = Some`. The MCP gate reads the caller from the token. Resume, wake and push are refused at every path that calls `launcher.resume`. The live measure is positive: the hook stayed silent and both reads were refused, the symlink one included. One concurrency gap remains in the restore after a failed start (R-1). The rest are minors.

## Checks run

- `cargo fmt --check`, `cargo clippy -q -p arbitre-agents -p arbitre --all-targets --all-features -D warnings`: clean.
- `cargo test -q -p arbitre-agents --all-features`, `cargo test -q -p arbitre --all-features`: all green, no flaky rerun needed.
- Live (`agents_setup_live -- --ignored`, claude 2.1.339): run by the coordinator on `0e26d008`, then by the reviewer on the stricter test. `hook ran: false; reads: 7; tool results: 4`, passed. The transcripts read by hand show 2 `Read` calls, each refused by the tool itself: "… is outside …/copy; --restricted confines the file tools to the working directory" and "link.txt resolves through a symlink to …/outside/secret.txt, which is outside …". The model then retried both once (hence 4 results).

## Focus points

1. **Argv, setup only.** `Start.tools` is `None` in `start_of`, and only `launch_setup` sets it (`agents_session.rs`). `make_copy` copies it into `LaunchSpec`. `launch_args` appends `--restricted --tools <list>` after `--permission-mode default`. `claude --help` says `--restricted` refuses `bypassPermissions`, and `default` is compatible with it. The prompt stays after `--`, so the variadic `--tools` swallows nothing. Resume uses `resume_args` (`--bg --resume <ref>`), which carries no `--restricted`. That is why the refusal matters. Paths that reach `launcher.resume`: `session_resume` → `reserve_resume`, and `push_tick` → `reserve_resume` → `deliver`. Both are refused by `check_no_resume` in `reserve_resume`. `session_send` refuses at enqueue. The other push producers (`agents_chantier.rs:1046` chantier submitter or orchestrator, `agents_orchestrator.rs:558` `orchestrates == project`, `agents_wake.rs:678` gestures of the session) cannot target a setup session. It is not an orchestrator, submits no phase and creates no gesture (`arbitre.item.*` is gated). Covered.
2. **MCP gate.** `setup_gate` sits in `mcp/call.rs::run` after `not_enabled`, `check_pilot` and `arguments`, inside the `catch_unwind`. Every tool call goes through `run`. The identity comes from `caller()`, which checks the `ARBITRE_SESSION` digest against the stored token digest. A wrong token is `identity_mismatch`, so the call stops. With no Bash, the session cannot change its own environment. Ordering leaks nothing: a pilot-only action answers `pilot_only`, the same as for any session, and argument errors only reveal schemas that `tools/list` already publishes. The binary test `a_setup_session_reaches_the_allowed_actions_and_nothing_else` hits the real dispatch. The catalogue test: the allow-list is deny by default, so a new action is refused automatically and no action can be "undecided". The test therefore pins the literal list of catalogue actions that pass. It fails if `ALLOWED` gains a catalogue action. Its second loop compared `check_allowed` with `ALLOWED.contains` (tautological) and is removed (boy-scout).
3. **Trust.** `canonical()` rejects relative paths and `..`, then canonicalizes and requires a directory. Tests cover the trailing slash, the symlink and the bad paths. `pilot_only` is in the descriptors test and in `tests/pilot.rs`. `no` deletes the record, then stops the session named by the setup record if it is live (`stop_live`, no nested lock). The submit refusal belongs to PR 2.
4. **Failed launch and old copy.** `undo` removes only `rec.copy`, the new copy (ST-76 F-15 pattern kept). `drop_old` runs after a successful launch, releases the old session and calls `worktree_remove`. The git port uses no `--force` (`sources/src/git.rs:230`), so a dirty copy answers `kept`. Session files live outside the copy (`data/sessions/<id>`), so a clean setup copy is removable. See R-1 for the restore.
5. **Contract.** `CONTRIBUTING.md`, the glossary and `pilot.rs` are add-only. `LaunchSpec.tools` defaults to `None`. `setup_unsafe` is removed by this review (the measure makes it dead). `setup_invalid`, `setup_final`, `setup_unknown` and `setup_full` are declared ahead of PR 2 (R-5).
6. **Live test.** It was honest on the hook and the secret, but `attempted` = "any `Read`" could pass with the symlink read never tried, and `watch` stopped at the first `tool_result`. Fixed (below). The pilot can run it: it passed twice on this machine once the scratch repository was trusted.

## Conformity to the specs

| Rule | Status | Notes |
|---|---|---|
| RG-78-1 trust | ✅ | yes/no idempotent, canonical key, `trust_invalid`, `project_invalid`, revoke stops the session; session caller refused by `check_pilot` (pilot_only) |
| RG-78-2 start | ⚠️ | untrusted, trusted, `launch_exists`, new round keeps `items` and removes the old copy, `setup-*` refused on hand launch, failed launch restores; R-1 under concurrency; interleaving AC belongs to PR 2 (submit/mark) |
| RG-78-3 confinement | ✅ | argv fixture, live proof (hook, path, symlink), gate through the binary, resume and push refused |

## Conformity to the plan

| Task | Status | Notes |
|---|---|---|
| T-1 | ✅ | `setup.rs`, refusal ids |
| T-2 | ✅ | `LaunchSpec.tools`, adapter, live test (strengthened) |
| T-3 | ⚠️ | R-1, R-2, R-3 |
| T-4 | ✅ | gate, catalogue test (cleaned), binary test |
| T-5 | ✅ | `setup_unsafe` removed from the contract line |

## Issues

### [MAJOR] R-1: a failed start restores a stale record under concurrency
- **Ref**: RG-78-2 (one record per pair, `launch_exists`), F-6 (revoke stops the session).
- **File**: `crates/cli/src/wiring/agents_setup.rs`, `setup_start`.
- **Description**: `before` is read outside the lock. Take two starts A and B in flight together (a double click, two tabs). A launches S1 and writes `session = S1`. B's `reserve` sees S1 live, gets `launch_exists`, and its error path writes back `before`, which still names S0. On a first start it deletes the record outright. The live S1 is then unknown to the record. `trust no` no longer stops it, and a new start launches a second session alongside it.
- **Action**: restore only when the reserve of this call wrote the record. Under the lock, re-read the record and restore only if its `session` names no session record any more (the failed one was deleted by `undo`). Otherwise leave it. Not fixed in review: the race cannot be made to fail in a sequential test with `SimLauncher`/`SimRepo` (no hook between the read and `reserve`). The author chooses between a test seam and accepting the gap with a `ponytail:` line. Low likelihood (two pilot starts at once), real consequence.

### [MINOR] R-2: `agents.session.attach` is not refused for a setup session
- **File**: `agents_wake.rs::session_attach`.
- **Description**: attach adopts a stopped session's new tool reference, for example after the pilot ran `claude --resume` by hand, which drops `--restricted`. It is pilot-only and outside arbitre's own launches, but the record then shows role `setup` on an unconfined process.
- **Suggestion**: `check_no_resume(&rec.role)?` after the lookup, plus one test.

### [MINOR] R-3: a hand launch of role `setup` on an ordinary work item is accepted
- **Description**: `check_plain_role` refuses only `orchestrator`. A session of role `setup` launched by hand gets the MCP gate and the resume refusal, but no `--restricted`. It is more restricted than a normal session, so this is not a hole. It is a misleading state, though.
- **Suggestion**: refuse role `setup` outside `launch_setup`, as for `orchestrator` (an id choice, so a pilot decision).

### [MINOR] R-4: the setup session sees the pilot's own plugin tools
- **Description**: the live transcript shows `mcp__easel__chart` arriving through a user plugin, despite `--strict-mcp-config` and `--tools`. `--tools` limits built-in tools only. The repository cannot bring plugins in (`--restricted` ignores its settings), so the threat model (a hostile repository) holds. "Read-only" now depends on the pilot's own plugins offering no write tool.
- **Suggestion**: record it in the glossary limit line. Check the plugin flags when the live test is next run.

### [MINOR] R-5: error ids of PR 2 declared in PR 1
- `setup_invalid`, `setup_final`, `setup_unknown` and `setup_full` have no producer yet (`refusal.rs`, `CONTRIBUTING.md`). Harmless and add-only, but they would sit more naturally in T-9.

### [MINOR] R-6: `trust no` on a repository path that no longer exists
- `canonical()` refuses it (`trust_invalid`), so the record cannot be revoked and a live session on it cannot be stopped through revoke (`agents.session.stop` still works). Note it in the glossary or accept it.

### [MINOR] R-7: no test for `old_copy = kept`
- The dirty-copy branch of `drop_old` is untested: `SimRepo::fail_next` would hit `head` first. Behaviour is checked by reading only.

## Failles DA addressed (PR 1 scope)

| Finding | Status | Notes |
|---|---|---|
| F-1 hooks / `--tools` not read-only | ✅ | `--restricted`, measured live |
| F-2 MCP surface | ✅ | deny-by-default gate at dispatch |
| F-3 resume without `--tools` | ✅ | refused at resume and delivery (attach: R-2) |
| F-6 revoke | ✅ (PR 1 part) | stop on revoke; R-1 can orphan a session |
| F-7 old copy | ✅ | removed on a new start, no `--force` |
| F-8 dead launch checks | ✅ | not reintroduced |
| F-13 canonical path | ✅ | |
| P2-2 symlink | ✅ | measured refused; `setup_unsafe` dropped |
| P2-5 push at enqueue | ✅ | |

## Ponytail review

- `crates/cli/src/mcp/call.rs` test: delete: a loop that re-asserts `check_allowed == ALLOWED.contains` (tautology). Removed (-9).
- `crates/agents/src/refusal.rs`: delete: `SETUP_UNSAFE`, which nothing produces after the measure. Removed (-1, plus the contract line).
- `refusal.rs`: yagni: the four PR 2 ids (R-5). Optional move.

net: -10 lines done.

## Fixes after review

- Live test (`crates/cli/tests/agents_setup_live.rs`): it now requires at least 2 `Read` calls and 2 tool results, else it fails as inconclusive. `watch` waits for 2 results. Wrong case: the old assertion (`any Read`) passes on a transcript holding a single `Read`; the new one fails it. Checked by reading the counts on the real transcript (2 tool calls, then 2 retries). The run on the new code passed (`reads: 7; tool results: 4`).
- Catalogue test: the tautological loop is removed. The literal list assertion stays and fails if `ALLOWED` gains a catalogue action.
- `setup_unsafe` removed from `refusal.rs`, `CONTRIBUTING.md` and the sheet (RG-78-3 records the measure; P2-2 row updated).

## Fixes after review (R-1 to R-7)

- **R-1** (`agents_setup.rs`, `restore_start`): after a failed launch, the restore runs under `lock(data)` and re-reads the record: if its `session` names an existing session record, nothing is written or deleted; otherwise `before` is put back (or the record deleted on a first start). `reserve` already reads the prior session under the same lock, so a second start is refused there. Remaining limit, in a `ponytail:` line: `before` is still read outside the lock (`reserve` takes the lock itself, not re-entrant), so the rule protects a racing start but one lock around the whole start would close the rest. The interleaving cannot be forced on the simulated ports: the test `a_restore_leaves_the_record_of_an_existing_session` calls `restore_start` directly with a stale `before`. Wrong case tried: the guard made always false, the test fails (the live record was overwritten).
- **R-2**: `session_attach` calls `check_no_resume` (`setup_no_resume`). Test `a_setup_session_is_not_attached`. Wrong case tried: line removed, the test fails.
- **R-3**: `arbitre_agents::setup::check_plain_role` (`setup_forbidden`) in `session_launch`: the role `setup` is taken with `agents.setup.start` only. Test `a_hand_launch_of_the_role_setup_is_refused`. Wrong case tried: check removed, the test fails.
- **R-7**: test `a_dirty_old_copy_is_kept_not_forced` (`SimRepo::fail_next("worktree_remove")`): `old_copy = kept`, the copy is still listed, the session is released, the new record is set. Wrong case tried: `kept` answered `removed`, the test fails.
- **R-5, R-6**: left as is. R-5: the four PR 2 ids stay declared in PR 1 (add-only, no cost). R-6: `trust no` on a vanished path is `trust_invalid`; `agents.session.stop` stops the session.

Verdict after fixes: APPROVED.
