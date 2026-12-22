# Phase 8 review: ST-37, executor and lease

Range reviewed: `origin/main...HEAD` (merged `origin/main` and `origin/st-34/story`). Skills: `reviewer`, `ponytail:ponytail-review`.

## Verdict: APPROVED

## Specs

| Rule | Status | Where |
|---|---|---|
| RG-ST37-1.1 steps 1 to 7 | covered | `agents_exec.rs` `take`, `checks`, `recheck_and_launch`; pure order in `exec.rs`; rows 1 to 12 in `crates/cli/tests/agents_exec.rs` |
| RG-ST37-1.2, 1.3 (who, command bytes, environment) | covered | `exec::allowed`, `exec::bound`, `lease::Taken::launch`; tests `nobody_else_may_ask`, `the_command_sees_no_arbitre_variable_and_no_terminal`, `a_go_runs_once...` |
| RG-ST37-2.1, 2.2 (lease, recovery) | covered | `lease.rs`; tests `lease.rs` (real `sh`, 8 parallel takes, grandchild keeps the lease), `a_dead_envelope...`, `a_request_that_recovers...` |
| RG-ST37-3.1 to 3.5 (bound, settle, copy, lost, file) | covered | `lease::Running::wait`, `exec::settle`, `write_outcome` |
| RG-ST37-4.1 (guards) | covered by ST-44 guards on `executing`, test `nothing_changes_under_a_running_command` |
| RG-ST37-4.2 (source read) | partial | contract placeholder: value `closed` closes, anything else clears; ST-34 has no writer, simulated in test |
| RG-ST37-4.3 (`copy_in_use`) | pure function + vectors, no caller until ST-39 |
| RG-ST37-5.1 (interrupt, pilot only) | covered | in-process tests (rows 27, 28, 30, 31) and CLI absence (row 29) |

ST-34 handoff: `taken_at` is written with `executing` and never cleared, so the "done outside the executor" alert no longer fires for a gesture the executor took.

## Findings and dispositions

- R-1 (MAJEUR, fixed during phase 7): the refusal data (blockers) was lost between the envelope and the requester; the envelope's first line now carries the encoded data. Test `a_reopened_blocker...` asserts it.
- R-2 (MAJEUR, fixed): a test of the pending source read passed for the wrong reason (the command succeeded, which closes the item anyway); the command now fails so only the pending value can close it. Wrong case tried.
- R-3 (MINEUR, fixed): matrix row 24 had no acceptance test; `unreadable_settings_count_as_critical` added.
- R-4 (MINEUR, accepted, recorded in the decision file): a take landing in the microseconds between the last holder's exit and the envelope's re-take writes a `lost` outcome that the real one overwrites.
- R-5 (MINEUR, accepted): `agents.exec.recover` and a recovering take write no signal (a module cannot); the reading shows the outcome.

Mutation testing is suspended (sprint v4.1); catch-up session on `crates/agents/src/{exec,lease}.rs`. One survivor already known: `OpenOptions::mode(0o600)` (equivalent, `set_permissions` follows).

## Ponytail review

- `exec.rs`: `lost_cause` and `ended_cause` overlap; kept apart, one reads a lost run and the other a finished one, merging would add a boolean parameter. Left.
- `exec::copy_in_use`: no caller until ST-39; kept, it is INV-ST37-5 and tested.
- Nothing hand-rolled that std ships: `File::try_lock`, `CommandExt::process_group`, `mpsc::recv_timeout`. No new dependency, crate or CI row.
- net: -0 lines worth cutting. Lean enough.

## Wrong cases tried (one broken variant per behaviour, test went red)

`settle` consume branch; take order (playable before the taker rule); exit mapping (`Exited` guard); recovery newer-outcome test; recheck after `executing`; copy conformity check; fingerprint-to-command binding; caller check; `ARBITRE_*` scrubbing; pending read closing; unreadable settings as critical (inverted); no `stop_group` on interrupt; interrupt not recorded; stop only while held; lock not taken; stdout not inherited by the command. Survivor: file mode at creation (equivalent).

## 2026-12-22: who may ask for a run, by work item key

Range: branch `fix/gesture-item-identity`. Independent Opus review by reading, seven passes; `ponytail:ponytail-review` on both source diffs.

**Verdict: merge once the local checks pass; pilot approval required (authorization).**

Found and fixed: a mistyped `project` fell back to the name; a gesture from outside Anvil was matched by name; a gesture with no chantier got an empty work item key; two projects shared one gesture for the same deposit; the executor compared only the command and directory with the go (now scope, target, repository, copy and commit too); a redeposit resealed the repository and copy without storing them, then kept the previous session; a legacy work item record was not recognised.

After the pilot suspended the signature: the go seals its work item and project (`Origin`), and an unresolved work item is refused, never matched by name. Found and fixed in that change: a gesture marked stale could not be sealed again from the same head; a failed read counted as "no project" and cleared a valid go; `grant` and `list` presented a dead go as valid; a gesture sealed again between the checks and the launch ran the checked order.

Pilot's amendment (2026-12-22): an unresolved gesture is run by the authenticated pilot only; before, the session that deposited it could too.

Accepted, written in `docs/contract/ST-37.md`: one damaged project record reads as a removed project (fails closed); a caller Anvil did not start declares who it is; a gesture deposited before the change gets a new id when deposited again.

Ponytail, on the first change then on the sealing one: `Order` and `Origin` replace argument lists; `Who`, `Party` and `Ticket.chantier` are gone. `grant` writes the stale marker in two places (a new go, a repeated one): left, merging them would hide which check ran.

Independent delta review of the amendment (Opus, by reading, `b11878bc..80c882fd`), 2026-12-22: **go**, nothing blocking. Its three points are fixed after it, and were not reviewed again:

- a go whose work item became unresolved was refused at step 3 without being cleared; the attempt now writes the stale marker and clears the go whoever asks, as signed (`a_go_whose_work_item_is_lost_is_cleared_whoever_asks`);
- the pilot's run of a never-resolved gesture had no end-to-end test (`a_gesture_whose_work_item_cannot_be_resolved_is_refused_never_matched_by_name`);
- a comment over 100 columns.

Wrong cases tried on them: the clearing removed, the pilot refused on an unresolved gesture; 4 tests fail, those two among them.

Second delta review (Opus, by reading, `80c882fd..936b2a86`), 2026-12-22: **go**. Folded in after it, not reviewed again:

- a run refused before step 3 (a name two projects hold, a contradicted identity) or by the merge gate kept a dead go; now any run tried clears it, except while the gesture is executing (`any_run_tried_after_a_move_clears_the_go`, each case seen failing without its fix);
- the pilot's ticket is tested from the principal to the envelope's read (`only_the_authenticated_pilot_gets_a_pilot_ticket`).

Not done: clearing the go when a new approval finds the copy stale. That path is reached only when no go is stored (`grant_checks`), so there is nothing to clear, and a test holds that it writes one field.

Third delta review (Opus, by reading, `936b2a86..3f4a4819` and the merge of `main` at `cf0930fa`), 2026-12-22: **go**, no semantic conflict in the merge. Left as they are, all fail closed (the run is refused, the go must be given again):

- a run whose session copy was deleted now says that the work item or project changed, where it said that the copy is missing (new in `d2fefc0a`: the origin of a copy that is gone does not read as its project);
- the clearing does not check that the go it clears is the one it read: a go given again in that moment is cleared too;
- a run refused for its fingerprint, or while another run holds the lease, leaves a dead go in place; it stays unusable while its origin differs.

Not tested: a dead go is kept while its gesture is executing.

## 2026-12-22, evening: what the whole run found

The whole tests of `anvil-agents` and `anvil`, run on the merge with `main`, found what three readings had not:

- **33 tests of deposits failed.** A deposit now asks for the data directory (the directory of the store this process uses). It compares the gesture's working copy with `<data>/worktrees/`, where Anvil cuts copies, to know which work item and project the copy was cut for. It resolves links in the two paths; **it opens no store and reads no file there.** Three test fixtures named no directory, so the path fell back to the default store's, which a development build refuses. The fixtures now give their own throwaway directory.
- **Can a test or a tool reach the real store that way? No.** The path is only compared. A unit test is refused the default one in a release build too (`cfg!(test)`, `store.rs`); the tests of the binary always name a store in a temporary directory. The installed binary without `--store` compares with the directory of the store it already has open.
- A method was named `conforms`, a word `tests/one_dispatcher.rs` keeps for the dispatcher. Renamed `refuse_changed`; same code.
