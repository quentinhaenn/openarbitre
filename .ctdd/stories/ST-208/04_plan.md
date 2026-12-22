# ST-208 plan (S-A1 Bound transitions)

Phase 5 in `state.json` (`5_plan`); the devil's advocate (`4_devil_advocate`, `05_da_review.md`, 16 objections, go with amendments) is folded in: see "Devil's advocate: accepted / rejected" at the end. Inputs: `01_story.md`, `02_specs.md` (RG-208-1..52), `03_archi.md` (sections 2, 4, 5, 8, 11). Code read at the worktree base; line numbers are the worktree's.

Two PRs, split as the architecture's section 8 (by layer of risk, not "pure then wiring"). Tests first: the skeleton session writes each task's red tests, a fresh coder makes them green without touching a test (`docs/decisions/tests-first-coder.md`); `git diff --name-only <start>..HEAD` checks it (AC-26). Mutation is suspended (sprint v4.1): "wrong case tried" is done by hand and listed per task in the PR body.

**Legend.** `[STOP]` = pilot stop (merge gate, Full zone review, docs/contract). Sizes S/M/L. "Reuse" = existing helper, no second implementation.

## Dependencies on other stories

| Needs | Used by | What it consumes |
|---|---|---|
| ST-202 F-STORE (K0.4) merged | PR 1 T-2, T-5, T-6 | `plant(store, project, profile)`: `s1` (AT-12 sheet `to_validate`, session `s-9` `inactive`) for replay, digest and fence; `s2` (AT-10 code `in_progress`, `s-7` active, #33) for the stale `rev`, `resume` and old-shape defaults (AC-22); `s4` (AT-10 attempt `a2` with `s-7` ACTIVE, AT-11, AT-12) for `launch_gate` by attempt. The "no record holds the attempt" case is NOT in `s4`: it is a separate no-session variant, built by the T-21 follow-up (ST-202). `unmapped` lists `attempt`: T-6 extends the loader mapping and updates `expected.json` literally. **Dependency (DA O-8):** `s4/at-10` and `s2/at-10` hold the same 7-entry history, so `attempt()` gives 7 for both while `s4` labels it `a2`. Label-to-position rule: label `aN` is the 1-based position of the entry that started attempt N; the `s4` snapshot needs one more history entry (a `resumed`) to carry it. ST-202 owns the fixture: T-21 asks for that follow-up; until it lands, the "attempt 2, no record of attempt 1" test uses a hand-built record. `plant_sim` for live sessions. Launcher faults are not needed here (S-A2). |
| ST-199 (K0.1/B `line_map`, contract `CANON`) merged **with amendment A1 (`canon-2`, signed and merged)** | PR 2 T-10, T-11, T-15 | `anvil_core::line_map::{Anchor, Carried, LineMap}`; the contract's duties 2 and 4 (anchor path, rename and copy) and 6 to 10 (shared list, environment, `unsafe_attributes`, git floor); regenerated F-AB04 (`canon-2` bytes). PR 1 does not need it. |
| ST-206 B.1 (`CANON_ARGS`) merged | PR 2 **Start after: B.1 merged** (T-10 onward) | The single shared argument list of the amended `CANON` (duty 6). PR 2 does not start until it is on `main`: T-10 cannot build the command without it and must not copy the tokens. The exact path of the export, the git-version check and any runner it exposes are read from B.1's merged code at skeleton time; whatever it does not export, `git_canon.rs` adds, with a note to B. |
| ST-201 F-ATLAS (K0.3) merged | PR 2 T-12, T-14, T-15, T-17a, T-17b, T-18 | Heads by name from `atlas::generate(&tmp)`: `b0`, `main_head`, `pr33_one.heads[0..4]` = `h1`, `h2`, `h3`, `h2_moved` (AB-04), `pr33_two.heads` (two hunks), `s1.h1` and `s1.h2` (merge of main, S1-V8: patch kept). Used as `#[path = "../../agents/tests/common/atlas.rs"] mod atlas;` from `crates/cli` tests (DA O-12: `atlas.rs` lives in `crates/agents/tests/common/`, the `CANON` builder is `pub(super)` in `crates/cli`, so every test needing both runs in `crates/cli`; no second `git diff` in `crates/agents/tests`, AC-14). **F-ATLAS has no head that inserts lines above line 42 of `share.rs` or edits three lines away** (`main_head` touches only `src/api.rs`, `src/lib.rs`): the tests add those commits on top of `b0` themselves, and T-21 requests the head from ST-201. PR 1 does not need it. |
| ST-203 / `main` `c94c4998` | all | `SimStore`, `SimLauncher`, `support::agents`. |
| A x B amendment A1 | PR 2 T-10, T-11 | **Signed by the pilot on 2026-12-20 and merged; the former mandatory stop 1 is lifted.** Nothing is amended from here. |
| K0.1 and K0.3 merged (`execution.md` S-A1 start rule) | PR 1 start | PR 1 starts after K0.1 (ST-199, #500) and K0.3 (ST-201) are merged, not on F-STORE alone (DA O-13); the pilot can waive this for PR 1 only (it uses neither). |

Merge order (AC-26, wave 3 table): PR 1 merges first and `agents_chantier.rs` first in A's order; PR 2 rebases on it. B.3 merges before S-A6. For the graph, "S-A1 merged" means **PR 2 merged**: S-A2 and S-A4 (Start after S-A1) wait for it, which puts PR 2 on the critical path behind ST-199 (A1 merged), ST-206 B.1 (`CANON_ARGS`) and ST-201.

### Canon-2 amendment A1 of ST-199's contract: signed and merged, stop lifted (replaces DA O-2's mandatory stop 1)

The pilot signed amendment A1 on 2026-12-20 and it is on `main` in `docs/contract/ST-199.md` (`segmentation` label `canon-2`, minimum git **2.45.0**). It supersedes the amendment this plan had drafted (`-O/dev/null`, a `GIT_DIFF_OPTS`/`GIT_CONFIG_*` scrub list, a ceiling sentence): the signed command pins ten holes (submodule `--ignore-submodules=none`/`--submodule=short`, `core.bigFileThreshold=2g`, `--attr-source`, `core.attributesFile`, `GIT_ATTR_NOSYSTEM`, `-O/dev/null`, `diff.renameLimit=1000`, `--no-lazy-fetch`, `--no-replace-objects`, `--full-index`) and states caller duties 6 to 10. S-A1 therefore **consumes, never copies**:
- **Duty 6, one shared list.** The tokens live in `CANON_ARGS`, the single argument list owned by ST-206 (B.1), merged before PR 2 starts. `git_canon.rs` builds `<old> <new> --` around it and never writes a token of `CANON`. `Renames::Off` (for `added_lines`) is **derived from that list** by three edits (`diff.renames=true` to `false`, drop `--find-renames=50%`, add `--no-renames`), pinned by a test; it is not a second copy.
- **Duty 7.** The child process holds no `GIT_*` variable but the three `CANON` sets: cleared, then set (B.1's runner if it exports one, else the same rule in `git_canon.rs`). The `fetch_pull` scrub list stays for fetch only.
- **Duty 8, refusal `unsafe_attributes`.** `info/attributes` of `git rev-parse --git-common-dir` non-empty or unverifiable: refuse. Never edited.
- **Duty 9, refusal `git_unsupported`.** `git --version` read once per process, below 2.45.0 or unparseable: refuse, diagnostic carries the binary path and version. 40-hex ids only; a non-zero exit is "no diff", never partial text.
- **Partial clone.** `--no-lazy-fetch` is in the command: a missing local object is a non-zero exit, the segmentation fails (RG-28); no detection, no implicit fetch; the caller fetches explicitly (`fetch_target` already does, outside `CANON`).
- **Duty 10.** Any change to a token, the empty-tree id or the floor is a new amendment and label; S-A1 changes none.
- **Mapping to S-A1's ids (plan choice, no new top-level id).** `unsafe_attributes`, `git_unsupported` and a failed command (`canon_failed`: non-zero exit, missing object, replace ref off) are reasons carried by the ids S-A1 already has, same spelling as the contract: at submit `precheck_failed` (fail closed, T-17a); at the gate, `close_merged` and `end_run` `patch_unreadable` (T-14, T-18); never "unchanged", never `Unmapped`-by-guess. `refusal.rs` (Std) gains three reason consts.
- **Ceiling kept:** hole 6 (system `gitattributes`) is covered by `GIT_ATTR_NOSYSTEM=1` and tested by hand only (needs root); files over ~1 GiB are binary whatever the pin; a binary or `-diff` file is `Unmapped` (T-13). Not a stop: the amendment states them.

## Zones (`zones.toml`, written beside this plan)

`full-paths.toml` keeps `chantier.rs`, `machine.rs`, `agents_session.rs`, `agents_chantier.rs`, `agents_exec.rs`, `agents_pilot.rs` Full (never lowered; `agents_exec.rs`, `agents_pilot.rs` untouched). `transition.rs`, `change.rs`, `git_canon.rs`, `agents_change.rs`, `agents_end.rs`, `lib.rs`, `laws/cycle.*`, every `*_tests.rs` and `crates/agents/tests/*.rs`: Full by omission, not listed. Listed: `refusal.rs` Std (add-only constants; already Std in ST-33, ST-36, ST-44, ST-78, ST-192, ST-196, ST-197, so **no existing zone is lowered**; the lowering marker of the architecture's O-22 is therefore informational); `progress.ts`, `Story.tsx`, `docs/**`, `AGENTS.md` Gen. Both PRs carry Full zones: Opus review pass and pilot stop before merge.

## Call-site grep for Git diff invocations (AC-17, repeated from the architecture; to be re-run at skeleton time)

| Site | Use | Decision |
|---|---|---|
| `agents_chantier.rs:1234` `added_lines` (called once, `:1827`, in `precheck_code`; test `agents_chantier_tests.rs:1786`) | zone predicate `full(path)` and added lines of a code submit | **Keep rename detection off**, built by `canon_args(.., Renames::Off)` (derived from the shared `CANON_ARGS` by the three rename edits, duty 6; same pins otherwise). Reason: with renames on, a pure 100% rename has no `---`/`+++` line, so a Gen to Full rename vanishes from the zone check; with renames off it is a deletion plus a creation and the new path shows with all its lines. Not a mechanical swap (PD-4); the canon-2 pins (attributes, bigFileThreshold, submodules, `--full-index`, no lazy fetch) only make it stable and give it the same refusals. Existing test stays unchanged unless its fixture needs the builder; if rewritten, the reason is stated (T-16). **[STOP] pilot confirms at plan validation.** |
| `agents_change.rs::read_change`, `carry_anchors` (new, PR 2) | patch, anchors, base-move diff | `canon_args(.., Renames::On)` (CANON). The only other builder call. |
| `wiring/diff.rs:148` `Command::new("git")` (`fetch_pull`) | fetch, not a diff | reused, scrubbed already; becomes `pub(super)` |
| `wiring/diff.rs:399` | `rev-parse` | no change |
| `wiring/law.rs:358` | `rev-parse HEAD` | no change |
| `crates/diff/src/repo.rs:203`, `diff-eval.rs:268` | B's | out of scope |

## PR 1 "Bound transitions" (no Git, no merge path; needs F-STORE only)

**T-1 W table as data** (PR 1; RG-208-11, 14, 15; size S).
- Files: `crates/agents/src/transition.rs` NEW (`At`, `Kind`, `Cell`, `at_of`, `cell`, `all`), `lib.rs`, `refusal.rs` (PR 1 ids as consts).
- Reuse: `Chantier::current()`, `end` field, `State`; refusal id constants of `refusal.rs`.
- Brief: `cell()` is an exhaustive `match` on `(At, Kind)`; 4 x 10 cells exactly as the RG-208-11 table; `Refuse` carries the id (`phase_transition_refused`, `phase_waiting`, `chantier_ended`, `session_fenced`, `phase_role_refused`). Guards stay in the transition. `all()` yields the 40 triples (no test counts them; `generated_state_by_event_matrix_matches_table` of T-3 covers the table, DA O-14).
- Red tests (`crates/agents/tests/transition.rs`): `launch_on_to_validate_is_phase_waiting`, `final_row_keeps_chantier_ended_and_session_fenced`, `end_on_all_validated_is_ok`, `rebind_on_in_progress_is_refused`.
- Wrong case: change one cell to `Ok` (validate on `in_progress`); `table_cells_match_rg_208_11` goes red.

**T-2 History, `rev`, attempt, entry fields** (PR 1; RG-208-1..5, 48; size M).
- Files: `chantier.rs` (`Actor`, `Entry` fields `actor`, `event`, `attempt`, `head`, `digest`, `cites`, `warnings`; `rev()`, `attempt()`, `event_at()`; `fields()`/`decode()` encode new fields only when non-empty, `actor` from `by` for old entries), `refusal.rs`.
- Reuse: `Chantier::fields`, `decode`, existing entry encoding; `Phase.round` stays display only.
- Brief: `rev` = `history.len()`; attempt = 1-based position of the latest entry of kind in `{created, validated, resumed, reopened, amended}` that left the phase `in_progress`, 0 when none; the `event` key sits on the last entry of a transition; no entry is ever rewritten.
- Consumes F-STORE: a hand-written old-shape literal in the pure test; the wiring check with `s2`/`s4` is T-6.
- Red tests: `rev_is_history_length`, `attempt_after_resume_is_entry_position`, `amend_readding_a_run_phase_gets_a_new_attempt` (AC-11), `empty_history_attempt_is_zero`, `old_entry_gets_actor_from_by`, `decode_roundtrip_of_new_fields`, property `rev_only_grows_and_no_entry_is_rewritten` over generated event sequences.
- Wrong case: reuse the attempt number after `amend`; the amend test goes red.

**T-3 `apply`: pilot events, order, replay** (PR 1; RG-208-6..10, 12, 13, 25, 26, 45 shape, 46 shape; size L).
- Files: `chantier.rs` (`PilotEvent`, `Applied`, `apply()` with the check order of RG-208-6, private bodies of `decide_in`, `reopen_with`, `amend`, `finish`; End/Abandon actor check; `cite_invalid` shape), `refusal.rs`.
- Reuse: existing `decide_in`, `reopen_with`, `amend`, `end_for`, `note_push` inputs; delete `Chantier::decide`/`reopen` shorthands unless a pure test still needs them (boy-scout); rewrite old tests that pin the old shape, never bend the code to them.
- Brief: order = unknown, replay, final, `rev_stale` (with `{rev, state}`), table cell (`transition::cell` first), digest (`gesture_changed`), specifics. The key is `<rev>:<option>:<full payload hash>` (DA O-4; payload = note, cites, targets, digest in a fixed order; the hash is the full 64-hex `session::hex(&Sha256::digest(..))`, kept whole in the internal key; its first 8 hex may be shown to the pilot, display only, never used for matching). Same `rev` and option with another payload is `rev_stale` with the current state, never `already`. Replay returns the recorded `at`; a key whose first try was refused is re-evaluated. **Amends RG-208-4 and RG-208-9 (contract rows): mandatory stop 2, the pilot signs at PR 1's stop.** `idle` is passed in. `end`/`abandon` by a session: `not_pilot_action` before `rev`.
- Red tests (`crates/agents/tests/chantier.rs`): `stale_rev_is_refused_with_state`, `validate_after_second_submit_at_rev_6_refused` (RG-208-7), `replay_returns_already_and_writes_nothing`, `same_rev_other_payload_is_rev_stale_not_already` (amend `[X]` vs `[Y]`; `back-code` with another note or citations), `old_entry_with_empty_digest_gets_lazy_expected_digest` (DA O-5, pure), `refused_key_is_not_a_replay`, `digest_mismatch_is_gesture_changed_before_table_message`, `no_non_pilot_event_validates_a_pilot_phase` (generated, RG-208-10, INV-A2), `resume_in_progress_needs_idle`, `back_q_on_to_validate_and_reopen_q_on_any_live`, `back_q_unknown_is_phase_invalid`, `end_by_session_is_not_pilot_action`, `cites_over_twenty_or_wrong_pr_are_cite_invalid`, `generated_state_by_event_matrix_matches_table` (AC-7, both directions).
- Wrong case: skip the `rev` check for `resume`; `stale_rev_is_refused_with_state` fails.

**T-4 `submit`, `fenced`, launch by attempt (pure)** (PR 1; RG-208-16..20, 22, 23; size M).
- Files: `chantier.rs` (`Submitter`, `Submission`, `submit()`, `fenced()`, `launch_allowed` + `phase_waiting` first), `machine.rs` (`Launch.attempt`; `amended` joins `next_launch`), `refusal.rs`.
- Reuse: `submit_with`, `next_launch`, existing launch message code.
- Brief: `submit` refuses in order `session_fenced`, `phase_changed` (`history.len() != expected_rev`), then role and state; a session is fenced when its attempt is not current, it is released or the item is final; `None != Some(cur)`.
- Red tests: `fenced_table` (attempt current/old/None, released, final), `submit_after_resume_by_old_attempt_is_session_fenced`, `submit_after_reopen_between_precheck_and_transition_is_phase_changed` (AC-5 pure), `launch_while_to_validate_is_phase_waiting`, `amend_with_nonempty_list_owes_a_launch`, `launch_carries_the_attempt`.
- Wrong case: compare attempt with `>=`; the old-attempt fence test fails.

**T-5 Pilot routes and `end`/`abandon` wiring** (PR 1; RG-208-6..10, 13, 25, 26, 49, 50 server side; size L; Full).
- Files: `agents_chantier.rs` (`Ask.rev/digest/cites`, `apply` call, replay output `{chantier, current, rev, already}`, `show`/`list` fields `rev`, `attempt`, `digest`, sheet digest stored at submit not recomputed), `agents_end.rs` (actors; system `close_merged` and reconciler without `rev`; `end_run` pilot with `rev`; patch half is PR 2).
- Reuse: `write_stored`, `decide_write`, `launch_machine`, `note_push`, `sheet_view` (proposal and base only), `lock`.
- Brief: parse outside the lock, one `apply` under the lock, one store batch (record, decision item, withdraw, note push); the launch driver runs after unlocking with `Some(next.attempt())`.
- Consumes F-STORE: `s1` (validate with right/wrong digest, double `validate` = one entry and one launch), `s2` (stale `rev` after a `resume`, S4-V12 shape: current state shown), `plant_sim` for the launch count.
- Red tests (`agents_chantier_tests.rs`, wiring): `double_validate_gives_one_entry_and_one_launch`, `stale_rev_via_the_route_returns_current_state`, `validate_with_old_digest_is_gesture_changed`, `session_end_is_not_pilot_action_and_writes_nothing`, `reconciler_end_needs_no_rev`, `show_returns_rev_attempt_digest`, `s1_item_without_stored_digest_validates_with_the_lazy_digest` (DA O-5: expected digest computed lazily for an old `submitted` entry with an empty digest; sheet: `sheet_view.digest` at `base`, other phases: `sha256(base "\n")`; `s1` `at-12` `[created, submitted]`; old entries hold the submitted head in `base`, not `head`), `pilot_review_change_takes_rev_and_appends_an_entry` and `session_first_review_goes_through_session_fence` (DA O-9, if decision 7 is accepted; otherwise the gap is stated in the PR body), `amend_fences_old_sessions_and_launches_once` (scenario 17 wiring, AC-11), `reconciler_moved_item_then_pilot_resume_is_rev_stale_with_state` (S4-V12: plant a system `validated`/`ended` entry, not a pilot `resume`), `reopen_code_with_citation_starts_new_attempt_against_h1` (S2-V13; `s2`; the `pr_patch_changed` half is PR 2), `released_session_submit_is_session_fenced_s1_v14` (S1-V14 named).
- Deterministic concurrency (DA O-10): a test seam, a closure called between `write_stored` and `apply`, runs the competing event; the test asserts `rev_stale` or `already`. No two-thread race test.
- Wrong case: drop the lock around `apply` (or read before the seam); the seam test goes red.

**T-6 Session side: two-step submit, closing push, fence, `Rec.attempt`, `launch_gate(expected)`** (PR 1; RG-208-16..24, 48; size L; Full).
- Files: `agents_chantier.rs` (`submit_by`, `launch_gate`, `Gate.attempt`, `launch_next`), `agents_session.rs` (`Rec.attempt: Option<u32>`, written at launch next to `phase` and `round`; one `session_fence` helper, `caller` untouched), `agents_end.rs` if the closing push needs it.
- Reuse: `note_push` pattern and `new_push(key, ..)`, `write_step_with` batch, `push_key(name, "handover", rev)`.
- Brief: step 1 outside the lock reads `rev0`, the head once, prechecks; step 2 under the lock `Chantier::submit` re-checks; the closing push is in the same batch so it exists iff the entry exists; `launch_gate` refuses `phase_changed` (field `attempt`) on a stale expected attempt, `launch_exists` keyed `(item, attempt)`; the driver treats both as "nothing to do"; hand launches pass `None`. Deployment step goes in the PR body: no live session at deploy; **rebuild the UI with `scripts/build-ui.sh`** (the built UI is not committed; an old bundle sends no `rev` and every pilot write is `rev_stale`, DA O-15); any CLI, skill or script calling `agents.chantier.decide`/`reopen`/`amend` must send `rev`; items left `to_validate` with no stored digest validate through the lazy digest (T-5).
- Consumes F-STORE: `s4` (AT-10 attempt `a2`, `s-7` active on `a2`; label-to-position rule of the dependency table), the no-session variant for "no record holds the attempt: fenced" (T-21 follow-up, ST-202; hand-built record until it lands), `s2` (old-shape `s-7` without `attempt`, AC-22), `s1` (handed-over `s-9` `inactive`).
- Red tests: `attempt_1_session_submit_after_resume_is_session_fenced` (AC-4), `second_launch_of_same_attempt_is_the_same_launch`, `resume_then_reopen_sheet_before_driver_gives_only_the_sheet_launch` (AC-9), `reopen_between_precheck_and_transition_is_phase_changed`, `accepted_submit_queues_exactly_one_closing_push`, `refused_submit_queues_none`, `record_without_attempt_holds_no_attempt_and_is_fenced`, `old_shape_records_read_with_defaults` (AC-22, `s2`/`s4`), `expected_json_attempt_is_mapped` (F-STORE `unmapped` no longer lists `attempt`).
- Wrong case: key `launch_gate` on `(phase, round+1)` again; the resume-then-reopen test fails.

**T-7 `laws/cycle.law` and spec** (PR 1; RG-208-51, 5, 10, 11, 16; size S; Full by omission).
- Files: `laws/cycle.law` NEW, `laws/cycle.spec` (written by `anvil law compile`), tags on the pure tests of T-1, T-2, T-3, T-4.
- Reuse: `transition::all()` is the data of the `\allow` lines; vocabulary `chantier`, `phase`, `State::{Closed,InProgress,ToValidate,Validated}`.
- Brief: `\domain cycle`, `\rigor Full`, header line "Vacuous until S-A5 PR 1"; `\transition TR-01`, `INV-01..03` (INV-A2, A1, A5 in the titles), `REF-01 session_fenced`. Exact tag form and entity resolution confirmed at skeleton time.
- Red test: `anvil law compile --check` (run by a test or the PR's checks) fails with `no_check` until the tags exist; `cycle_law_allowed_moves_equal_table_all`.
- Wrong case: remove one tag; `compile --check` reports `no_check`.

**T-8 UI sends `rev` and `digest`** (PR 1; RG-208-49, 50; size S; Gen).
- Files: `crates/web/ui/src/progress.ts`, `screens/Story.tsx`, `inputs.cases.ts` if cases are listed there.
- Brief: send `rev` on every pilot write and `digest` on `validate`; on `rev_stale`/`gesture_changed` show the returned current state; no other behaviour (C owns the redesign).
- Red test (`npm test`): `stale_validate_is_refused_and_current_state_shown` (server literal `rev_stale` rev 6, text contains "6").
- Wrong case: stop sending `rev`; the test fails.

**T-9 PR 1 contract, docs, `AGENTS.md`, close** (PR 1; RG-208-52; size S; Gen). **[STOP]**
- Files: `docs/contract/ST-208.md` NEW (add-only rows wired in PR 1: ids `rev_stale`, `session_fenced`, `phase_changed`, `phase_waiting`, `gesture_changed`, `not_pilot_action`, `cite_invalid`, output `already`, inputs `rev`, `digest`, `cites`, history fields, session field `attempt`; the `launch_gate` key change), `docs/glossary.md` (attempt, `rev`, the event key with payload digest), `AGENTS.md` (remove the line "Phases are closed in `state.json` in the PR that merges the story"; add one line pointing to the store, S-A4 completes the migration), `04_plan.md`/`state.json` phases.
- Brief: rows state the wire shape literally; nothing outside add-only, except the RG-208-4/9 key change (full payload hash in the key, 8 hex display only, DA O-4), a contract amendment the pilot signs (mandatory stop 2).
- Stop: pilot signs the contract rows and the `AGENTS.md` change; Opus review pass on the Full zones; local checks listed in the body (`cargo fmt --check`, clippy and nextest for `anvil-agents` and `anvil-cli`, `cargo test --doc -p anvil-agents`, `npm test`, `anvil law compile --check`); `make graph` not needed (no `Cargo.toml` edit, stated). Merge first.

## PR 2 "Validated change" (Git and merge gate; needs ST-199, F-ATLAS; rebases on PR 1)

**Split in two (2026-12-22), same tasks and stops.** ST-197 (#583, #589) rewrites `agents_chantier.rs`, so:
- **PR 2a, pure core**: `change.rs`, `chantier.rs`, `refusal.rs`; T-14 whole, the pure half of T-12, T-13 and T-15. Nothing calls it yet, so no behaviour changes.
- **PR 2b, wiring**, after ST-197 merges: T-10, T-11, T-16 to T-18, T-20, and the real-git half of T-12, T-13 and T-15.
- **PR 2c, citations** (2026-12-22): T-19. The interface sends no line citation yet, and it does not bear on what may merge; PR 2b keeps to the merge gate.

Choices made in PR 2a, where it differs from the text below or from `03_archi.md`:
| Text | PR 2a | Reason |
|---|---|---|
| `normalise` reads paths and hunks itself | new `LineMap::anchors()` in `anvil-core` (add-only, signed 2026-12-22, `docs/contract/ST-208.md`) | the anchor paths must be the ones `carry` compares; a second path parser could disagree |
| `blob_line` closure, `blob_id` | dropped: the `index` line of a binary section is kept | `--full-index` prints both full blob ids (T-13 allows it); PR 2b proves it on real git |
| `PrChange.unreadable` flag | `pr: Option<&PrChange>`, `None` is unreadable | unreadable facts cannot be compared by mistake |
| `CheckFact` placeholder | `checks: &[Refusal]` | the gate only forwards refusals |
| `end_with(merged, patch_ok: Option<bool>)` | `patch_ok: bool`, `false` when unreadable | `None` would have ended the item as `ended` |
| three `Entry` fields | one `Entry.change: Option<Change>`, stored flat as specified | a half-written change does not decode |
| `Submission.change` | PR 2b | its only constructor in the wiring is in `agents_chantier.rs` |

Open for PR 2b: after a `rebind`, `machine::tip` still starts the next copy at the last submitted head (RG-208-41), so a reopened phase does not contain the commits the pilot just accepted.

**T-10 `git_canon.rs`: the one `CANON` runner over the shared list** (PR 2; RG-208-29, 31; size M; Full).
- Files: `crates/cli/src/wiring/git_canon.rs` NEW (`Renames`, `canon_args`, `canon_diff` returning `Vec<u8>`, `merge_base`, `fetch_target`, `merge_commit_of`; `blob_id` only if T-13 keeps it), `wiring/diff.rs` (`fetch_pull` to `pub(super)`, `fetch_ref` sibling; its scrub list stays, for fetch only), `wiring/mod.rs`.
- Reuse: **`CANON_ARGS` of B.1 (ST-206), merged first; never copy a token (duty 6)**; `diff::checkout::{default_base, commit_sha, has_commit}`, `fetch_pull`'s deadline; no second Git runner.
- Brief: `canon_args(old, new, r)` is pure: `CANON_ARGS` + `<old> <new> --`; `Off` is the three-token derivation of the signed-pins section (a test pins it); 40-hex ids only (anything else is refused before running). The child holds no `GIT_*` variable but the three that `CANON` sets (duty 7). `merge_commit_of` = first parent of the merge commit whose second parent is the head; none gives `None`.
- Red tests: `canon_args_is_the_shared_list_plus_ids` (compares with B.1's export; no literal copy of the contract text, DA O-14), `off_differs_from_on_only_in_the_three_rename_tokens`, `non_hex_id_is_refused_before_running`, `child_environment_has_no_git_variable_but_the_three`, `merge_base_of_branch_and_main`, `merge_commit_of_finds_first_parent`, `merge_commit_of_squash_is_none`.
- Wrong case: make `Off` also drop `--full-index`; `off_differs_from_on_only_in_the_three_rename_tokens` goes red (AC-14).

**T-11 Consume `canon-2`: refusals and one hostile test per hole** (PR 2; RG-208-29, 37; size M; Full). Replaces the scrub task; amendment A1 is merged, no stop.
- Files: `git_canon.rs` (`preflight(root)`: `git --version` once per process, `info/attributes` of the common git directory, run before every `canon_diff`), `refusal.rs` (reason consts `unsafe_attributes`, `git_unsupported`, `canon_failed`, carried by `precheck_failed` / `patch_unreadable` as in the canon-2 section), tests in `crates/cli`.
- Brief: version below 2.45.0 or unparseable gives `git_unsupported` with the binary path and version; non-empty or unverifiable `info/attributes` gives `unsafe_attributes` (file never edited); a non-zero exit (missing object under `--no-lazy-fetch`, unreadable repo) gives `canon_failed`; none of the three is ever read as "unchanged".
- Red tests, **one per hole, run on `canon_diff`/`carry_anchors` (the base-move diff) and compared byte for byte with a clean repository** (a hostile test must not run on a hollow fixture: 3 inexact renames, a text file for the threshold, a real submodule): `submodule_bump_present_under_ignore_all_config_gitmodules_and_repo_config` (hole 1: `diff.ignoreSubmodules`, `submodule.<n>.ignore`, committed `.gitmodules`), `submodule_log_and_diff_settings_keep_the_section` (2), `big_file_threshold_one_gives_no_binary_section` (3), `worktree_and_index_gitattributes_give_no_binary_section` (4), `attributes_file_config_and_xdg_default_give_no_binary_section` (5, test `HOME`/`XDG_CONFIG_HOME`), `info_attributes_refuses_unsafe_attributes_and_git_still_turns_it_binary` (7, the second half so that a git change shows), `order_file_does_not_reorder_sections` (8), `rename_limit_one_with_three_inexact_renames_keeps_the_renames` (9), `partial_clone_with_local_objects_works_and_missing_object_is_canon_failed_with_no_promisor_request` (10, `file://` clone, `-c protocol.file.allow=always`), `replace_ref_does_not_empty_the_diff` (11), `core_abbrev_gives_40_digit_index_lines` (12), `git_diff_opts_in_the_parent_environment_gives_no_context_lines` (13, set on the child `Command`, never `set_var`), `git_below_floor_is_git_unsupported_with_binary_and_version` (stub binary), `git_2_45_is_accepted`, `canon_diff_in_a_subdirectory_is_identical`. Hole 6 (system attributes): by hand, stated in the PR body.
- Git binary: these tests need git >= 2.45.0, see open decision 9.
- Wrong case: drop `--no-replace-objects` from a local copy of the list; the replace-ref test goes red. This proves the tests see the list in force, not a copy.

**T-12 `change.rs::normalise` and patch identity** (PR 2; RG-208-30, 32, 33, 12; size M; Full).
- Files: `crates/agents/src/change.rs` NEW (`AnchorRec`, `Change`, `Normalised`, `normalise`), `lib.rs`; `wiring/agents_change.rs` NEW (`patch_id`: `session::hex(&Sha256::digest(bytes))`, the existing helper at `agents_session.rs:469`, no third hash helper; `empty` for no bytes; hashed in the wiring: `anvil-agents` takes no dependency, O-21).
- Reuse: `anvil_core::line_map::Anchor`; `sha2` already in `anvil-cli`.
- Brief: **bytes, not text (DA O-3)**: `normalise` takes `&[u8]` and splits on `b'\n'` only; no `from_utf8_lossy`, no `str::lines()` (it strips `\r`); mode lines, `new file mode`, `deleted file mode` and `\ No newline at end of file` are kept (RG-208-30). Hunk headers reduced to `@@`, `index` lines removed, `similarity index` dropped, `rename from/to` kept, every added/removed line byte for byte (whitespace included); anchors read from the same diff: `{path, range}` or `{path, after}` on the base side.
- Consumes F-ATLAS: `pr33_one.heads[0]` (`h1`) literal normalised text and anchors (lines 42-43, one hunk); `pr33_two.heads[0]` (two anchors 42 and 51); `s1.h1` to `s1.h2` patch unchanged (main merged, S1-V8).
- Red tests: `index_and_hunk_numbers_do_not_change_the_text`, `one_byte_change_changes_the_text`, `whitespace_only_change_inside_a_pr_line_changes_the_text`, `empty_diff_is_empty`, `rename_keeps_rename_lines_and_drops_similarity`, `anchors_of_one_hunk_and_two_hunks`, `main_merged_without_touching_pr_lines_keeps_the_patch` (`s1.h1`->`s1.h2`), `main_edit_three_lines_away_and_insertion_above_keep_the_patch` (the two main commits are added on top of `b0` in the test), `non_utf8_byte_change_changes_the_patch`, `crlf_to_lf_changes_the_patch`, `mode_change_changes_the_patch`, `empty_file_added_changes_the_patch`, `no_newline_marker_changes_the_patch`.
- Wrong case: leave the `index` line in; the "index lines" test fails.

**T-13 Binary and `-diff` paths (O-8)** (PR 2; RG-208-33, 15 binary part; size S; Full).
- Files: `change.rs` (`blob_line` closure parameter of `normalise`), `git_canon.rs::blob_id` (`rev-parse rev:path`, not a diff), `agents_change.rs`.
- Brief: **a binary change MUST change the patch hash** (pilot, wave 1). `canon-2` has `--full-index` but no `--binary`, so a binary section is `Binary files ... differ` with an `index <40 hex>..<40 hex>` line that carries both full blob ids. Keep the `index` line **of binary sections** in the normalised text (the rule drops it for text sections) and drop the `rev-parse` fallback (`blob_id`, `blob_line`) only if the test below passes on it; a binary or `-diff` file contributes `Unmapped` anchors, never "unchanged". If the `index` line is not enough on some git, keep `blob_id` as planned.
- Red tests: `binary_change_changes_the_patch_via_blob_ids` (the `index` line, or `blob` lines if kept), `binary_path_is_unmapped`, `same_binary_content_keeps_the_patch`, `blob_id_of_missing_path_is_none`.
- Wrong case: skip the `blob` line; changing the binary keeps the patch and the first test fails.

**T-14 `change.rs` gate core: `validated_change`, `patch_differs`, `cycle_gate`, `Rebind`, `end_with`** (PR 2; RG-208-27, 28, 31, 34..36, 40..44; size L; Full).
- Files: `change.rs` (`PrChange`, `validated_change`, `patch_differs`, `cycle_gate(.., checks: &[CheckFact])` with `CheckFact` a minimal placeholder S-A5 extends; no `Check::Failed(&str)`, no named `Checks` fields: speculative, DA O-16), `chantier.rs` (`Entry.{merge_base,patch,anchors}`, `PilotEvent::Rebind`, `end_with(merged, patch_ok)`, `rebound` and `submitted` entries carry the change), `refusal.rs` (`pr_patch_changed`, `patch_unchanged`, `outside_cycle`, `patch_unreadable`).
- Reuse: `Chantier::gate(name)` (called first, RG-208-41), `end_for`.
- Brief: valid only when the patch is the same and every anchor is carried exactly onto the current anchors; `unreadable` or `Err` from `line_map` is `Unmapped`, never "unchanged"; an empty checks slice (`NOT_REQUIRED_YET`) at call sites with a `ponytail:` comment naming S-A5 PR 2; `cycle_gate` returns all refusals (`phase_not_validated`, `pr_patch_changed`, check facts) **and the head it validated** (DA O-7, used by T-18); `rebind` appends `rebound` and changes no phase, starts no session; `patch_unchanged` when both match; `rev_stale` re-checked.
- Red tests (`crates/agents/tests/change.rs`): `gate_refuses_when_a_phase_is_not_validated`, `gate_refuses_changed_patch`, `gate_refuses_when_one_anchor_is_unmapped`, `line_shift_from_main_keeps_validation`, `unreadable_is_never_unchanged`, `rebind_changes_no_phase_and_starts_nothing`, `rebind_with_same_patch_is_patch_unchanged`, `rebind_stale_rev`, `end_at_validated_patch_is_ended`, `end_at_other_patch_is_outside_cycle_with_cycle_bypassed`, `end_with_unreadable_patch_is_outside_cycle`, `empty_checks_do_not_refuse`.
- Wrong case: treat `unreadable` as unchanged; `unreadable_is_never_unchanged` fails.

**T-15 Anchors, carry, rename and copy** (PR 2; RG-208-31, 34, 35, 15; size M; Full).
- Files: `agents_change.rs` (`read_change`, `carry_anchors(root, m0, m1, anchors)` with `LineMap` on the CANON diff `M0..M1`, `pr_change`), `change.rs` (copy handling of a hand-written section).
- Reuse: `anvil_core::line_map::{LineMap, Carried}` as is (ST-199); `git_canon::{canon_diff, merge_base}`.
- Brief: carry only when `M0 != M1`; any `Err` gives `Unmapped` for all; rename: old-path anchors are `Unmapped`, new path carries nothing (a pure 100% rename with no hunk also invalidates); copy: anchors of the unchanged source kept, nothing carried to the destination (unit test on a hand-written copy section, CANON cannot produce one); criss-cross merge-base ceiling in a `ponytail:` comment.
- Consumes F-ATLAS: `pr33_one` `h1` and `h2_moved` (same edit on line 46 instead of 42, same base: AB-04 gives `pr_patch_changed`); main inserting lines above the change then merged (anchors kept); `pr33_one` and `pr33_two` shapes.
- Red tests: `ab04_h2_moved_is_pr_patch_changed`, `main_inserts_above_then_merged_keeps_anchors`, `rename_in_main_of_a_changed_file_is_refused`, `pure_rename_in_main_with_no_hunk_invalidates`, `copy_in_main_of_a_changed_file_keeps_the_validation`, `copy_section_carries_nothing_to_the_destination` (hand-written), `line_map_err_is_unmapped`, `carry_is_skipped_when_merge_base_is_unchanged`.
- Wrong case: carry anchors through a rename; the rename test fails.

**T-16 Pure rename Gen to Full, `added_lines` decision (PD-3, PD-4)** (PR 2; RG-208-38, 39; size M; Full: `agents_chantier.rs`).
- Files: `agents_chantier.rs` (DA O-1: the **file list** for the zone checks comes from the existing `anvil_diff::repo::changed_between` (`--name-only --no-renames -z`, already used at `:1113`); `added_lines` keeps the `+++ b/` hunk parser **for added lines only** and calls `canon_diff(.., Renames::Off)`; a path with no `+++` line (empty, binary, mode-only, pure rename) gets a `Changed` entry from the path list with no lines), `agents_chantier_tests.rs` (existing test `the_diff_reader_skips_a_deleted_file_and_keeps_a_plus_plus_line_as_content` unchanged unless the builder needs a fixture tweak; then rewritten with the reason in the PR body), `docs` none.
- Decision per call site: see the grep table (keep rename detection off, through the builder). Do not replace the command mechanically.
- Brief: measured by the DA with `--no-renames -U0`: a mode-only change, a binary change and the creation or rename of an **empty** file emit no `+++` line, so a `+++`-only reader loses an empty or binary Gen file renamed to Full even on the `Renames::Off` path; the path list closes that. On a scratch repository `git mv` a Gen file to a Full path (similarity 100%, no hunk): the zone check of the code submit gives its Full-zone finding exactly as before this story. Run **both git modes**: `Renames::Off` (production path, finding present, new path with all its lines) and `Renames::On` (CANON, shows the hazard: no `+++` line, file absent), so the test proves why the production path stays `Off` and fails against a plain swap.
- Red tests: `pure_rename_gen_to_full_no_hunk_gives_the_full_zone_finding` (Off), `pure_rename_gen_to_full_is_invisible_in_canon_text` (On, pins the hazard), `rename_with_edits_is_seen`, `pure_rename_of_an_empty_gen_file_to_full_is_seen`, `pure_rename_of_a_binary_gen_file_to_full_is_seen`, `mode_only_gen_to_full_change_is_seen`, `submodule_bump_to_a_full_path_is_seen_under_ignore_all_config` (a Gen gitlink moved or bumped to a Full path, with `diff.ignoreSubmodules=all`, `submodule.<n>.ignore=all` and a committed `.gitmodules` `ignore = all`: the path is in the list and the zone finding appears), `zone_file_list_is_stable_under_hostile_config` (attributes making files `-diff`/binary, `core.bigFileThreshold=1`, `diff.orderFile`, `diff.renameLimit=1` with inexact renames, a replace ref, `GIT_DIFF_OPTS`: same path set as a clean repository), `added_lines_is_stable_under_hostile_config_and_git_diff_opts`. **Behaviour change recorded:** mode-only and binary files, absent from `changed` today, become visible and can raise new `file_not_planned` findings; RG-208-39 is corrected (the "stays absent" clause is removed). The pilot confirms (decision 5, with PD-4's per-site decision).
- Wrong case: switch `added_lines` to `Renames::On`; the first test goes red.
- **File-list decision kept from the DA fold (O-1):** the path set for the zone checks is `anvil_diff::repo::changed_between`; `added_lines` stays analysed per call site, **not** replaced mechanically by `CANON` (PD-4, unchanged). `changed_between` is B's helper and not part of `CANON_ARGS`: the two hostile tests above decide whether it holds under canon-2's holes (submodule `ignore`, attributes, threshold). If one is red, the path set is read from the `diff --git` headers of the already pinned `Renames::Off` output (no second command, same PD-3 intent) and the PR body says so; no new stop.
- **[STOP]** the per-call-site decision and the visibility change are confirmed by the pilot at plan validation (PD-4); the PR body repeats the grep.

**T-17a Submit records the change** (PR 2; RG-208-21 rest, 30, 48 lazy patch; size L; Full).
- Files: `agents_chantier.rs` (`submit_by` calls `read_change(copy, head)` into `Submission.change`), `agents_change.rs`.
- Reuse: `session_fence`, `lock`, `pr_change`.
- Brief: git and forge reads outside the lock bound to `rev0`; unreadable at submit is `precheck_failed` (fail closed, O-13), warning `target_not_refreshed` on a stale target ref; an old submission with no `patch` is computed from its `head` on first need (lazy).
- Consumes F-ATLAS: `pr33_one` `h1` -> `h2`, `pr33_two.heads`; F-STORE `s2` old submission without `patch`.
- Red tests: `submit_records_head_patch_anchors_merge_base`, `unreadable_change_at_submit_is_precheck_failed`, `old_submission_patch_computed_lazily`.
- Wrong case: read the head twice (once after the prechecks). Deterministic test (DA O-10): a seam closure between the two reads pushes a commit; the test asserts the recorded head is the one the prechecks saw.

**T-17b `rebind` action and the diff/commits view** (PR 2; RG-208-41..43; size M; Full).
- Files: `agents_chantier.rs` (`rebind` action with `apply(Rebind)` re-checking `rev`; `show` `diff`/`commits` via `git log --format=%H %P`, merge commits marked, author session, fenced-session commit flagged), `agents_change.rs`.
- Reuse: `session_fence`, `lock`, `Ask.rev`, `pr_change`.
- Consumes F-ATLAS: `pr33_one` `h3` (no change left in `src/share.rs`, S4-V1).
- Red tests: `conflict_resolved_in_code_gives_pr_patch_changed_then_rebind_accepts`, `rebind_shows_added_removed_lines_and_commits`, `commit_from_a_fenced_session_is_flagged`, `reopen_code_with_citation_gives_pr_patch_changed_against_h1` (S2-V13, Git half).
- Wrong case: `rebind` skips the `rev` re-check; the seam test for a stale `rev` fails.

**T-18 Merge-gate wiring and `end_run`** (PR 2; RG-208-27, 28, 40, 44, 20; size L; Full). **[STOP]** (merge gate)
- Files: `agents_chantier.rs` (`merge_gate_in`, signature unchanged so `agents_pilot.rs` and `agents_exec.rs` stay untouched), `agents_end.rs` (`close_merged` runs `cycle_gate`; **Git and forge reads happen before `lock(data)` and `rev0` is re-checked under it, as `end_run` does** (DA O-6; today `close_merged` takes the lock at `agents_end.rs:791` before `rec.gate`, against archi §6 rule 1); a gate failure after a real merge: open arbitration 1; `end_run` reads the merged patch via `merge_commit_of` then base `P`; fail closed `patch_unreadable`), `agents_change.rs::pr_change`.
- Reuse: `ForgeObject.head`, `checkout::has_commit`, `fetch_pull`, `fetch_target`, the `last_submitter() == rec.id` branch-owner rule (kept).
- Brief: `merge_gate_in` per tied item: `pr_change`, `cycle_gate(.., NOT_REQUIRED_YET)`, first refusal to `to_error`; `prs.merge` and `serve/gate.rs` untouched (Q-B1 with B.3). **Corrected (DA O-7):** Q-B1 does not cover gesture merges (`agents_exec.rs:228`, `agents_pilot.rs:320` never pass B's gate; B.3 wires `prs.rs` and `serve/gate.rs`), and `prs.merge` (Review screen, `Review.tsx:174`) is gated only by `rec.gate` until B.3, although `execution.md`'s S-A1 stop names "merge gate (gesture merges, `prs.merge`)". `cycle_gate` returns the validated head and the gesture-merge command is **pinned to it** (`gh pr merge --match-head-commit <sha>`, or an executor forge merge carrying the head) if the pilot accepts it; otherwise the open window and the `prs.merge` gap until B.3 are stated at PR 2's stop (open arbitration 2). Squash or rebase merge gives `outside_cycle`.
- Consumes F-ATLAS: `pr33_one` heads and `main_head` merges; F-STORE `s2` (#33 at `H1`, `s-7`) for a tied item.
- Red tests: `commit_pushed_after_handover_cannot_merge`, `main_edit_three_lines_away_merged_is_accepted`, `next_copy_starts_at_the_stored_submission_head`, `close_merged_failing_the_gate_follows_arbitration_1` (`close_not_ready` warn or AC-20 path), `close_merged_reads_git_outside_the_lock` (seam: the lock is not held during the read), `gesture_merge_is_pinned_to_the_validated_head` (if arbitration 2 pins), `pr_merged_on_forge_at_other_patch_is_outside_cycle_cycle_bypassed` (sim PR snapshot), `merged_at_validated_patch_is_ended`, `squash_merge_is_outside_cycle`, `end_run_rev_changed_after_patch_read_is_phase_changed`.
- Wrong case: have `close_merged` keep calling `rec.gate(name)` only; the patch-change test fails.
- Stop: merge gate and Full zones; pilot reviews the empty-checks call (`NOT_REQUIRED_YET`, O-4: S-A5 PR 2 owns the checks, rigour not lowered, only not yet wired).

**T-19 Citations, Git half** (PR 2; RG-208-45 rest, 46, 47; size M; Full).
- Files: `agents_chantier.rs` (`cite_stale` against the forge head, `{head, review_revision}` current values), `machine.rs` (message block listing each citation after the note, with the cited lines as they read at the head the session starts on, from data), `agents_change.rs`/`wiring` (`checkout::blob_at` for line text).
- Reuse: `cite_invalid` shape (T-3), `checkout::blob_at`.
- Red tests: `line_citation_at_an_old_head_is_cite_stale`, `resume_citing_lines_40_44_lists_their_text`, `back_code_citing_another_pr_is_cite_invalid`, `citation_block_is_listed_after_the_note`.
- Wrong case: read the lines at the wrong head; the "lists their text" test fails.

**T-20 PR 2 contract, glossary, close** (PR 2; RG-208-52; size S; Gen). **[STOP]**
- Files: `docs/contract/ST-208.md` (extended, add-only: `pr_patch_changed`, `patch_unchanged`, `cite_stale`, `outside_cycle`, `patch_unreadable`, `precheck_failed` detail, event `rebind`, kind `rebound`, `patch`/`anchors`/`merge_base` fields, input `cites` of the line form, a pointer to the stop-1 amendment in ST-199's contract; the `review` rev/entry rule if decision 7 is accepted), `docs/glossary.md` (validated change, anchor, `rebind`).
- Stop: pilot signs the PR 2 rows; Opus review pass; merge gate; local checks and `make graph` statement in the body; `scripts/ci.sh` only for what GitHub cannot do.

**T-21 Follow-up requests to other owners** (S; Gen; no code here; filed at plan validation, tracked in `state.json`).
- ST-202 (owner of F-STORE): the `s4` snapshot gains the history entry that starts attempt 2 (`s-7` stays active on `a2`), the loader maps `attempt` labels to positions (dependency table; DA O-8), and a separate no-session variant of `s4` is built for the "no record holds the attempt" test.
- ST-201 (owner of F-ATLAS): a head where main inserts lines above line 42 of `share.rs`, and one that edits three lines away (DA O-12). Until then T-12 and T-15 add the commits on top of `b0`.

## Order and dependencies

PR 1: T-1 -> T-2 -> T-3 -> T-4 (pure, in this order) -> T-5, T-6 (wiring, T-5 first: shares `agents_chantier.rs`) -> T-7 (needs the tests of T-1..T-4 to tag) -> T-8 (needs T-5 wire shape) -> T-9 [STOP]. T-21 is filed first; PR 1 starts after K0.1 and K0.3 merge (execution.md). F-STORE gate: T-2 test of old shape can start on a literal; T-5/T-6 need ST-202.
PR 2 (starts only after PR 1 merges and ST-199 with amendment A1 (merged), ST-206 B.1 (`CANON_ARGS`) and ST-201 are on `main`): T-10 -> T-11 -> T-12 -> T-13 -> T-14 -> T-15 -> T-16 (needs `canon_diff`, T-10/T-11) -> T-17a -> T-17b -> T-18 -> T-19 -> T-20 [STOP]. 22 tasks in all (PR 1: T-1..T-9 and T-21; PR 2: T-10..T-20, T-17 split a/b), same count as before: T-11 changes content, it is not removed. No task is above L (L: T-3, T-5, T-6, T-14, T-17a, T-18).

## Pilot decisions and stops at plan validation

**Former mandatory stop 1 (CANON amendment): lifted.** Amendment A1 is signed and merged (see the section above); S-A1 only consumes it. Remaining mandatory stop: 2 below. The A x B amendment stop of the last report is removed.

**Mandatory stop 2.** RG-208-4/9 contract amendment: the event key carries a payload digest (DA O-4). Signed with PR 1's rows (T-9).

**Wave 1 validation (pilot, 2026-12-20): accepted, delegation granted for both PRs.** Recorded decisions:
- Decision 9 accepted: `floor_git()` resolves the binary (env `ANVIL_TEST_GIT`, else `git` on `PATH`) and **fails the test with a diagnostic** (binary path, version found, the 2.45.0 floor, how to point `ANVIL_TEST_GIT`) when it is under 2.45.0 or unparseable; never a silent skip. The stub-binary `git_unsupported` test needs no real git and always runs.
- Arbitration 1 accepted: a merge that fails the gate after `prs.merge` succeeded ends the item as `outside_cycle` (system `end`, `cycle_bypassed` entry); changes AC-19.
- Arbitration 2 accepted: gesture merges are pinned to the validated head (T-18); the `prs.merge` gap stays open until B.3 and is stated in PR 2's body.
- Arbitration 3 accepted: `added_lines` keeps renames off through the builder. Arbitration 4 accepted as the architecture's section 10.
- Arbitration 5 accepted: the visibility change of T-16 (mode-only, binary and empty files enter the zone checks, using the `changed_between` file list) stays a stop (zone-check list change).
- Arbitration 6: PR 1 starts after K0.1 and K0.3 (both merged). Arbitration 7 accepted: the PR locator (`review`) is bound to `rev` and a history entry (pilot change takes `rev` and appends an entry; a session's first `review` goes through `session_fence`).
- Arbitration 8: zone note unchanged (`refusal.rs` Std, no lowering).
- **PR 2 starts after ST-206 B.1 merges.** `CANON_ARGS` availability will be announced by the orchestrator; PR 2 does not start before.
- Fixtures are merged: `crates/agents/tests/common/atlas.rs`, `crates/agents/tests/common/mvp_fault_launcher.rs`, `crates/cli/tests/support/mvp_store_snapshot.rs`, data in `fixtures/mvp/{atlas,store}`.
- **Stops that remain:** contract signatures at T-9 (PR 1, including mandatory stop 2: full payload hash in the event key) and T-20 (PR 2); the merge gate at T-18; the zone-check list change at T-16; the usual mandatory stops (merge by the pilot, `ci-change` label, any paid or system action).

## Devil's advocate: accepted / rejected

All 16 accepted; each factual point was checked against the repo at the worktree base before editing (the ST-199 contract lines, `changed_between` at `agents_chantier.rs:1113`, `from_utf8_lossy` at `:1203` and `:1257`, `session::hex` at `agents_session.rs:469`, `close_merged` taking the lock before `rec.gate` at `agents_end.rs:791`, `review()` writing with no entry at `agents_chantier.rs:1883`). None rejected: none was wrong. The `+++` and `-O` measurements are the DA's, run on a scratch repository; the skeleton session reruns them as tests.

| Obj | Where folded |
|---|---|
| O-1 | T-16 (path list from `changed_between`, parser for added lines only, empty/binary/mode-only tests, RG-208-39 corrected), decision 5 |
| O-2 | Superseded by amendment A1 (signed, merged): Dependencies, the canon-2 section; T-10, T-11 (shared `CANON_ARGS`, refusals, one hostile test per hole) |
| O-3 | T-12 (bytes, `\n` split, five tests), T-10 (`canon_diff` returns bytes) |
| O-4 | T-3 (key with payload digest), T-9, stop 2 |
| O-5 | T-3, T-5 (lazy digest, `s1` test), RG-208-8/48 |
| O-6 | T-18 (reads outside the lock), arbitration 1 |
| O-7 | T-14 (returns the head), T-18 (pin), arbitration 2 |
| O-8 | dependency table, T-6, T-21 |
| O-9 | T-5, decision 7 |
| O-10 | T-5, T-17a, T-17b, T-18 (seams, no threads) |
| O-11 | T-5 (S4-V12, scenario 17, S1-V14), T-5 and T-17b (S2-V13) |
| O-12 | dependency table (cross-crate path, missing heads), T-21 |
| O-13 | dependency table (start rule, "S-A1 merged" = PR 2), T-17 split, Order |
| O-14 | T-1, T-10 (contract read at test time) |
| O-15 | T-6 deployment step |
| O-16 | T-14 (no `Check`/`Checks`), T-12 (`session::hex`) |
