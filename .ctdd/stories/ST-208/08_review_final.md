# ST-208 final review, PR 1 (S-A1 bound transitions), head ef55ec15

Phase 8, second independent pass, adversarial, read-only. Scope: `git diff origin/main...HEAD` on `story/st-208-bound-transitions` (PR #505). Read: `AGENTS.md`, `CONTRIBUTING.md`, `02_specs.md`, `04_plan.md` (PR 1, pilot decisions), `06_skeleton.md`, `07_review.md`, `docs/contract/ST-208.md`. Quiet window: no build, test or clippy was run here; every claim below is from reading the code at ef55ec15 (`git`, `grep`).

## Verdict

**Go with amendments.** The B-1..B-4 fixes hold, and so do M-3, M-4, `rev`, `digest`, `cites` and RG-208-48 at the gate. Nothing found is blocking for the code's safety: no path writes twice, validates without the pilot or lets a fenced session submit. Two major findings must be settled before the pilot signs. The contract over-promises what an `end`/`abandon` replay does (F-1). The RG-208-48 refusal is silently swallowed on the machine's launch path (F-2). The rest is contract wording and small gaps.

## Findings

**F-1 (major) The `end`/`abandon` replay rows promise more than the code does.**
`docs/contract/ST-208.md:69-70` say a second pass "releases and frees nothing and opens no second question". That is false in two cases:
- (a) `record_pass` (`agents_end.rs:647`) opens a new question whenever something is kept and no question is *open*. After the pilot answers the first question, `settle` clears `question` (`agents_end.rs:705`). A later replayed `end` or `abandon` therefore opens `cl-<name>-2` and asks again what the pilot already answered "keep". An abandoned copy is always kept, so a replayed `abandon` after a settled question always re-asks.
- (b) Any replay can release a resource that became returnable since: a session that exited, or a copy now clean. This is not only "the first replay after a refused removal". The test `an_end_replayed_twice_...` (`agents_end_tests.rs:695`) itself shows the first replay freeing a copy.

The pilot asked that no row promise "never a second effect". Fix: reword both rows to "transition idempotent; the cleanup pass is re-run: it may release what became returnable since, adds to `freed` only what it releases, and opens a new end question if the previous one was answered and something is still kept". Alternatively, skip the question when one was already settled. Either way, add the settle-then-replay test.

**F-2 (major) The RG-208-48 refusal is invisible on the machine path.**
`launch_gate` refuses with `launch_exists` and the message "predates the attempt count: end it first" (`agents_chantier.rs:2444`). But `launch_next` swallows every `LAUNCH_EXISTS` as "already launched: nothing to do" (`agents_chantier.rs:1805`). So `validate`, `resume`, `back-<q>`, `reopen` and `amend` with a live old-shape session write the new attempt, start no session and return `launch_refused: ""`. The pilot sees success, and the phase stalls with no message.

`resume` can reach this state: `idle` ignores records with no attempt (`agents_chantier.rs` `mine()`, RG-208-13). The contract row (`:71`, `:113`) implies the message reaches the pilot. Only a hand launch shows it, and the test (`launch_refuses_while_a_live_session_without_attempt_holds_the_item`) calls `launch_gate` directly.

Fix: surface this case in `launch_refused`, either with its own id or by swallowing only the "attempt N already has a session" case. Add a wiring test through `decide`.

**F-3 (minor) `end` check order vs RG-208-6/7, and the contract's M-2 list is incomplete.**
On an unended item, `end_run` reads the forge and answers `chantier_not_ended` (`agents_end.rs:551`) before `rev_stale`, and `rev_zero_is_the_current_rev_only_of_a_rev_zero_item` pins this. RG-208-6 puts `rev_stale` at step 4.

Nothing leaks: the message is the current phase and state, which `show` gives the same pilot, and it is read under the lock. Two side effects remain: a forge read on every stale `end`, and a stale tab told "not ended" instead of "stale".

Other specifics that also answer before `rev_stale` in `decide_write`, and are absent from the contract's list (`ST-208.md:56`):
- the unknown option (`phase_transition_refused`);
- `story_of`, `cycle`, `parse_size` and the sheet view on the sheet;
- `phase_invalid` for `cycle`/`size`/`digest` off `validate`;
- `input_invalid` for `digest` and `cites` (before `rev`, since `Ask` is built in that order).

State them all in the contract, or move the `rev` comparison first.

**F-4 (minor) `abandon` by a session is `pilot_only`, not `not_pilot_action`.**
`ABANDON` is `pilot(..)` (`agents_end.rs:134`), so `check_principal` refuses a session before the handler. Only `END`, a `mutating` action, reaches the `not_pilot_action` check (`agents_end.rs:542`). Contract `:20` ("`end` or `abandon` called by a session") and RG-208-26 are true only through `execute` in tests. Also, `:59` says "`abandon` by the system": no system abandon exists (the only writer is `agents_end.rs:549`, pilot). Reword both.

**F-5 (minor) `extend_cap` is not in the replay key.**
`PilotEvent::Resume` canonical is `note\ncites` (`chantier.rs:911`). A stale tab that sent a plain `resume` at rev N and then clicks "Allow one more round" at the same N gets `already: true`. The cap is not extended, nothing launches, and the UI reports success. This contradicts "`already` is true exactly when the same event was already recorded" (`ST-208.md:37`). Fix: add `extend_cap` to the resume/back payload text.

**F-6 (minor) `rev_stale.state` is rebuilt after the lock.**
`restate` (`agents_chantier.rs:1621`) re-reads the item after the handler returned. Under a concurrent write, `data.rev` (from under the lock) and `data.state.rev` can differ. A store or sheet read error in `restate` also replaces the `rev_stale` refusal (`?`). Both are display-only. Either state it ("the state at answer time") or build it under the lock.

**F-7 (minor) A `review` replay answers the current locator, not the keyed one.**
`agents_chantier.rs:2383` returns `st.rec.review`. Contract `:68` ("the review and `rev` of the keyed entry") holds only while no later `review` moved it. Reword it.

**F-8 (minor, pre-existing, out of PR 1's scope) "Pilot" on `end` and `review` means any non-session principal.**
`LocalCli` and an `Agent` without `ANVIL_SESSION` pass `rev_of` and act as `Actor::Pilot`. `end` is `mutating`, not `pilot_only`, and a `review` with `by == None` is the pilot branch. A session process that drops its token can therefore `end` or move the locator. This was the same on `main` (`settle_end` used `session().unwrap_or("pilot")`). Authorization and presence are untouched. Name it in the PR body as a known gap for the authorization story.

**F-9 (minor) Test gaps.**
- (a) The `s.live()` half of the RG-208-48 guard is untested: a non-released, dead, no-attempt record must not block. Dropping `&& s.live()` survives.
- (b) The `rev == 0` branch of `rev_zero_is_...` asserts only "not `rev_stale`/`input_invalid`" for five writes. The `review` case adds a real effect, so this is acceptable.
- (c) The harness `pilot_rev` (`agents_chantier_tests.rs:181`) fills `digest` from the server's own `digest_of`. Migrated validate tests therefore never exercise the comparison; the dedicated tests (`validate_requires_a_well_formed_digest_rg_208_8`, `validate_with_old_digest_is_gesture_changed`) carry it. Acceptable.

## Item checks (brief)

1. **B-1..B-4 hold.**
   - B-1: the replay lookup comes before the sheet checks, and the key hashes what the pilot sent (`agents_chantier.rs:1842`); test `a_repeated_sheet_validate_is_already_one_entry_one_launch`.
   - B-2: `idle` counts current-attempt records only; test `resume_idle_is_keyed_by_the_current_attempt_rg_208_13` (5 cases).
   - B-3: `cites` is declared as a list of strings and goes through `dispatch::prepare`.
   - B-4: `cycle.law` holds TR-04 only, with a header naming INV-A1/A2/A4/A5 for ST-209.
2. **`rev`.** `rev_of` (`agents_chantier.rs:1107`) refuses absent, negative and non-`Int` values as `input_invalid`, and sessions skip it. Rev 0 is accepted only when `history.len() == 0` (the pure `apply` compares exactly). Tests cover 6 writes × 4 states. The order is F-3.
3. **`digest`.** `digest_in` refuses absent, empty, non-string, 63/65-character and uppercase values as `input_invalid`; a wrong well-formed one is `gesture_changed`. The lazy digest of old entries comes from `digest_of` (`base`). Test at `agents_bound_tests.rs:1044`.
4. **`cites`.** Required list; `cites` / `cites[i]` fields; 21 is `input_invalid`; `cite_invalid` comes after `rev_stale` (it lives in `apply`). The session branches of `digest_in`/`cites_of` are dead (see ponytail).
5. **M-3.** `by` is re-read under the lock, and a vanished record counts as released (`submit_by`). The push sits in the same batch as the entry, so a refusal writes and notifies nothing. Test `release_between_precheck_and_lock_is_refused_without_entry_or_push`; without the fix it would be accepted.
6. **`end` on an ended item.** Only the recorded key's replay or the current `rev` runs; anything else is `rev_stale` or `input_invalid` before any cleanup (`agents_end.rs:552-563`; tests `end_on_an_ended_item_*`). `freed` adds only this pass's releases, so it is not double counted. The harmlessness claim is F-1.
7. **M-4.** `restate` rebuilds `state` with `show_of` and the real sheet view; test `rev_stale_state_is_what_show_gives_for_a_legacy_sheet_submission` compares it to `show` literally. F-6 is a caveat.
8. **RG-208-48.** Gate check at `:2443`; decode `attempt: t("attempt").parse().ok()`. F-2 and F-9a are the gaps.
9. **Event key.** `<rev>:<option>:<64-hex>`, compared with `==` (`event_at`); no 8-character match anywhere (grep). Rows checked against the code:
   - decide/validate, reopen, amend: correct;
   - review: F-7;
   - end, abandon: F-1;
   - launch: F-2.
   No literal "never a second effect" claim, but the end row implies one (F-1).
10. **Fence.** `fenced` gates `submit_as` and a session's `review`. No session action in PR 1 moves tasks: tasks are still read from `state.json`, S-A4. INV-A1/A2/A4/A5 are deferred as stated. No authorization or presence file is in the diff.
11. **Migrated assertions.** Changes found in `git diff` of the test files:
    - `validate_sheet(&[])` becomes `input_invalid` (intended);
    - `"abc"` becomes 64×`a` (still `gesture_changed`);
    - `launch_refused` `launch_exists` becomes `""`, and `ended_by == "s1"` becomes `not_pilot_action`. Both were accepted in `07_review.md` and are stronger or equal.
    No assertion was removed in the other migrated files.
12. **Contract text that is not literally true.**
    - `:20` and `:59` (F-4);
    - `:37` "exactly when" (F-5);
    - `:56` M-2 list (F-3);
    - `:68` (F-7);
    - `:69-70` (F-1);
    - `:71`/`:113` message reaching the pilot (F-2);
    - `:112` "the `show` object" (F-6, under concurrency).

## Verified true

- The key is the full 64-hex payload hash, matched by exact equality. A refused key is re-evaluated. The same `rev` with another payload is `rev_stale`.
- A sheet `validate` replay is `already` with one entry and one launch.
- `rev` is required on every pilot write, in every state. Rev 0 is current only on an empty history.
- `digest` is required, 64 lowercase hex, and a wrong one is `gesture_changed`.
- `cites` is required, as a list of JSON-line strings, and goes through the catalogue check.
- M-3: a release in the precheck gap is fenced, with no entry and no push.
- An ended item takes no cleanup on an absent or stale `rev`.
- `rev_stale.state` equals `show` for a legacy sheet submission.
- `launch_gate` refuses a live, non-released, no-attempt record and lets a released one or one with an attempt through.
- The system `end` carries no `rev` and no key. A session `end` is `not_pilot_action` with no write.
- `next_launch` now launches after a pilot `amended`.

## Ponytail review (what could be deleted)

- `agents_chantier.rs:1913`: delete. `if wanted.is_empty() { wanted = shown }` is unreachable, because a pilot `validate` now always carries a 64-hex digest.
- `agents_chantier.rs:1132`, `:1162`: delete. The `session().is_some()` branches of `digest_in` and `cites_of` are dead, because `decide` and `reopen` are `pilot_only`.
- `chantier.rs` `canonical()` for `Validate`: shrink. It still hashes `confirm`, but production keys a validate on `digest\ncycle\nsize` (`:1842`). That makes two definitions of one key, and the pure one is used only by tests. Make `canonical()` take what was sent and drop `pilot_apply_text`.
- `agents_chantier.rs:2632`: shrink. `stale_error` builds a `state` that `restate` always overwrites; insert only `rev` there.
- Leftovers from `07_review.md`: `Entry.actor`, `moved_out()[0]/[1]`, and the duplicated `rev` property text (`agents_end.rs` `rev_input` versus the four copies in `agents_chantier.rs`).

net: about -30 lines possible.

## Wrong cases for the review fixes (2026-12-21)

Each mutation applied once to production code, the named test seen red, then restored.

| Fix | Mutation | Red test |
|---|---|---|
| F-2 | `launch_exists` swallowed whatever its message | `the_old_shape_refusal_reaches_the_pilot_through_the_machine_launch_rg_208_48` |
| F-5 | `extend_cap` left out of the replay text | `extend_cap_is_part_of_the_replay_key` |
| F-6 | `restate` rebuilds `state` without the `rev` check | `restate_keeps_the_state_read_under_the_lock_unless_the_item_is_still_at_that_rev_f_6` |
| F-7 | review replay answers the current locator | `review_replay_gives_the_keyed_locator_after_a_later_review_moved_it_f_7` |
| F-9 | gate counts a dead record; end question never reopened | `a_dead_unreleased_session_without_attempt_does_not_hold_the_item_rg_208_48`; `a_replayed_end_after_the_pilot_settled_asks_again_what_is_still_kept_f_1` and the abandon twin |
