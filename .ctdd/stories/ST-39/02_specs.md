# Functional specifications: ST-39, End of work item (enforced cycle and cleanup)

## Traceability
- Source: `01_story.md` (this folder); frame `.ctdd/cadre/02_specs.md` SPEC-US-32 (RG-32.1 to 32.3, 32.5 to 32.7; INV-145 to 148, 164; PROP-57; RG-32.4 out of V1) and SPEC-US-28 (RG-28.0 to 28.6; INV-129 to 132, 163; PROP-38, 54; INV-128 retired for PROP-54; RG-28.7 out of V1); `05b_da_specs_v4.md` (N-6, N-8, N-9, Q4 and Q2 of iteration 3); plan v4.2 PL-16.
- Code read at `ae8c29c`: `crates/agents/src/{session,launcher,gesture,pilot,exec,settings,refusal}.rs`, `crates/sources/src/{git,forge}.rs` (note: `Git::is_ancestor`, `on_protected_branch`, `default_branch` are stubs answering "not implemented yet"), `crates/core/src/{ports,sim_ports}.rs` (`Repo`, `Forge`, `SimRepo`, `SimForge`), `crates/cli/src/wiring/{agents,agents_session,agents_pilot,agents_exec,arbitre_pilot}.rs`.
- Date: 2026-12-06. Status: DRAFT v2 (folds DA iteration 1: F-1 to F-9; see `05_da_review.md`). Written in English. Phase 2 applied by hand: the `specificateur` skill returned instructions only; its format and the invariant/property rule were followed.
- Rule ids are `RG-ST39-n.m`; each cites the frame rule it refines. The frame's French words (chantier, copie de travail) are `work item` (code: `chantier`) and `copy`.

## Glossary

| Term | Definition |
|---|---|
| work item / `chantier` | A name `[a-z0-9-]+` (ST-38a `valid_name`) grouping sessions. Gets a stored record `agents/chantier/<name>` when first launched after this story. |
| phase | `{name, roles[], pilot, state}`. `name` unique inside the work item, `[a-z0-9-]{1,32}`; `roles` non-empty set of role words `[a-z0-9-]{1,32}` (max 8); `pilot` = the pilot must validate it (default true). |
| state | `closed`, `in_progress`, `to_validate`, `validated`. |
| current phase | The first phase that is not `validated`; none when all are. |
| cycle | An ordered phase list used as the template of new work items: the repository's, else the default, else the built-in. |
| built-in cycle | `story` (roles `story-writer`), `specs` (`specificateur`, `architecte`), `plan` (`planner`), `da` (`devil-advocate`), `code` (`skeleton`, `codeur`), `review` (`reviewer`); all `pilot = true`. Order from matrix row 9 of the frame (plan validated before the devil's advocate runs) (A-5). |
| round | Number of times a phase went to `to_validate`; makes the decision item id unique. |
| history | Append-only list `{at, kind, phase, by}`; kinds `created, submitted, validated, resumed, reopened, amended, ended, abandoned, cycle_bypassed`. `by` = `pilot` or a session id. |
| main review | The forge review of the work item (`owner/repo#n`), given once. |
| ended | `ended ⇔ all phases validated ∧ (no main review ∨ main review merged)`; `ended_outside_cycle` when the review is merged while a phase is not validated. `abandoned`: declared by the pilot. Both are final and trigger the cleanup. |
| resource | Something a work item created: `{kind, id, size?}`; kinds in V1: `copy`, `session`, `compose`. |
| marker | What attributes a resource to a work item, set at creation: copy = path under `<data>/worktrees/<chantier>/`; session = a stored session record naming the work item; compose = project name equal to the id of one of its copies. |
| outside any work item | A resource with no marker (for example a Compose project under another name). Listed apart, never returned by itself. |
| verdict | `recoverable` or `kept(reason)`; `reason` is one of `not_proven`, `unreadable`, `changes`, `go_authorized`, `go_running`, `session_live`, `shared`, `no_rule`. |
| end question | One `pending_decision` item `cl-<chantier>-<n>` listing, in the resource inventory, every kept resource with its reason; options `release`, `keep`. |
| decision item | One `pending_decision` item `ph-<digest>` per `(chantier, phase, round)`; options `validate`, `resume`, `back-<phase>` for each earlier phase. |
| `<data>` | The directory of the store file (ST-38a `data_dir`). |

## Specifications by user story

### SPEC-US-1 : Phases stored in OpenArbitre, never in the branch
**Ref:** US-1 (frame US-32), RG-32.1, N-6, Q4 of iteration 3.

**RG-ST39-1.1 : Creation and source of the list** `@Invariant` (refines RG-32.1)
- **AC:** AC-1.1, AC-1.2.
- **Expression:** `phases(c)` is written once, when `c` is first launched, from `cycle(repo(c))` else `cycle(default)` else the built-in cycle; first phase `in_progress`, others `closed`; history `created`. No read of any file of any working copy or branch takes part in it or in any later decision. Creation is not reserved (any launch creates); the list is.
- **Errors:** a stored cycle that no longer satisfies RG-ST39-1.2 (hand-edited store) → built-in used and a problem `phase_cycle_invalid` shown; never a refusal of the launch.

**RG-ST39-1.2 : A cycle is well formed** `@Invariant`
- **Expression:** 1 to 12 phases; names unique, `[a-z0-9-]{1,32}`; each `roles` a non-empty set of at most 8 words `[a-z0-9-]{1,32}`; `pilot` a boolean. Any other list → refusal `phase_invalid` naming the field. Setting a cycle (`cycle-set`) is pilot only, for the default or for one repository, and never touches existing work items.

**RG-ST39-1.3 : States and shape** `@Invariant` (refines RG-32.1, RG-32.2)
- **Expression:** at all times the validated phases are a prefix of the list, at most one phase is `in_progress` or `to_validate`, and when one exists it is the current phase; every phase after the current one is `closed`; `current` is the first non-validated phase.

**RG-ST39-1.4 : Launch gate** `@Invariant` (refines RG-32.2 (a), AMB-35)
- **AC:** AC-1.4. **Expression:** `launch(c, role)` with a stored record requires `current(c)` to exist and `role ∈ roles(current(c))`, whether the caller is the pilot or a session; otherwise refusal `phase_role_refused` naming the current phase (or "all phases validated, reopen one") and its roles. A work item without a record is not gated. The check and the creation of the record happen under the launch lock, before the cap check, so two launches cannot create two lists.

**RG-ST39-1.5 : Hand a phase over** `@Property` (refines RG-32.3)
- **AC:** AC-2.1. **State required:** the stored phases. **Simulator:** store plus a started, token-proven session.
- **Expression:** `submit(c)` by a proven session of `c` whose role ∈ roles(current): current `in_progress` → if `pilot(current)`: `to_validate`, `round + 1`, and one decision item for `(c, current, round)`; else `validated`, next phase `in_progress` (or none). History `submitted` (and `validated` when automatic). Caller not a proven session of `c`, role outside the phase, or current not `in_progress` → refusal `phase_transition_refused`. Same call twice: the second is refused (not `in_progress`), nothing written.

**RG-ST39-1.6 : The pilot decides** `@Invariant` (refines RG-32.3, RG-32.5, N-8)
- **AC:** AC-2.1, AC-2.2, AC-2.3. **Expression:** `decide(c, option)` is pilot only and needs the open decision item of `current(c)`:
  - `validate`: current `to_validate` → `validated`, next phase `in_progress`;
  - `resume`: current `to_validate` → `in_progress`;
  - `back-<p_j>`: `reopen(c, p_j)` (RG-ST39-1.7).
  The decision item is closed in the same write. A later phase never opens before the previous is validated. Unknown option, or item not open (already answered, superseded) → refusal `phase_transition_refused`, nothing written.

**RG-ST39-1.7 : Send back** `@Invariant` (refines RG-32.5)
- **AC:** AC-2.3. **Expression:** `reopen(c, p_k)` (pilot only; also available without a pending decision) with `p_k` validated or current: `p_k` becomes `in_progress`, every `p_j`, `j > k`, becomes `closed`, validated phases before `k` are unchanged, history keeps every previous entry and adds `reopened`. An open decision item of `c` is closed (superseded). Unknown phase → `phase_invalid`.

**RG-ST39-1.8 : Amend** `@Invariant` (refines RG-32.6, INV-164)
- **AC:** AC-2.4. **Expression:** `amend(c, L)` is pilot only and absent from the catalogue offered to sessions. It replaces the non-validated suffix with `L` (RG-ST39-1.2; names also distinct from the validated phases); first phase of `L` `in_progress`, the others `closed`; validated phases, their order and the history are unchanged; an open decision item is closed (superseded). `L` empty while no phase is validated → refusal `phase_invalid`; `L` empty otherwise → all phases validated.

**RG-ST39-1.9 : History and merge go withdrawal** `@Invariant`
- **AC:** AC-2.5. **Expression:** history is append-only (every write that changes a phase adds an entry; none removes or edits one). Whenever a write leaves `¬all_validated(c)` (reopen, amend with a non-empty `L`, resume is not one: a `to_validate` phase was already unvalidated), the `authorized` mark of every active, not-executing gesture of scope `merge` tied to `c` (RG-ST39-2.1) is cleared in the same write; an executing one is not touched.

**RG-ST39-1.11 : Final and serialised** `@Invariant` (DA F-2, F-4)
- **Expression:** once `end(c)` is set (`ended`, `outside_cycle`, `abandoned`), `submit`, `decide`, `reopen`, `amend`, `review` and a launch with a new role are refused (`chantier_ended`); reopening an ended work item is out of V1 (RG-28.7 reopening). Every read-modify-write of a chantier record (creation, any transition, `end`, `settle`) runs under the launch lock, so a session's process and the pilot's process cannot lose each other's write. `show` and `list` read without the lock.

**RG-ST39-1.10 : Decision items belong to the chantier module** `@Invariant`
- **Expression:** an item `ph-…` or `cl-…` is closed, chosen or reopened only by its own actions; `arbitre.item.done`, `reopen` and `choose` refuse it (`use_chantier_decide`), as ST-42 does for `mg-` items.

#### Case matrix: US-1 and US-2

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 1 | First launch creates the list | Nominal | launch(c, story-writer) | no record, no cycle set | record with built-in cycle, `story` in progress, session started | 1.1, 1.4 |
| 2 | Coder before plan | Error | launch(c, codeur) | `plan` current | refusal naming `plan` and its roles | 1.4 |
| 3 | Plan-writer during plan | Nominal | launch(c, planner) | `plan` in progress | started | 1.4 |
| 4 | New work item, coder first | Error | launch(new, codeur) | no record | refused: the new list opens at `story` | 1.1, 1.4 |
| 5 | Cycle file changed in a branch | Edge | commit | any | phases unchanged | 1.1 |
| 6 | Repository cycle overrides default | Nominal | launch on repo with a cycle | default also set | repository cycle used | 1.1 |
| 7 | Stored cycle corrupt | Error | launch | invalid stored cycle | built-in used, problem shown, launch succeeds | 1.1 |
| 8 | Malformed cycle set | Error | cycle-set 13 phases / duplicate name / empty roles | — | `phase_invalid`, field named, nothing stored | 1.2 |
| 9 | Hand over, pilot must validate | Nominal | submit by `planner` session | `plan` in progress | `to_validate`, one decision item with options validate, resume, back-story, back-specs | 1.5 |
| 10 | Hand over, no pilot needed | Nominal | submit | phase `pilot = false` | validated, next in progress, no item | 1.5 |
| 11 | Submit by another role | Error | submit by `codeur` session | `plan` in progress | `phase_transition_refused` | 1.5 |
| 12 | Submit twice | Edge | submit, submit | — | second refused, nothing written | 1.5 |
| 13 | Validate | Nominal | decide validate | `plan` to validate | plan validated, `da` in progress, item closed | 1.6 |
| 14 | Resume | Nominal | decide resume | `plan` to validate | `plan` in progress, item closed, new round on next submit | 1.6 |
| 15 | Send back to specs | Edge | decide back-specs | `da` to validate, specs and plan validated | specs in progress, plan, da, code, review closed; history keeps both | 1.7 |
| 16 | Answer an answered item | Error | decide twice | — | second refused, nothing written | 1.6 |
| 17 | Session tries to validate | Error | session calls decide / amend / reopen | — | `pilot_only`; action not offered | 1.6, 1.8 |
| 18 | Amend the remaining phases | Nominal | amend [code, review] | story, specs, plan validated, `da` in progress | `da` gone, `code` in progress, `review` closed, validated unchanged | 1.8 |
| 19 | Amend to empty, nothing validated | Error | amend [] | none validated | `phase_invalid` | 1.8 |
| 20 | Amend to empty, all validated before | Edge | amend [] | specs validated, rest unvalidated | all phases validated | 1.8 |
| 21 | Amend with a name already validated | Error | amend [specs] | specs validated | `phase_invalid` | 1.8 |
| 22 | Amend supersedes the item | Edge | amend | `plan` to validate | decision item closed; answering it refused | 1.8, 1.10 |
| 23 | `item.choose` on a decision item | Error | `arbitre.item.choose` | open `ph-` item | `use_chantier_decide` | 1.10 |
| 24 | Reopen after all validated | Nominal | reopen review | all validated, merge go given | `review` in progress; go withdrawn | 1.7, 1.9 |
| 25 | Launch when all validated | Error | launch(c, reviewer) | all validated | refused: "reopen one" | 1.4 |
| 26 | Old work item without record | Edge | launch on legacy name with live sessions | no record | created with built-in cycle now (the chantier is new to the store) | 1.1 |
| 27 | Two launches race | Edge | two concurrent first launches | no record | one record; both checked against it | 1.4 |

### SPEC-US-3 : Merge only when every phase is validated
**Ref:** US-3, RG-32.2 (b), RG-32.7, N-8.

**RG-ST39-2.1 : Which work items a gesture is tied to** `@Invariant` (refines N-6; DA F-1)
- **AC:** AC-3.2. **Expression:** `tied(g)` is the set of: (1) the work item of the started session that deposited `g`, when the deposit was verified by its token (gesture record `verified = 1`, `session` = that session); (2) the work item whose marker directory `<data>/worktrees/<c>/` contains the copy of `g` (paths compared after canonicalisation); (3) the work item `g` declared. Every element that has a record is gated. The agent writes `copy` and `chantier` freely; only (1) is unforgeable, so all three count and the gate holds for each. A gesture tied to no work item with a record is not gated (not part of a cycle OpenArbitre runs).
- **Stated limit:** a session whose token was removed from its environment deposits as unverified and picks its `copy` and `chantier`; the threat model excludes a hostile session (frame PROP-53 retired). The gate stops drift and omission, the pilot still gives every go.

**RG-ST39-2.2 : The merge go** `@Invariant` (refines RG-32.2 (b), N-8, matrix row 5 of the frame, INV-146)
- **AC:** AC-3.1. **Expression:** `go(g)` with `scope(g) = merge` is accepted only if `all_validated(c)` for every `c ∈ tied(g)` that has a record; otherwise refusal `phase_not_validated` naming the work item and its first unvalidated phase, nothing written. The check sits after the existing go checks 1 to 6 and before the copy is read, and is repeated when the executor takes the gesture (so a go given and then invalidated cannot run). Other scopes are not gated (A-4).

**RG-ST39-2.3 : End of the work item** `@Property` (refines RG-32.7, PROP-57)
- **AC:** AC-3.3. **State required:** the main review in the forge. **Simulator:** `SimForge` (merge by the tool, merge outside).
- **Expression:** `ended(c) ⇔ all_validated(c) ∧ (review(c) = none ∨ merged(review(c)))`. `merged(review) ∧ ¬all_validated(c)` → `ended_outside_cycle(c)` and the alert `cycle bypassed` (history `cycle_bypassed`); the cleanup still runs (the work is merged). An unreadable review (forge failure, rate limit) → not ended, reason shown, never rassuring. `ended` is evaluated by `end(c)` only: `end` is the one reader of the forge and the one writer of the stored `end` and `alert`; `show` and `list` display them and never call the forge (DA F-6). When `end` sets a final state it closes the open decision item of `c` (superseded) in the same write. The review is given by `review(c, locator)`: a proven session of `c` may set it once, the pilot may change it; a different value from a session → `review_set`.

**RG-ST39-2.4 : Abandon** `@Invariant`
- **Expression:** `abandon(c)` is pilot only, final, starts the cleanup; everything unmerged lands in the end question (copies are `not_proven`). It exists because RG-28.6 speaks of abandoned work items and a work item whose review will never merge has no other end.

#### Case matrix: US-3

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 28 | Go before review | Error | go on merge gesture | `review` in progress | `phase_not_validated` naming `review` | 2.2 |
| 29 | Go, all validated | Nominal | go | all validated | accepted | 2.2 |
| 30 | Gesture omits the work item | Error | merge gesture, copy under `worktrees/c/…`, no `chantier` | `plan` current | still gated through the marker | 2.1, 2.2 |
| 31 | Gesture declares another name | Error | declares `other`, copy under `worktrees/c/…` | `other` has no record | gated as `c` | 2.1 |
| 32 | Foreign copy, unverified, no declaration | Edge | copy outside `<data>/worktrees`, no verified session | — | not gated (limit stated) | 2.1 |
| 33 | Non-merge scope | Edge | scope `preprod` | phases open | not gated (A-4) | 2.2 |
| 34 | Go given then phase reopened | Edge | reopen | merge go authorised | go withdrawn; executor take refuses if it raced | 1.9, 2.2 |
| 35 | Go running when reopened | Edge | reopen | gesture executing | gesture untouched | 1.9 |
| 36 | Normal end | Nominal | review merged | all validated | ended | 2.3 |
| 37 | Merged outside the cycle | Edge | review merged in the forge | `review` in progress | `ended_outside_cycle`, alert, cleanup runs | 2.3 |
| 38 | No main review | Nominal | all validated | no review | ended | 2.3 |
| 39 | Forge unreachable | Error | end | all validated, review given | not ended, reason `unreadable` | 2.3 |
| 40 | Session changes the review | Error | review(other) by session | review set | `review_set` | 2.3 |
| 41 | Abandon | Nominal | abandon | review never merged | end question lists all copies as `not_proven` | 2.4 |

### SPEC-US-4 : Inventory and space
**Ref:** US-4, RG-28.0, 28.1, 28.4, 28.5, INV-163, PROP-38.

**RG-ST39-3.1 : Attribution by marker** `@Invariant` (refines RG-28.0, INV-163)
- **AC:** AC-4.1. **Expression:** `chantier(r) = c ⇔ r carries a marker of c set at its creation` (glossary); otherwise `r` is outside any work item. No heuristic (names, dates, sizes). Compose: a project whose name is not the id of a copy of the work item is outside any work item (matrix row 4 of the frame).

**RG-ST39-3.2 : Inventory and space** `@Property` (refines RG-28.1, RG-28.5, PROP-38)
- **AC:** AC-4.2. **State required:** copies on disk, session records, Compose projects. **Simulator:** `SimRepo`, session records, `SimDocker`.
- **Expression:** `resources(c) = { r : chantier(r) = c }` by kind, with `size(r)` when known (copy: sum of the length of its files, symbolic links not followed; session: 0; compose: unknown, shown as such and not summed); `space(c) = Σ known sizes`; `freed(c) = Σ size(r) of resources returned at the end`, stored with the work item; the outside-any list is shown separately with no total attributed to a work item. A kind whose inventory cannot be read (Docker not installed) shows `unavailable` and its resources are unknown, never "none".

**RG-ST39-3.3 : A new kind adds without touching the core** `@Invariant` (refines RG-28.2)
- **AC:** AC-4.3. **Expression:** the rules of the end (RG-ST39-4.x) take, per kind, only `verdict(resource, facts)` and `release(resource)`; a kind with no verdict function is `kept(no_rule)`. A test registers a fake kind and the end handles it with no change to the end rules.

### SPEC-US-5 : Cleanup at the end
**Ref:** US-5, RG-28.2, 28.3, 28.6, INV-129 to 132, PROP-54, N-9, Q2 of iteration 3.

**RG-ST39-4.1 : Recoverable copy** `@Property` (refines RG-28.2, PROP-54, N-9)
- **AC:** AC-5.1, AC-5.2. **State required:** git state of the copy, the review in the forge, sessions, gestures. **Simulator:** `SimRepo` (`set_clean`, `add_ancestry`), `SimForge`, session and gesture records.
- **Expression:** `verdict(copy) = recoverable ⇔ (a) the copy has no uncommitted change to a tracked file ∧ (b) the review of its work item is `merged` per the forge ∧ (c) `head(copy) = head(review)` ∨ `is_ancestor(head(copy), head(review))` ∧ (d) no active gesture of that copy is `authorized` or `executing` ∧ (e) no live session is attached to it`. Squash merge and a branch deleted by the forge count (the review head stays readable in the forge). Otherwise `kept(reason)`: (a) → `changes`, (b)/(c) → `not_proven`, (d) → `go_authorized` or `go_running`, (e) → `session_live`; any read that fails (git, forge) → `unreadable`. Rule (e) is added here (not in the frame): removing a copy under a running session is never safe.
- **Limits:** a rebase merge rewrites commits, so a clean copy is neither the review head nor its ancestor and lands in the question; the review head sha must exist in the local object database (true when the copy pushed it, false when someone added a commit in the forge: then `unreadable`, kept). OpenArbitre never fetches. A release with the accord of a copy whose go is `authorized` leaves that gesture pointing at a missing copy: the take then refuses it as `copy_missing` (ST-37).
- **Untracked files:** `Repo::tracked_clean` ignores untracked files, and the port is frozen. Removal is by `git worktree remove` without force, which refuses a copy with modified or untracked files (ST-38a); that refusal is the safeguard for them and yields `kept(changes)` at the return.

**RG-ST39-4.2 : Recoverable session** `@Property`
- **Expression:** `verdict(session) = recoverable ⇔ state(session) ∈ {stopped, not_found} ∧ the conversation is kept`; a session record without a tool reference (a launch that crashed, ST-38a limit) is recoverable too (nothing exists in the tool). A live or unknown session → `kept(session_live)`. "Conversation kept" is read as "stopped, never purged by OpenArbitre" (A-1, answered 2026-12-06): the conversation stays under Claude Code's own retention, recoverable for a while after the merge, then disappears on its own. Returning a session removes its private files `<data>/sessions/<id>` and marks the record `released`; it does not call the tool's `rm` or `purge`.

**RG-ST39-4.3 : Recoverable Compose project** `@Property`
- **Expression:** `verdict(compose) = recoverable` (always, frame default). Returning it runs `docker compose -p <name> down` with a fixed argument vector: no `-v`, no `--volumes`, no `--rmi`, no shell. Docker unreadable or `down` failing → `kept(unreadable)`.

**RG-ST39-4.4 : Never return unsaved work** `@Invariant` (refines RG-28.3, INV-129, bloquant)
- **AC:** AC-5.5. **Expression:** `unsaved(r) → return(r)` needs the pilot's explicit accord (the answer `release` to the end question). **Hard refusals**, never overridden by the accord: `changes` (git refuses), `go_running`, `unreadable`, `session_live` (a live session is stopped only by the pilot through `session stop`, never here; its conversation counts as unsaved work), `shared` (RG-ST39-4.7). **Covered by the accord**: `not_proven`, `go_authorized`, `no_rule` (the kind's `release` is then called; a kind with no `release` stays kept). A kind with no rule is never `recoverable` by itself. (DA F-5)
- Consequence stated: with no force in the port (A-2), a dirty copy stays on disk and the pilot cleans it by hand; commits not pushed are safe because the removal keeps the branch when not merged.

**RG-ST39-4.5 : The end, one resource at a time** `@Property` (refines RG-28.2, RG-28.5, PROP-54; matrix row 6)
- **AC:** AC-5.1 to AC-5.3. **Expression:** `end(c)` runs only when `ended(c)`, `ended_outside_cycle(c)` or `abandoned(c)`. Under the launch lock, for each resource of `c` in the order compose, copy, session: read its facts now, compute the verdict, return it if `recoverable`, else add it to the kept list. A failure of one return keeps that resource with its reason and goes on. Then, if the kept list is non-empty and no end question is open, one item `cl-<c>-<n>` is created (title `Cleanup of <c>: N things kept`), whose detail is the inventory with each reason (read through `resources`). `end` twice: the second returns nothing already returned (absent = done), and creates no second question while one is open. `end` is idempotent and open to any caller; it refuses while the work item is not ended (`chantier_not_ended`).

**RG-ST39-4.6 : Answer the end question** `@Invariant` (refines RG-28.3)
- **Expression:** `settle(c, answer)` is pilot only. `keep`: the item is closed, nothing returned; a later `end` may open a new question. `release`: each kept resource is evaluated again now and returned unless a hard refusal of RG-ST39-4.4 applies (those stay kept and are listed in the output); the item is closed. An item already closed → refusal `phase_transition_refused`.

**RG-ST39-4.7 : Shared resource** `@Invariant` (refines RG-28.6, INV-132)
- **AC:** AC-5.4. **Expression:** `returned(r) ⇒ ∀ c ∈ chantiers(r) : ended(c) ∨ ended_outside_cycle(c) ∨ abandoned(c)`; otherwise `kept(shared)`. V1 kinds each carry one marker, so the rule bites only for a kind that yields several (the fake kind of the tests).

**RG-ST39-4.8 : Space and outside-any list** `@Invariant` (refines RG-28.4, RG-28.5, INV-130, 131)
- **Expression:** the total and the freed space are shown with the work item; a resource outside any work item is listed apart and `end` never returns it.

#### Case matrix: US-4 and US-5

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 42 | Inventory | Nominal | resources(c) | 2 copies, 2 sessions, 1 project | 5 rows, space = sum of copy sizes | 3.1, 3.2 |
| 43 | Compose under another name | Edge | resources | project not named after a copy | listed apart, not in `c` | 3.1 |
| 44 | Docker not installed | Error | resources | no `docker` | `compose` kind `unavailable`, not "none" | 3.2 |
| 45 | Fake kind | Nominal | end(c) | kind with no verdict | `kept(no_rule)` in the question; adding it changed no end rule | 3.3, 4.4 |
| 46 | Squash merge, branch deleted | Nominal | end | clean copy, head = review head, forge merged | returned | 4.1 |
| 47 | Head ancestor of review head | Nominal | end | clean copy, head ancestor | returned | 4.1 |
| 48 | Local commit not in the review | Edge | end | head neither equal nor ancestor | `not_proven` in the question | 4.1 |
| 49 | Tracked change | Edge | end | tracked file modified | `changes` | 4.1 |
| 50 | Untracked file only | Edge | end | `tracked_clean` true, untracked file present | `worktree remove` refuses; kept `changes`; copy intact | 4.1 |
| 51 | Review not merged | Edge | abandon | review open | `not_proven` | 2.4, 4.1 |
| 52 | Go authorised, not run | Edge | end | gesture `authorized` on the copy | `go_authorized` in the question | 4.1 |
| 53 | Go running | Edge | end then settle release | gesture `executing` | `go_running` before and after the accord | 4.1, 4.4 |
| 54 | Live session in the copy | Edge | end | session state active | `session_live`, copy kept | 4.1 |
| 55 | Stopped session | Nominal | end | stopped | returned: files removed, record `released` | 4.2 |
| 56 | Crashed launch leftover | Edge | end | session record with no tool reference | returned | 4.2 |
| 57 | Compose project | Nominal | end | project named after a copy | `down` without `-v` or `--rmi`; recorded | 4.3 |
| 58 | `down` fails | Error | end | docker returns an error | `kept(unreadable)`; others continue | 4.3, 4.5 |
| 59 | Pushed between decision and return | Edge | end | copy dirty-unpushed then clean-equal at return time | judged at the return | 4.5 |
| 60 | Forge unreachable at return | Error | end | forge fails for a copy | `unreadable`, kept | 4.1, 4.5 |
| 61 | Second end | Edge | end twice | question open | no second question; nothing re-returned | 4.5 |
| 62 | Settle `release`, dirty copy | Edge | settle | copy with changes | kept, listed in the output; copy intact | 4.4, 4.6 |
| 63 | Settle `release`, unpushed clean copy | Edge | settle | clean, head not ancestor | removed (branch kept); work reachable by the branch | 4.4, 4.6 |
| 64 | Settle `keep` | Nominal | settle | — | item closed, all kept | 4.6 |
| 65 | Shared by two work items | Edge | end(c1) | c2 not ended | `shared`, kept | 4.7 |
| 66 | Outside any work item | Edge | end | foreign project | untouched, listed apart | 4.8 |
| 67 | Freed space | Nominal | end | 6 GB returned | `freed(c) = 6 GB` shown | 3.2, 4.8 |
| 68 | End before ended | Error | end | review open | `chantier_not_ended` | 4.5 |
| 69 | Verified deposit from the main repository | Error | merge gesture by a verified session of `c`, `copy` = repository root, no `chantier` | `plan` current | gated through the depositor's work item | 2.1, 2.2 |
| 70 | Verified session of A deposits for B | Error | session of A, declared `B`, copy in B | A all validated, B not | refused naming B | 2.1, 2.2 |
| 71 | Failed launch leaves nothing | Edge | launch of a new work item refused later (`repo_not_trusted`) | no record before | no chantier record, no history | 1.1, 1.4 |
| 72 | Transition after the end | Error | reopen / amend / submit | `end` set | `chantier_ended`, nothing written | 1.11 |
| 73 | Outside the cycle closes the item | Edge | end | review merged, `review` to validate with its item open | item closed (superseded) | 2.3 |
| 74 | Launch on an ended work item | Error | launch | `end` set | `chantier_ended` | 1.11 |
| 75 | Settle `release`, kind with no rule | Edge | settle | fake kind with a `release` | released on the accord; a kind without `release` stays kept | 4.4 |
| 76 | Submit and reopen at once | Edge | two processes | `plan` in progress | both applied in some order, history has both entries | 1.11 |
| 77 | Canonical path | Edge | gesture copy given as `/private/var/…` | stored path `/var/…` | same work item | 2.1 |
| 78 | Shared kept after the accord | Edge | settle release | resource shared with an unended work item | kept (`shared`) | 4.4, 4.7 |

## Dependencies

| Dependency | Type | Description | Impact |
|---|---|---|---|
| ST-38a sessions | Internal | session records, copy path and branch naming, `copy_in_use` check, launch lock, token proof | Blocking (merged) |
| ST-34 forge | Internal | `Forge::read(Review, locator)` gives `state` and head sha, squash included | Blocking (merged) |
| ST-44 / ST-37 | Internal | `grant` and the executor `take` are where the merge gate is added | Blocking (merged) |
| ST-36 | Internal | the interface offers `validate`, `amend` and the decision actions as pilot actions | Non-blocking: actions testable as `UiUser` |
| `Git::is_ancestor` | Internal | stub today, must be real (`git merge-base --is-ancestor`) | Blocking, in `arbitre-sources` (Std) |
| Docker CLI | External | `docker compose ls -a --format json`, `docker compose -p <name> down` | Non-blocking: unavailable ⇒ kept |
| ST-42 | Internal | still changing `arbitre-agents` and `arbitre-memory`; ST-39 starts after it merges | Scheduling |

## Conflicts and ambiguities

| # | Rules | Description | Resolution proposed |
|---|---|---|---|
| CONFLIT-ST39-1 | RG-32.1 order ("…, devil's advocate, plan, …") vs frame matrix row 9 (plan validated, devil's advocate in progress) | Two orders for the default cycle | Matrix order: `plan` then `da` (A-5) |
| CONFLIT-ST39-2 | RG-28.3 "pilot's accord returns unsaved work" vs the frozen `Repo` port (no force) | With the accord, a dirty copy still cannot be removed | Accord never overrides git's refusal; stated in RG-ST39-4.4 (A-2) |
| CONFLIT-ST39-3 | RG-28.2 session "conversation archived" vs the launcher having no archive notion | Nothing to read | "Stopped, never purged" (A-1) |
| CONFLIT-ST39-4 | RG-32.2 (b) "gesture of scope fusion" vs ST-33 scope word `merge` | Name | `merge` |
| CONFLIT-ST39-5 | RG-32.1 "cycle réglable par dépôt" vs plan sheet silence | Per repository or one default | Both: repository first, then default |

## Candidate invariants (C-TDD summary)

### @Invariant (stateless, blocking)
- `INV-ST39-1`: phases are decided and read from the store only, never from a branch (RG-ST39-1.1) [INV-145]
- `INV-ST39-2`: validated phases form a prefix; at most one current phase; later phases closed (RG-ST39-1.3) [INV-145, 148]
- `INV-ST39-3`: `launch(c, role)` ⇒ `role ∈ roles(current(c))`, caller pilot or session (RG-ST39-1.4) [INV-146 (a)]
- `INV-ST39-4`: a merge go is accepted only if all phases are validated, at the go and at the take (RG-ST39-2.2) [INV-146 (b), N-8]
- `INV-ST39-5`: reopen closes every later phase; amend leaves validated phases and history unchanged; history is append-only (RG-ST39-1.7 to 1.9) [INV-148, 164]
- `INV-ST39-6`: only the pilot validates, sends back, amends, sets a cycle, settles or abandons; none is offered to a session (RG-ST39-1.6 to 1.8, 2.4, 4.6) [INV-147, 164]
- `INV-ST39-7`: the merge gate holds for every work item a gesture is tied to: its verified depositor's, its copy's marker, its declared one (RG-ST39-2.1) [N-6]
- `INV-ST39-16`: a final work item takes no transition; every transition runs under the lock (RG-ST39-1.11)
- `INV-ST39-8`: a resource belongs to a work item only through its marker (RG-ST39-3.1) [INV-163]
- `INV-ST39-9`: a kind with no rule, or an unreadable fact, is never recoverable (RG-ST39-3.3, 4.4) [INV-129]
- `INV-ST39-10`: a copy referenced by an authorized gesture is not recoverable; with an executing gesture it is never returned, accord included (RG-ST39-4.1, 4.4) [PROP-54]
- `INV-ST39-11`: unsaved work is never returned; removal is without force; `compose down` has no `-v` and no `--rmi` (RG-ST39-4.3, 4.4) [INV-129, bloquant]
- `INV-ST39-12`: a shared resource is returned only after every work item ended or was abandoned (RG-ST39-4.7) [INV-132]
- `INV-ST39-13`: a resource outside any work item is never returned by `end` (RG-ST39-4.8) [INV-130]
- `INV-ST39-14`: total and freed space are shown (RG-ST39-3.2, 4.8) [INV-131]
- `INV-ST39-15`: decision and end-question items are closed only by their own actions (RG-ST39-1.10)

### @Property (stateful, simulator needed)
- `PROP-ST39-1`: any sequence of submit, decide, reopen, amend keeps INV-2 and a monotone history — simulator: store + proven sessions — RG-ST39-1.3 to 1.9
- `PROP-ST39-2`: the verdict is computed from facts read at the return, not at the decision of the end — simulator: `SimRepo` + `SimForge` changing between calls — RG-ST39-4.5 [PROP-54]
- `PROP-ST39-3`: `ended ⇔ all validated ∧ (no review ∨ merged)`; merged review with an unvalidated phase ⇒ outside the cycle + alert — simulator: `SimForge` — RG-ST39-2.3 [PROP-57]
- `PROP-ST39-4`: inventory of `c` = its marked resources; space = sum — simulator: machine + Docker simulated — RG-ST39-3.2 [PROP-38]
- `PROP-ST39-5`: `end` is idempotent and keeps at most one open question — simulator: store — RG-ST39-4.5
- `PROP-ST39-6`: a registered fake kind is handled with no change to the end rules — RG-ST39-3.3
- `PROP-ST39-7`: copy verdict truth table: (clean, merged, head equal / ancestor / other, forge unreadable) — simulator: `SimRepo` + `SimForge` — RG-ST39-4.1 [PROP-54, N-9]
