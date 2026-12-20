# ST-208 devil's advocate on the plan (phase 4)

Independent read of `04_plan.md` against `01_story.md`, `02_specs.md`, `03_archi.md`, `zones.toml`, `state.json`, the framing (`cycle/03..05`, `cross-review-ab.md`, `execution.md`), the ST-199 contract (`origin/story/st-199-line-map:docs/contract/ST-199.md`), the F-STORE and F-ATLAS branches, and the code at the worktree base. Claims marked "measured" were run on a scratch repository (git, macOS).

Pilot decisions PD-1..PD-4 are not attacked. Each objection checks whether the plan honours them.

## Verdict

**Go with amendments.** O-1 is blocking: the plan has tests its own brief cannot turn green. Fix it in `04_plan.md` before the skeleton. Fix O-2..O-10 in the plan before the skeleton of the task they name. Minors can be fixed during the work.

## Objections

**O-1 (blocking) T-16 contradicts itself and the specs, and PD-3 still leaks empty and binary files.**
- Evidence: T-16 keeps "the `+++ b/` parser is unchanged" (`04_plan.md:152`) but lists the red tests `mode_only_change_is_seen` and `binary_file_is_seen` (`:155`). RG-208-39 (`02_specs.md:262`) says the opposite: mode-only and binary files stay absent, recorded as the expected value. The parser (`agents_chantier.rs:1257-1279`) only creates a `Changed` on a `+++ ` line.
- Measured with `--no-renames -U0`: a mode-only change, a binary change, and the creation or rename of an empty file emit no `+++` line. So a `git mv` of an **empty** (or binary) Gen file to a Full path vanishes from `file_not_planned` and `full_zone_in_light` (`precheck.rs:120-158`) on the very `Renames::Off` path the plan keeps. PD-3 holds only for a non-empty text file.
- Fix: take the path set from the existing B helper already used at `agents_chantier.rs:1105` (`anvil_diff::repo::changed_between`, `--name-only --no-renames -z`). Keep the hunk parser for the added lines only. Add `pure_rename_of_an_empty_gen_file_to_full_is_seen`. Then either drop the two contradicting tests or keep them and record the behaviour change in the PR body: mode-only and binary files become visible and may raise new `file_not_planned` findings. The pilot confirms, because this is PD-4's per-site decision.

**O-2 (major) The fix to the frozen `CANON` is incomplete, in the wrong file and too late.**
- Measured: a repo-local `diff.orderFile`, and the env vars `GIT_CONFIG_COUNT`/`GIT_CONFIG_KEY_0`/`GIT_CONFIG_VALUE_0` and `GIT_CONFIG_PARAMETERS`, all reorder the `CANON` output. The patch hash then differs. `GIT_CONFIG_GLOBAL`/`NOSYSTEM` do not cover them. A repo-local `core.bigFileThreshold=1` and `.git/info/attributes` (`-diff`) turn a text file into `Binary files ... differ`. `GIT_DIFF_OPTS` (archi finding 1) is one case of this class, not the whole class.
- The plan's scrub list (T-11, `04_plan.md:103`) and the hostile cases (RG-208-37, T-10) miss all of these. T-11 also writes the amendment as a row of `docs/contract/ST-208.md`, while `CANON` lives in `docs/contract/ST-199.md`. That makes two sources for one command, and B's RB-B6 would not inherit the fix.
- ST-199 (PR #500) is **not merged yet**. The cheapest fix: amend `CANON` in ST-199's contract before it freezes. Add `-O/dev/null` (measured: it overrides `diff.orderFile`; `-c diff.orderFile=` is fatal) and scrub `GIT_DIFF_OPTS`, `GIT_CONFIG_PARAMETERS`, `GIT_CONFIG_COUNT`, and the `GIT_DIR` family with one shared helper taken out of `fetch_pull` (`wiring/diff.rs:164-171`, not a copy). Record the local-attributes and threshold ceiling in a `ponytail:` comment.
- This is mandatory stop 1/3 and goes to the pilot at this plan validation, not in T-11. Also add an `orderFile` case and a `GIT_CONFIG_COUNT` case to the hostile test.

**O-3 (major) Patch identity is not byte for byte as the plan types it.**
- Evidence: `normalise(diff: &str, ..)` and `canon_diff -> Result<String, String>` (archi `:104`, `:126`).
- The existing reader uses `String::from_utf8_lossy` (`agents_chantier.rs:1257`). If `canon_diff` copies that, two different non-UTF-8 bytes (a Latin-1 text file, no NUL, so git treats it as text) both become U+FFFD: a one-byte change keeps the patch. That is a false accept.
- `str::lines()` strips `\r`, so a CRLF-to-LF change inside a PR line is also invisible.
- RG-208-30 keeps mode lines, `new file mode` and `\ No newline at end of file`. T-12's tests check none of them.
- Fix: read the git output as bytes and split on `b'\n'` only. Add red tests: `non_utf8_byte_change_changes_the_patch`, `crlf_to_lf_changes_the_patch`, `mode_change_changes_the_patch`, `empty_file_added_changes_the_patch`, `no_newline_marker_changes_the_patch`.

**O-4 (major) Replay ignores the payload, so a second tab's different decision is silently dropped.**
- Evidence: RG-208-9 (`02_specs.md:98`) and T-3's brief "compares no payload" (`04_plan.md:47`).
- Two tabs at rev 4: tab A sends `amend [X]` and tab B sends `amend [Y]`. Both have the key `4:amend`, so B gets `already: true` and believes Y was applied. The same happens for `back-code` with a different note or citations.
- Fix: put a payload digest in the key (`<rev>:<option>:<sha8 of canonical payload>`). Same rev and option with another payload gives `rev_stale` with the current state. Add the test `same_rev_other_payload_is_rev_stale_not_already`. This changes RG-208-4/9 (a contract row), so the pilot signs it.

**O-5 (major) Items left `to_validate` at deploy can never be validated.**
- Evidence: RG-208-8 says "a different or **empty** digest gives `gesture_changed`". Old `submitted` entries have no `digest` (`chantier.rs:155-167`; `submit_with` stores only `base` and `warnings`). RG-208-48 (`02_specs.md:323`) still promises "validate with the right rev and digest works" on F-STORE `s1`, which is exactly such an item (`at-12` `to_validate`, `[created, submitted]`).
- The deployment step only says "no live session"; `s1` has none, so it passes that step and is then stuck. The pilot's only way out is `back-sheet`.
- Fix: for an old entry with an empty digest, compute the expected digest lazily, the same way as the lazy patch (sheet: `sheet_view.digest` at `base`; other phases: `sha256(base "\n")`). Test it on `s1`. Also correct RG-208-48's lazy patch: old entries hold the submitted head in `base`, not `head`.

**O-6 (major) `close_merged` would read Git and the forge under the global lock, and leaves a merged-outside-cycle item live.**
- Evidence: `close_merged` takes `lock(data)` before `rec.gate` (`agents_end.rs:791-802`). T-18 replaces that call "by the same call" with `pr_change`, which fetches over the network with a deadline. That breaks archi §6 rule 1: reads happen outside the lock, bound to `rev0`.
- Also, `close_merged` runs only after `prs.merge` succeeded (`with_close`, `call.rs:134`). A gate failure there is by definition a merge outside the cycle. Yet AC-19 only warns `close_not_ready`: the record stays live, sessions stay unfenced, and S-A2's reconciler may relaunch until someone calls `end`.
- Fix: read the change before the lock and re-check `rev0` under it, as `end_run` does. Ask the pilot for an amendment: a failed gate after a real merge takes AC-20's path (system `end`, `outside_cycle`, `cycle_bypassed`) instead of `close_not_ready`.

**O-7 (major) The plan hands the gesture-merge race to Q-B1, but Q-B1 does not cover gesture merges.**
- Evidence: archi §6 rule 5 and §7 say "a push between the gate and the merge is B's `merge_verdict(pr, head)` at Q-B1". But B.3 wires `prs.rs` and `serve/gate.rs` (`execution.md` B.3 row). Gesture merges run a session command through `agents_exec.rs:228` and `agents_pilot.rs:320`, which never pass through B's gate.
- Also, `prs.merge` (the Review screen button, `Review.tsx:174`) stays gated only by B's gate until B.3, although `execution.md`'s S-A1 stop names "merge gate (gesture merges, `prs.merge`)".
- Fix: in T-18, `cycle_gate` returns the head it validated. The PR 2 body states that the gesture-merge window remains open, with the upgrade path: pin the merge command to that head (`gh pr merge --match-head-commit <sha>`) or give the executor a forge merge with the head. Also state the `prs.merge` gap until B.3 at PR 2's stop.

**O-8 (major) F-STORE `s4` cannot express "attempt 2" with the plan's attempt definition.**
- Evidence: `s4/at-10` and `s2/at-10` have the same history (7 entries, last `validated`, `expected.json` on `story/st-202-f-store`), so `attempt()` gives 7 for both. Yet `s4` labels it `a2` ("a1 ended with no record").
- T-6 says it "maps `attempt` and updates `expected.json` literally". Mapping a label to a position needs an extra history entry in `snapshot.json` (a `resumed`), which changes K0.4's fixture and its S4 meaning.
- Fix: write the mapping rule in the plan. Labels become positions; the `s4` snapshot gains the entry that started a2; this is a K0.4 fixture change reviewed by its owner. Otherwise use a hand-built record for the "attempt 2, no record of attempt 1" test.

**O-9 (major) The PR locator (`review`) binds the gate but has no `rev` and no history, and fenced sessions can still set it.**
- Evidence: `review()` writes the `review` field with no entry (`agents_chantier.rs:1883-1889`). The pilot may change it "any time", and O-17 leaves sessions unfenced.
- `merge_gate_in`, `pr_change` and `cite_invalid` (AC-21) all read it. A stale tab or an old-attempt session can therefore re-point the item's PR without moving `rev`.
- Fix: the pilot's change of a non-empty `review` takes `rev` and appends an entry. A session's first `review` goes through `session_fence`. If the pilot prefers to keep it as is, state the gap.

**O-10 (major) The only test of the lock is a race.**
- Evidence: T-5's wrong case is "drop the lock around `apply`; the double-validate test (two threads) goes red" (`04_plan.md:72`). A sequential double `validate` passes without the lock, because the replay key catches it. A two-thread test fails only if the threads interleave, so it is flaky and fails to catch the bug most of the time.
- Fix: make the test deterministic: a test seam (a closure called between `write_stored` and `apply`) runs the competing event, and the test asserts `rev_stale` or `already`. The same applies to T-17's "read the head twice" wrong case.

**O-11 (minor) Scenario coverage.**
- S4-V12 is tested with a pilot `resume`, but the scenario is "the reconciler moved the item": plant a system `validated`/`ended` entry instead.
- AC-11 / scenario 17 says "pure and wiring", but there is no wiring test that `amend` fences old sessions and launches once.
- S2-V13 (reopen code with a citation, new attempt, `pr_patch_changed` against H1) has no named test.
- S1-V14 is covered only implicitly.
- Add the three tests and name the scenario ids in the test names or tags.

**O-12 (minor) F-ATLAS is used for things it does not contain, and the test location is unclear.**
- `main_head` touches only `src/api.rs` and `src/lib.rs`. No F-ATLAS commit inserts lines above line 42 of `share.rs` or edits three lines away, although T-12 and T-15 say "Consumes F-ATLAS". The tests must add those commits on top of `b0`; say so.
- `atlas.rs` lives in `crates/agents/tests/common/`, and the `CANON` builder is `pub(super)` in `crates/cli`. Every test that needs both runs in `crates/cli` with a cross-crate `#[path]`. Write that down, so that nobody adds a second git diff in `crates/agents/tests` (AC-14).

**O-13 (minor) Start rule and sizes.**
- The plan says PR 1 needs F-STORE only, but `execution.md` starts S-A1 after K0.1, K0.3 and K0.4 are merged (#497, #498 and #500 are still open). Either wait, or ask the pilot.
- Six L tasks (T-3, T-5, T-6, T-14, T-17, T-18) in a unit sized L puts stop 5 ("over twice its size") within reach. Split T-17: (a) submit records the change; (b) the `rebind` action and the diff/commits view.
- State that for the graph, "S-A1 merged" means PR 2 merged. S-A2 and S-A4 (Start after S-A1) wait for PR 2, which sits on the critical path behind ST-199, ST-201 and the O-2 signature.

**O-14 (minor) Tests that repeat a constant.**
- `table_has_forty_cells` asserts the count of a constant table. `canon_args_equals_the_contract_text` asserts a literal copy of the contract. `AGENTS.md` rejects tests that repeat the tested constant.
- Fix: delete the first (`generated_state_by_event_matrix_matches_table` covers it). For the second, read the `CANON` block from `docs/contract/ST-199.md` at test time, so that the O-2 amendment cannot drift.

**O-15 (minor) Deployment of PR 1.**
- The built UI is not committed. A server running PR 1 with an old bundle refuses every pilot write with `rev_stale`.
- Add to the PR body's deployment step: rebuild with `scripts/build-ui.sh`. Any CLI, skill or script that calls `agents.chantier.decide`/`reopen`/`amend` must send `rev`.

**O-16 (minor) Speculative types and a third hash helper.**
- `Check::Failed(&str)` and three named `Checks` fields are S-A5's design: only `NOT_REQUIRED_YET` is ever passed here. Keep the input (open question 4), but make it a minimal type that S-A5 extends.
- `patch_id` should reuse `session::hex(&Sha256::digest(..))` (`agents_chantier.rs:1318`) instead of adding a helper.

## Checked and holding

- `sha2` is already a dependency of `anvil-cli` (`agents_chantier.rs:30`, `agents_phase_docs.rs:9`). `proptest` is already a dev-dependency of `anvil-agents`. No new dependency.
- No history truncation exists (`chantier.rs`), so `rev = history.len()` is monotone.
- `cycle-set` does not touch a record.
- The closing push in the same batch as the entry, and the launch driver after unlock with `phase_changed`/`launch_exists` treated as superseded, are sound.
- `merge_gate_in` takes no lock in the gesture paths (`agents_pilot.rs:320`, `agents_exec.rs:228`).
- The zones are correct: no existing zone is lowered, and `refusal.rs` is already Std.
- PR 1 leaves the merge gate on `main` exactly as it is today (`rec.gate` only), so it is not less safe than `main`.
- PD-1, PD-2 and PD-4 (per-site decision, no mechanical swap) are honoured. PD-3 is honoured except for O-1.
