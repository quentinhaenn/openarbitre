# Devil's advocate review: ST-217 plan v1, wave 2 (S-A3 The blocking view)

Read: `01_story.md`, `02_specs.md` (RG-217-1..34, PD-1..11, CN-1..11), `03_archi.md`, `04_plan.md`, `state.json`, `zones.toml`, the brief. Checked against: S-A1 code in the `st-208` worktree (`chantier.rs`, `transition.rs`, `agents_chantier.rs`, `agents_end.rs`, `agents_session.rs`, `crates/core/src/{catalog,sim_ports}.rs`, `crates/cli/tests/support/mvp_store_snapshot.rs`, `fixtures/mvp/store/snapshot.json`), `03-requirements.md` (RA-W2, RA-W5, RA-C1, RA-C2, INV-A6) and `04-architecture.md` section 6, the ST-216 plan (`st-215-plan` worktree: `02_specs.md`, `03_archi.md`, `04_plan.md`), ST-211 and ST-210 specs (`origin/docs/st-211-plan`, `origin/docs/st-210-plan`), `execution.md` section 2. No command was run that costs money; no code was run (the S-A2 and S-A1 PR 2 code is not merged).

Severity: **blocking** = the plan cannot go to skeleton as written; **major** = a predictable defect, a false claim or an unrealizable test, to fix in specs or plan before the skeleton; **minor** = fix in passing or record.

Totals: 3 blocking (DA-F01..F03), 15 major (DA-F04..F18), 7 minor (DA-F19..F25).

---

## Shapes shared with the other streams

### DA-F01 (blocking): the consumers expect a five-entry `other_actions` on the item view; the plan serves a variable set without `resume`, and nothing settles it
- **Evidence.** ST-211 `02_specs.md` WK-23: "`other_actions` is **always five entries** (`stop`, `declare_lost`, `declare_ended`, `reconcile_now`, `resume`, in that order; F-03): a view with `actions: []` still gives five verbs"; `verbsOf(view)` is `view.actions` then `view.other_actions`; the fixture literal `s4-3` gives `['abandon','stop','declare_lost','declare_ended','reconcile_now','resume']` with `enabled [true,false,false,true,true,false]`. ST-210 N-69: "an ask's `verbs` are the work item's `actions` plus the `other_actions` of the session its condition names". ST-217 `02_specs.md` RG-217-23: `reconcile_now` first, then three entries per `Reserved|Running|Lost` record, **no `resume`** ("not repeated"), `[]` on a final item. CN-5 only reconciles `disabled`/`input` and the working-item verbs; no CN names the five-entry rule, the order, or `resume`.
- **Why it matters.** WK-23 turns a different set or order into "a shape difference reported in the PR (stop 3 in wiring)": ST-211's wiring PR starts red. The ST-216 session row is the one with five entries (RG-216-25), not the item view; ST-211 reads both through one `verbsOf`.
- **Fix.** Add a CN and a pilot decision (PD-12) before T-1: either (a) the item-level `other_actions` is the five-entry set for the **named session** (condition `working`/`session_lost`/`observation_unavailable` names the holder) plus a separate `reconcile_now`, with `resume` mirrored, and ST-211/ST-210 amended on one line each; or (b) keep the plan's closed set and amend ST-211 WK-23/F-03 and ST-210 N-69 in their own plans. Either way, a golden file (`01`, `11`, `13`) must pin the choice and the plan's stop list must name "ST-211 and ST-210 amended before the signature of `docs/contract/ST-217.md`".

### DA-F02 (blocking): the per-record guard that T-5 wraps is not a pure function in S-A2, and S-A3's rule differs from S-A2's
- **Evidence.** `04_plan.md` dependencies table: "the per-(verb, record) guard that gives `enabled` and `reason` for `stop`, `declare_lost`, `declare_ended` (RG-216-25) is the **same function** the session row calls". ST-216 `04_plan.md` T-16 exports only `resume_guard(item, records)` from `reconcile.rs`; the five rows are built in `agents_session.rs` (`session_list`, wiring, `crates/cli`), which `anvil-agents` cannot call. ST-216 `03_archi.md` line 31 mentions "`other_actions()` guard rows" in `reconcile.rs`; T-16 does not deliver it. Rules also differ: ST-216 RG-216-25 `stop` needs "session has a reference" (S-A3's `RecordFact` has no `has_ref`); ST-216 `02_specs.md` line 228 (DA-8) enables `declare_ended` for a `Running` record **with no tool reference** that the list does not show, while RG-217-23 enables it for `Lost` only (`not_lost` otherwise).
- **Why it matters.** T-5 cannot compute `enabled`/`reason` in `view.rs` as specified; a second implementation breaks RG-216-25's "no second copy". Listing `declare_ended` disabled for a ref-less `Running` record tells C the pilot cannot do something S-A2 accepts, and `stop` enabled for a ref-less record offers an action that fails (`stop_failed`/`session_not_live`): RA-C2 violated.
- **Fix.** Decide before T-1: S-A2 (PR 2, T-16) exports a pure `session_verbs(rec_facts, now) -> [(action, enabled, reason)]` in `reconcile.rs` and `RecordFact` gains `has_ref` and `adopted`; RG-217-23's three rules follow the ST-216 table literally (including DA-8). Record it as an amendment of ST-216 (PD-10) with a stop, not a T-1 "check". Add a property in T-6: for generated records, each `other_actions` row equals the row S-A2's `session.list` serves for that record.

### DA-F03 (blocking): the RA-C1/RA-C2 property as written cannot be green for every unlisted candidate
- **Evidence.** `02_specs.md` RG-217-20: "An unlisted candidate, sent through `Chantier::apply` with the generated `rev`, is refused (the refusal id is the cell's, or the guard's)". `04_plan.md` T-6 repeats it. But `Chantier::apply` (`chantier.rs` l.1055-1127) knows only the table cell: `PilotEvent::End {end}` on an all-validated item is **accepted** whatever the PR (the forge check is `ended_state` in `agents_end.rs` l.581, wiring); `validate` with a wrong digest is refused only by `check_digest`, not by "empty digest" or `sheet_ready`; `rebind` has no `patch_changed` check in `apply`; `amend` with an empty list is refused when no phase is validated (see DA-F04).
- **Why it matters.** The red test `listed_equals_accepted_unlisted_equals_refused` (T-6) and the literal row `(AllValidated, Rebind)` "unlisted though the cell is Ok" fail on correct code for `end`, `rebind`, `validate`; the fresh coder cannot edit the test.
- **Fix.** Split the property. Pure side: `listed == (cell == Ok) && guard` (membership only) and "a listed row is accepted by `apply`". Unlisted-because-of-a-guard rows are asserted in the wiring tests (T-8) through the real actions (`agents.chantier.end` with `pr Open` refused `chantier_not_ended`; `decide` validate with an empty digest refused `input_invalid`). State in RG-217-20 which refusal ids come from which layer.

---

## Specs against the code

### DA-F04 (major): `amend` is listed by the cell, but the plan lists every candidate through `apply`, which refuses it on a fresh sheet
- **Evidence.** `chantier.rs` l.695-707: `amend(&[])` returns `invalid` when `kept == 0`. RG-217-19: "A row is listed iff the dry run returns `Ok(Applied::Step(_))`", and the `amend` bullet "listed iff `cell(..,Amend)` is Ok". T-4 brief: "`Chantier::apply` ... on `&rec`, the dry run" for the whole candidate list. Golden `03_waiting_pilot_sheet` and T-4 `at12_sheet_to_validate` list `amend` for `sheet` to_validate (no validated phase).
- **Fix.** Say in RG-217-19 and T-4: `amend` is the one candidate that does not go through `apply` (cell only), or the dry run uses a representative non-empty list; pick one and test both `at-12` (kept 0) and `at-10 code` (kept 3).

### DA-F05 (major): `Chantier::decision()` is private; the plan treats widening it as conditional and not as a Full-zone stop
- **Evidence.** `chantier.rs` l.542 `fn decision(&self, i: usize) -> Decision` has no `pub`; its options only exist for `validate`, `resume`, `back-<q>` of a phase index. Plan dependencies: "If a label builder is private, widen it in this PR (one-word visibility edit in a Full file: listed in `zones.toml`)". `zones.toml` comment: "Untouched: chantier.rs"; `chantier.rs` is in `scripts/full-paths.toml` and is not in the file list.
- **Why it matters.** The edit is certain, not conditional; it is a change to a Full zone (stop 1 of `execution.md`) in an S-A1 file that S-A1 PR 2 and S-A5 also edit (merge conflicts). It is also not enough: `decision(i)` builds labels for a phase index, and `Resume`/`Validate` labels are wanted on in-progress items.
- **Fix.** Replace by one `pub fn option_label(&str) -> Option<String>` next to `decision()` (S-A1 file, listed in `zones.toml`, a named stop, a note to the S-A1 author), or move the three labels to constants used by both `decision()` and `view.rs` in `refusal.rs`-style. Update `zones.toml` and the stop list.

### DA-F06 (major): prerequisite conditions come from two different sources in S-A2 and S-A3
- **Evidence.** ST-216 RG-216-22: the first non-`Finished` dependency refuses the launch `story_blocked` with `launch_refused.cause` in `{prerequisite_open, prerequisite_abandoned, prerequisite_not_started}`; "**S-A3 reads `cause` for its three conditions**". ST-217 RG-217-6/16 and T-7 take `prerequisites` from `reconcile::prerequisite(dep)` per dependency (live evaluation), and golden `17a..17c` raise them on a **`Running`** item. The dependencies are the `after` ids of the epic row (RG-216-22): reading them per item in `list` is an epic read per row, not mentioned in T-7.
- **Why it matters.** Under S-A2's model the conditions appear only while a refusal is stored; under S-A3's they appear on running items too, and `owner story <id>` needs the dependency id which `cause` does not carry. RG-217-16 ends "yes if S-A2 exposes the pure check; else injected (the plan states which)": the plan does not state it, and the contract needs a fixed answer.
- **Fix.** Pick one source in RG-217-6 and RA-W4 terms (recommended: `cause` plus the `chantier` field of the refusal, no epic read in `list`; goldens `17a..c` become `launch_refused` plus `prerequisite_*` as in tie (f), not `working`). State which conditions are live in production in the contract table.

### DA-F07 (major): `Released` records are dropped, so the view disagrees with S-A2's `owed` and shows `launch_pending` for an item nothing will launch
- **Evidence.** ST-216 RG-216-3: `owed(c, holders)` takes "the `attempt` of every session record of the work item and project scope, every lifecycle (**released included**)"; `valid_for(current, holders[, any_lost])` too. ST-217 `03_archi.md` section 2: `Life = Reserved | Running | Ended | Lost`, "`Released` records are filtered out by the wiring". A released record whose attempt is current makes `owed` `None` (no launch) while `holder(f)` finds none and RG-217-7 row 9 raises `launch_pending` ("Starting the reviewer").
- **Fix.** Either keep `Released` in `RecordFact` and map "holder is Released" to a documented condition (none, or `no_live_session`), or prove it cannot occur on a live item and say so. Add to T-6 a cross-check: for generated records, `launch_pending or launch_refused` raised iff `reconcile::owed(rec, holders)` is `Some`.

### DA-F08 (major): grouping session records by chantier name merges two projects' items
- **Evidence.** T-7: "one `session` records read grouped by chantier in a `BTreeMap<name, Vec<RecordFact>>`". Items are keyed `key::scoped(project, name)` (`mvp_store_snapshot.rs` `plant`), and `sheet_view` filters `r.chantier == name && scope::is_of(&reg, &r.repo, &st.project)` (`agents_chantier.rs` l.1597-1602). ST-216 RG-216-3 says "of the work item and project scope".
- **Fix.** Group by `(project, name)` with the same `is_of` rule; add a T-8 test with two projects holding `at-10` and a record in one of them (the other must read `launch_pending`).

### DA-F09 (major): `ended_at` has no source, so `no_live_session` can never carry `since` in production and golden `10` is unreachable through the store
- **Evidence.** RG-217-7 row 10: `since` = "`ended_at` of the holder if known". ST-216 `03_archi.md` l.120: `Rec` gains `lost_at`, `started_at`, `lost_why`, `adopted`; no `ended_at`; `Ended` is derived from `state` (`Stopped|NotFound`). Golden `10_no_live_session` pins `since 1768480720000` and "`s-7` `Ended`, `ended_at ...`".
- **Fix.** Decide: `since` absent for `no_live_session` (golden `10` loses the key and RG-217-12 says so), or S-A2 adds an `ended_at` (amendment, stop). Do not leave the golden injecting a fact the wiring cannot supply: the pure and wiring halves of the same sample would differ.

### DA-F10 (major): `settle` is not one verb with `expects {chantier}`
- **Evidence.** `agents_end.rs` l.674-: `settle(name, project, answer)` requires `answer` in `{release, keep}` (the question's two options, l.661-665) and refuses `no end question is open` when the stored `question` item is not `Active`. RG-217-23 / PD-11 serve one `settle` row, `confirm true`, `expects {chantier}`, enabled whenever `question_open` (`!st.question.is_empty()`); the call recipe lists no `answer`.
- **Why it matters.** The pilot's choice (release the resources or keep them) is hidden behind one button with a `confirm`; a stale `question` id gives listed-but-refused.
- **Fix.** Two rows `settle_release`, `settle_keep` (`option`-style, `expects` carrying `answer`), or add `answer` to the closed `expects` members; `question_open` must be "question item is active", read as `settle` reads it. Add the row to the call-recipe property.

### DA-F11 (major): other callers of `show_of` are not covered, so `show` and the `rev_stale` `state` diverge
- **Evidence.** `show_of` is called from `chantier_action SHOW` (l.1650), `restate` (l.1634, the `rev_stale` refusal carries "the same `state` as `show`, RG-208-7") and l.2632 (`state` of another error, `SheetView::default()`). T-7 edits "`show_of`" and "`show`: one forge read" but does not say where the view fields are added or what `restate` does.
- **Fix.** State that the view fields are added outside `show_of` (in the SHOW arm and in `list`), and decide `restate`: either it carries the same fields (one extra forge read on a refusal path; RG-208-7 holds) or RG-208-7's wording is amended in the contract. Add a T-8 test on a `rev_stale` refusal whose `state` equals `show`.

### DA-F12 (major): `list` costs N sequential forge reads per call, with no deadline, and goes beyond S-A2's forge rule
- **Evidence.** AD-7/O-1: sequential reads, "no cache, no thread". `Forge::read` is a `LocalBoxFuture` (`sim_ports.rs`), so sequential is forced, but nothing bounds a slow or hung forge: N items x the adapter timeout per `list`. ST-216 T-17 D-3: forge reads only "for a pilot caller and the start run", "a system tick does not read the forge". `list` and `show` today never touch the forge; they are also called by session principals and by C on a poll.
- **Fix.** Add to RG-217-29: a per-read deadline and a per-`list` budget after which remaining rows read `Unreadable`, forge reads only for a pilot principal (a session caller gets `PrState::Unreadable`-like "not read": no `merged_outside`, no `end`), and a test with a sim forge that blocks. Put the trade-off in PD-8 with the numbers.

### DA-F13 (major): the digest fix in `list` needs more than "one local blob read"
- **Evidence.** RG-217-24/T-7: "one local blob read for an old `sheet` entry". `show` builds `SheetView` through `Agents::sheet_view` (l.1584-1618): a full `recs()` read, `self.repo.head(&r.copy).await` (a git call), a matching session record (`r.id == submitter`, `scope::is_of`), `blob_at`, and `propose(...)`; `docs_of` then needs `sheet.commit == e.base`. `list_chantiers` is a free function with no `self.repo`. The F-STORE loader plants the `submitted` entry by `"s"` and no copy path, so `submitter("sheet")` never matches a record there.
- **Why it matters.** `old_sheet_entry_validate_digest_equal_in_list_and_show` needs a real git copy and a record that matches; neither is in the plan's fixtures, and the signature of `list_chantiers` changes.
- **Fix.** State the fixture (a temp git repo with `.ctdd/stories/<story>/01_story.md`, a session record with `copy` and `id` equal to the submitter) and the new signature; or lower the claim: `list` and `show` agree for entries that store a digest, and `validate` is not listed from `list` for an old entry (`expects.digest` absent, row not offered, contract says so).

### DA-F14 (major): the INV-A6 property generator can generate states the view is not required to handle
- **Evidence.** RG-217-17 / T-6: generate "records (0 or 1 holder in each of the four lifecycles ...) and a refusal or none", then "the conditions of the other cases are not raised". RG-217-7 row 8: `launch_refused` when `refusal` is `Some` and `cur` in progress, with no condition on holders; RG-217-6: the refusal is "already valid" (S-A2 `valid_for` returns `None` when a record holds the attempt).
- **Why it matters.** A generated `(holder Running, refusal Some)` raises `launch_refused` and `working`: "exactly one" is red on correct code.
- **Fix.** Say in RG-217-17 that the generator only draws a refusal when no record holds the current attempt (and, for the stored `session_lost` refusal, when a `Lost` record exists), or add the guard to row 8. State the generator in the plan, not in the coder's head.

---

## Plan, sizes, zones, stops

### DA-F15 (major): one PR of 700-1 000 lines is not credible; T-7 is an XL task in disguise
- **Evidence.** `04_plan.md`: "700-1 000 changed lines". The PR holds `view.rs` (19 arms, the action table, the other-actions table, about 600 lines), a 2 735-line Full file edited in six places, three pure test files, a wiring test file, a sample builder, 36 golden files (two halves each, one line of 1-4 kB) and the contract. T-7 is "green" only when T-8 (about 12 wiring tests, counting sims that do not exist: `SimForge` has no read counter and `fail_next` fails only the next read, `sim_ports.rs` l.230-262) and T-9 (36 goldens) are green; T-8 and T-9 have no code of their own. Stop 5 fires at 2 000.
- **Fix.** Split now (AGENTS.md "a PR too complex to review is split"): PR A = T-1..T-6 (pure view, properties, no wiring); PR B = T-7..T-11 (wiring, goldens, contract). Re-estimate (3 000+ lines with tests and goldens). Split T-7 in T-7a (facts collection, `view_fields`, schema) and T-7b (bounded `list`, digest). Give the counting sims their own task with a named wrapper (`Forge` and `Store` wrappers around `SimForge`/`SimStore`).

### DA-F16 (major): 36 hand-written canonical golden files, written before any code exists
- **Evidence.** T-9/AD-10: the story session writes every golden (sorted keys, no whitespace, `actions` of 6-11 rows each, sha256 digests, `{"list","show"}` halves) before the coder, "no BLESS, no regenerate switch"; the story session has only `todo!()` bodies.
- **Why it matters.** One typo is a red test that the coder may not fix and that waits for a "test is wrong" round trip; the digest literals (sha256 of `"\n"` for F-STORE `submitted` entries without a digest) are not computed anywhere in the plan.
- **Fix.** Allow one reviewed generation by a throwaway script after T-2..T-6 are green (the generator is not committed, the diff is reviewed line by line, AD-10's rule against a switch in the repo stays); or write the goldens from the spec table for the **list of conditions and actions** and compute the digest once. State which, and who owns a golden found wrong.

### DA-F17 (major): the signature of the new fields comes after the code, and ST-211's time unit is still in conflict
- **Evidence.** Stop 3 is T-10, after T-9. ST-211 F-04 and the amendment "I-18": times are epoch seconds only, "`1.7e12` (milliseconds) is unparseable, `since unknown`"; ST-210 uses `sinceMs`. PD-2 recommends ms and CN-3 says "ST-211 and ST-210 amend their parsers"; no stop makes that happen before ST-217's signature. ST-211 F-01 names (`observation_unavailable_since`, `end_reason`, `last_sign_secs`) are also left to CN-3.
- **Fix.** Move the wire-shape signature (PD-1, PD-2, PD-5, PD-6, PD-9 and the DA-F01 decision) to a stop **before T-1** so goldens and types are built on a signed shape; T-10 keeps only the code-conformance check. Add "ST-211 and ST-210 amended (time unit, F-01 names, `other_actions`)" to the stop list as a precondition of the signature.

### DA-F18 (major): the claimed S-A2 surface does not match S-A2's own plan in two places
- **Evidence.** (a) Dependencies table: `StoredRefusal::valid_for(current, holders)`; ST-216 RG-216-6 (amended DA-1) is `valid_for(current, holders, any_lost)`. (b) `pr` is "`null` when absent" in ST-216 RG-216-26 and T-17 (`pr_rows`: `""` gives null), while golden `24b_pr_absent` requires no `pr` key and `Value` has no null. (c) ST-216 `show.merged_outside` is a `bool` from "one forge read" (T-17); the view needs `PrState` with `Unreadable`, so S-A2's reader must change; the plan only says "wrap or widen".
- **Fix.** Fold these three into the T-1 delta as named checks with an owner (S-A2 PR 2 author) and a decision recorded now: `pr` absent key (S-A2 amendment), `PrState` returned by the one reader (S-A2 amendment), three-argument `valid_for`.

### DA-F19 (minor): `sheet_ready` has no producer
- **Evidence.** `Facts.sheet_ready` defaults to `true` (`later_absent`); T-7's `collect` never sets it; if it were set from `SheetView` (empty when no matching record), golden `03` (loader submitter `"s"`, record `s-9`) would lose `validate`.
- **Fix.** Delete the field and the guard, or define it as "the sheet digest of the sheet entry is 64 hex" and test it in the wiring.

### DA-F20 (minor): claims in the files that are not true in the code
- "records and session reads happen under the one existing lock as today" (`03_archi.md` section 3, T-7): `list_chantiers` and `show` take no lock; only `sessions.lock` in `agents_session.rs` l.611 and `agents_end`'s `lock(&data)`.
- "Existing helpers: `Chantier` constructors of the S-A1 tests (`chantier_of`)" (T-1): `chantier_of` is a private function of `crates/cli/tests/support/mvp_store_snapshot.rs`, unreachable from `crates/agents/tests/view_common`; the pure builders must go through `Chantier::create`, `submit`, `decide`.
- "`list` ... `ponytail:` N items x about 20 record clones": also N full `Chantier::decode`; fine, but the comment should say so.
- "`sessions.lock`": no such lock around `list` or `show`; reword.
- **Fix.** Correct the four sentences; no design change.

### DA-F21 (minor): `zones.toml` and file list gaps
- `docs/glossary.md` is edited (T-10) and not listed: Full by omission. Add as Gen now (the plan defers it to "the dispatcher").
- `crates/agents/src/chantier.rs` is edited (DA-F05) and is declared untouched.
- New test modules need a declaration in an existing file: `crates/cli/tests/chantier_view.rs` includes `support/view_samples.rs` and the F-STORE helper by `#[path]` (as `mvp_store_snapshot.rs` l.15 does); say so, or `support/mod.rs` (existing, uncovered, Full) is edited.
- `.ctdd/stories/ST-217/**` is claimed Gen in `03_archi.md` section 1 and is absent from `zones.toml`.
- `view.rs` named Full explicitly is right; `lib.rs` Full is right; nothing lowers a default.

### DA-F22 (minor): a test that cannot fail, and one that fails only by chance
- `later_facts_are_absent_in_production_wiring` (T-8): plants a rejection in the sim "that is not read"; no code in this PR can read one, so any wiring passes. Replace with a unit test on `collect`: `Facts` equals `Facts::later_absent(..)` on the five later fields.
- RG-217-5 wrong case "build `actions` from a `HashSet`": two calls in one process can produce the same order. Use a literal-order assertion (already in T-4) and drop the byte-identity claim as the detector.
- T-6 `listed_replay_never_occurs`: asserts a non-64-hex payload never matches; it holds by construction. Keep as one line in `view.rs`, not a property.

### DA-F23 (minor): fixture assumptions
- Goldens pin `rev 7`, `attempt 7` for F-STORE `s4` at-10 while the loader comment says "ST-202 T-21 adds the history entry that makes `s4` read `a2`": a later F-STORE change shifts every `s4` golden. Build the golden items with the public transitions in `view_samples.rs` (as the loader does) and pin them there, or record the dependency.
- `with_times` must read the planted record back from the store, rewrite `Entry.at`, and write it again (the loader's `chantier_of` is private and sets `at = 1`); say so in T-8/T-9.
- `golden/20_merged_outside` takes `review acme/app#33` from `with_review`; the loader writes no `review` (`pr` is `unmapped`), same helper.

### DA-F24 (minor): stops that are missing
- A stop for the `chantier.rs` edit (DA-F05) and for the amendments to ST-216 (DA-F02, DA-F09, DA-F18) and to ST-211/ST-210 (DA-F01, DA-F17).
- A stop if S-A4 (merge after S-A3, starts after S-A1) already edits `show_of` or `Stored`: name the rebase rule for S-A4 as for S-A2.
- T-1 is "S" but it writes `view.rs` skeleton (types of section 2, 19-id constant, 10 function stubs) and the shared builders: M.

### DA-F25 (minor): the gaps found in the rules that the red tests would not catch
- RG-217-21 row "presence": the plan reads the refusal id "from `crates/core/src/module.rs` at skeleton time". Name it in the spec now, or the red test is written against a guess.
- RG-217-3 call recipe lists what only C holds (`project`, note, `cites`, `cycle`, `size`, `head`, phases) but not `sheet_digest`, which `decide` requires with validate of the sheet (`agents_chantier.rs` descriptor, "required there"); `conforms` passes (the property is declared optional) while the real call is refused. Add it to the recipe and to the contract.
- RG-217-19 `resume_extend_cap` guard reads `refusal.id`; S-A1's `cap_reached` alert without a stored refusal (an old item) lists no extend row while `decide` accepts `extend_cap`. State "listed only with a stored refusal" in the contract.

---

## What holds

- The 19 ids and their order equal RA-W2 (19 names counted); the owner table follows 04 section 6 and the conflict with RA-W5 is surfaced (PD-7, CN-9).
- The golden literals checked against the code are true: F-STORE `s4` at-10 builds 7 entries (`created` then three `submitted`/`validated`), `attempt()` gives 7, `last_transition.by` is `pilot`, `phase` `skeleton`, the all-validated ended item has `rev 12` and `attempt 0`, `reopen_with` refuses `reopen-review` when never reached, `decide_in` refuses a note on `validate`, `end_for` maps as RG-217-15 says.
- `Value` has no null and `check_props` demands snake-case names and descriptions: the plan's optional-key design is right; object lists in outputs are legal (`check_schema`, `input` flag only); no hidden limit on nesting depth was found.
- `Replay` cannot occur with a non-hex payload (`apply` keys on `rev:option:payload`).
- No glob lowers a default in `zones.toml`; `view.rs` Full is explicit.

## Verdict

**Not ready for the skeleton.** Three blocking findings (DA-F01, DA-F02, DA-F03) and the shape decisions behind them need a pilot answer and a one-paragraph amendment to ST-216 and to the ST-211/ST-210 plans before T-1. After those, fix DA-F04..F18 in specs and plan (a v2 of `02_specs.md`, `04_plan.md`, `zones.toml`), split the PR (DA-F15), and move the wire-shape signature before T-1 (DA-F17). A second pass of this review is not needed if each finding below gets a line in a `## Resolution` table in `05_da_review.md`; the three blocking ones should be re-read by the pilot.

## Folding

Every finding was checked against the real sources first (S-A1 code in the `st-208` worktree, the ST-216 plan in `st-215-plan`, `origin/docs/st-211-plan` and `origin/docs/st-210-plan`, `scripts/full-paths.toml`). **No finding was rejected**: all 25 evidence claims held. Where the finding offered options, the choice and the reason are in the disposition. Items that are real pilot decisions are PD-12, PD-13, PD-14 (new) and PD-8 (numbers added), listed in `04_plan.md` 'Pilot decisions'. `chantier.rs` is a Full file: its edit (T-1b) waits for the pilot's go at stop 0.

| Finding | Severity | Disposition | Where folded |
|---|---|---|---|
| DA-F01 | blocking | Folded, pilot decision PD-12. Verified against ST-211 WK-23/F-03 and ST-210 N-69: both read five entries and dedupe repeated ids. Item-level `other_actions` is now the always-five of the named session plus `settle_release`/`settle_keep` on a final item with an open question | 02 RG-217-23 (rewritten), RG-217-3, RG-217-10, RG-217-25, RG-217-31 (shorthand, `01`/`21a` literals); 03 AD-11, section 2; 04 T-5; PD-12 |
| DA-F02 | blocking | Folded, pilot decision PD-13. Verified: ST-216 T-16 exports only `resume_guard`; rows are built in `agents_session.rs`; ST-216 RG-216-25 and DA-8 differ from v1 RG-217-23. S-A2 must export a pure `session_verbs` (amendment A1) and `RecordFact` gains `has_ref`, `adopted`; `view.rs` never computes a per-record guard; a property compares with the session row | 02 RG-217-37 (A1), RG-217-6 (`records`), RG-217-23; 03 section 7; 04 dependencies, T-5, T-8c; stop 0 |
| DA-F03 | blocking | Folded. Verified in `Chantier::apply` (no PR check for `End`, `check_digest` only for validate, no `patch_changed` for rebind). Property split in two layers: cell plus membership (pure, T-6), guard-layer refusals through the real actions (wiring, T-8c), each with its refusal id | 02 RG-217-20 (rewritten), RG-217-19; 04 T-6, T-8c |
| DA-F04 | major | Folded. Verified `amend(&[])` refuses when `kept == 0`. `amend` is decided by the cell alone, not by the dry run; tests for kept 0 and kept 3 | 02 RG-217-19; 04 T-4 |
| DA-F05 | major | Folded, pilot decision PD-14. Verified `fn decision` is private; the edit is certain, in a Full file: one `pub fn option_label` that `decision()` also calls, a named stop, listed in zones.toml, rebase note for S-A1/S-A5 | 02 RG-217-38, RG-217-3; 03 zones; 04 T-1b, stop 0; zones.toml |
| DA-F06 | major | Folded (PD-13, amendment A2). Prerequisites come from the stored `story_blocked` refusal (`cause` plus `after`), no epic read per row; goldens `17a..c` now lead `launch_refused` with the prerequisite in `detail` (tie (f)) | 02 RG-217-37, RG-217-6, RG-217-16, RG-217-31; 03 section 2; 04 T-7a |
| DA-F07 | major | Folded. `Released` kept in `RecordFact`; a `Released` holder reads `no_live_session` (S-A2's `owed` is `None`); cross-check property `launch_* iff owed is Some` | 02 RG-217-7, RG-217-17, RG-217-6; 03 section 2; 04 T-2, T-6 |
| DA-F08 | major | Folded. Verified `sheet_view` filters by `scope::is_of`. Records grouped by `(project, name)`; two-project test | 02 RG-217-36, RG-217-26; 03 section 3; 04 T-7b, T-8b |
| DA-F09 | major | Folded, rejected the alternative of asking S-A2 for `ended_at`. `since` of `no_live_session` is absent; `ended_at` dropped; golden `10` has no `since` | 02 RG-217-7 row 10, RG-217-6, RG-217-31; 04 T-2, T-9 |
| DA-F10 | major | Folded. Verified `settle` needs `answer` in `release|keep`. Two rows `settle_release`, `settle_keep`, `expects` gains `answer` (eight members); `question_open` read as `settle` reads it; row in the call-recipe property | 02 RG-217-3, RG-217-6, RG-217-23, PD-11; 04 T-5, T-8c |
| DA-F11 | major | Folded. Verified three callers of `show_of`. View fields added by `with_view` outside `show_of`; `restate` carries them (rev_stale `state` equals `show`); the other error `state` carries none, stated in the contract | 02 RG-217-35; 03 wiring; 04 T-7a |
| DA-F12 | major | Folded (PD-8 numbers). Forge reads for a pilot principal only, 10 s per-`list` budget on the injected clock, per-read deadline owned by the adapter (a preflight check, a stop if absent); blocking-sim test | 02 RG-217-29, PD-8; 03 section 3; 04 T-1, T-7b, T-8b; PD-8 |
| DA-F13 | major | Folded, option 1 (the claim kept). `list` builds the sheet view only for old `sheet` entries with an empty stored digest, from the records slice already read; `list_chantiers` becomes an `Agents` method; fixture with a temp git repo named | 02 RG-217-24; 03 wiring; 04 T-7b, T-8a, T-8b |
| DA-F14 | major | Folded. Generator stated: a refusal is drawn only when no record holds the current attempt (and `session_lost` only with a `Lost` record) | 02 RG-217-17; 04 T-6 |
| DA-F15 | major | Folded. Three PRs (A pure view, B wiring, C goldens and close), T-7 split into T-7a/T-7b, sims own task T-8a, T-8 split into T-8b/T-8c; sizes and merge order restated, stop 5 fallback named | 02 RG-217-34; 04 intro, tasks, PR plan, summary; 01 size section; state.json |
| DA-F16 | major | Folded. One reviewed generation by a throwaway script after the code, line-by-line review against the RG-217-31 table, digests computed by it, no switch kept; the owner of a golden found wrong is the story session | 02 RG-217-39; 04 T-9 |
| DA-F17 | major | Folded. Signature of the wire shape moved to stop 0 before T-1 (contract file written at T-0); ST-211/ST-210 amendments (ms, F-01 names) and ST-216 A1..A4 are preconditions | 02 CN-13; 03 section 10; 04 T-0, stops |
| DA-F18 | major | Folded. Three corrections: `valid_for` takes three arguments (A5, a fix here), `pr` is an absent key (A4), the PR reader returns `PrState` (A3); owner: S-A2 author, before the skeleton | 02 RG-217-37, CN-12; 04 dependencies, T-1 preflight |
| DA-F19 | minor | Folded, first option: the `sheet_ready` field and guard are deleted | 02 RG-217-6, RG-217-19; 03 section 2; 04 T-1 |
| DA-F20 | minor | Folded. Verified `chantier_of` is private to `mvp_store_snapshot.rs`; `list`/`show` take no lock. Four sentences corrected (builders via `Chantier::create/submit/decide`, no lock claim, `ponytail:` wording with N decodes) | 03 section 3; 04 T-1, T-4 |
| DA-F21 | minor | Folded. `docs/glossary.md` listed Gen (not in `full-paths.toml`); `chantier.rs` listed Full as edited; `#[path]` declaration of new test modules stated, `support/mod.rs` untouched | zones.toml; 03 zones; 04 zones section |
| DA-F22 | minor | Folded. The sim-based `later_facts_are_absent...` test replaced by a unit test on `collect`; RG-217-5 detector is the literal-order assertions; the replay check is one `continue` line, not a property | 02 RG-217-5, RG-217-19; 04 T-4, T-7a, T-6 |
| DA-F23 | minor | Folded. Golden items built through public transitions and pinned in `view_samples.rs`; `with_times`/`with_review` read back, rewrite, write; `s4` dependency recorded | 02 RG-217-32; 04 dependencies, T-8a |
| DA-F24 | minor | Folded. Missing stops added (stop 0 amendments, `chantier.rs`, S-A4/S-A5 rebase rule); T-1 sized M | 04 stops, T-1; 02 RG-217-34 |
| DA-F25 | minor | Folded. Presence refusal named (`routes::presence_refusal`, id `presence_required`, checked at skeleton); `sheet_digest` added to the call recipe and the contract | 02 RG-217-21, RG-217-3; 04 T-0, T-8c |
