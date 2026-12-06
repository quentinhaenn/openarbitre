# Devil's Advocate review: ST-39, End of work item (enforced cycle and cleanup)

Phase 5 applied by hand: the `devil-advocate` skill returned instructions only; its 7 axes and severities were followed. Code read to check the claims: `crates/cli/src/wiring/{agents,agents_session,agents_pilot,agents_exec,arbitre_pilot}.rs` (deposit path, `reserve`, `undo`, `grant`, `checks`, `guard`), `crates/agents/src/{gesture,pilot,session}.rs`, `crates/sources/src/git.rs`, `crates/core/src/{ports,sim_ports}.rs`.

## Iteration 1 (plan v1, specs v1): BLOCKED

### [BLOCKING] F-1 : The merge gate is bypassed by the agent's own deposit
- **Axis**: Sécurité & intégrité. **Source**: specs RG-ST39-2.1, 2.2, INV-ST39-4, 7; `gesture.rs` `Deposit` (`copy`, `chantier` are free text from the depositor); `agents.rs` `create` (the record stores `copy` and `chantier` as given, `session` = caller, `verified` separate); frame N-6 ("US-32 par l'outil, pas par la bonne volonté de l'agent"). **Tasks**: T-6.
- **Description**: RG-ST39-2.1 resolves the work item of a gesture from the copy path marker, then the declared name. Both are written by the depositing agent: a merge gesture deposited with `copy` = the main repository (it exists, so `facts()` reads it) and no `chantier` has no marker and no declaration, hence no work item, hence is not gated. A session of work item A can also deposit a gesture for B's review: the gate, if keyed on one resolved name, checks the wrong work item.
- **Proof**: matrix rows 30, 31 test only an omitted declaration with a marker copy; no row covers a copy outside the marker directory deposited by a verified session, or a verified session of another work item. INV-ST39-4 ("a merge go is accepted only if all phases are validated") is then false for exactly the N-6 drift the rule exists for.

### [MAJOR] F-2 : Transitions are read-modify-write on one field, with two processes
- **Axis**: Cohérence, Cas d'erreur. **Source**: archi decision 1 (whole list in the `phases` field), 03_archi "Concurrency" (the lock covers creation, the role check and `end` only); `agents_session.rs` `lock`. **Tasks**: T-5.
- **Description**: `submit` runs in a session's tool-server process, `decide`, `reopen`, `amend` in the pilot's (`serve`) process. Each reads `phases` and `history`, computes, writes the whole fields; the store merges per field, last writer wins. A `submit` and a `reopen` at the same moment lose one history entry or one state.
- **Proof**: INV-ST39-5 (history append-only) and INV-ST39-2 cannot hold under two concurrent transitions; PROP-ST39-1 is tested sequentially only.

### [MAJOR] F-3 : A failed launch leaves a work item record
- **Axis**: Edge cases, Régressions. **Source**: RG-ST39-1.4 (creation in `reserve`, before the cap check); `agents_session.rs` `undo` (deletes the session record only). **Tasks**: T-6.
- **Description**: `reserve` creates the chantier record; a later failure (`repo_not_trusted`, copy failure) leaves it with no session. A typo in a work item name, or any refused launch, leaves a record at `story` and a `created` history. Creation is open to every session, so the list of work items grows with junk.
- **Proof**: PROP-ST38a-3 ("a refused start leaves no record and no copy") is an existing guarantee this story would break; no matrix row.

### [MAJOR] F-4 : A final work item takes transitions
- **Axis**: Complétude. **Source**: RG-ST39-1.5 to 1.8, 2.3, 2.4 (no rule says what `submit`, `reopen`, `amend`, `decide` do once `end` is set). **Tasks**: T-1, T-5, T-7.
- **Description**: after `ended`, `outside_cycle` or `abandoned`, a `reopen` would put a phase back in progress while the cleanup already ran; an open decision item stays on the stack of an ended work item (the outside-the-cycle case ends with phases unvalidated, so its `to_validate` item is still open).
- **Proof**: matrix has no row after the end; INV-ST39-5 is silent; the stack keeps a decision nobody can answer usefully.

### [MAJOR] F-5 : The accord contradicts the hard refusals
- **Axis**: Cohérence. **Source**: RG-ST39-4.4 ("the accord covers … `session_live` … it stays kept"; also covers `shared`-less list), RG-ST39-4.7, INV-ST39-12. **Tasks**: T-2, T-7.
- **Description**: the accord list names `session_live` and then says it stays kept; `shared` is not placed anywhere, though INV-ST39-12 forbids returning a shared resource before every work item ended. A kind with no rule: kept in the question (row 45), but nothing says what `settle release` does with it.
- **Proof**: two readings of the same rule would give two skeletons; RG-28.3 is the blocking rule of the story.

### [MAJOR] F-6 : `show` is said to be open and cheap, but `ended` needs the forge
- **Axis**: Over/Under-engineering, Cas d'erreur. **Source**: RG-ST39-2.3 (`ended(c)` involves the review state), archi actions table (`show`/`list` open, rows documented for ST-52). **Tasks**: T-5, T-7.
- **Description**: if `show` computes `ended`, every ST-52 refresh calls the forge (quota, R-19 of the frame); if it does not, nothing says where the stored `end` and the alert come from.
- **Proof**: specs define `ended` as a derived property only; the store layout has `end` and `alert` fields without a writer other than `end`.

### [MINOR] F-7 : Limits of the copy rule are not written
- **Axis**: Edge cases. **Source**: RG-ST39-4.1 (c). **Tasks**: T-3.
- **Description**: a rebase-merge rewrites commits, so a clean copy is neither equal to nor an ancestor of the review head and lands in the question; the review head sha must exist in the local object database, true when the copy pushed it, false when a bot added a commit.

### [MINOR] F-8 : Path comparison and symbolic links
- **Axis**: Edge cases. **Source**: RG-ST39-3.1, `chantier_of_path`, `agents_session.rs` (`copy_path` joins the unresolved data dir; on macOS `/var` vs `/private/var`). **Tasks**: T-2.
- **Description**: a copy path given in canonical form does not match the stored form.

### [MINOR] F-9 : The pilot is gated too
- **Axis**: Cohérence. **Source**: RG-ST39-1.4 (pilot or session). **Description**: the pilot cannot start an ad-hoc session mid-cycle without amending; intended by RG-32.2 (a), but not offered as a decision.

## Axes without a flaw detected
- Complétude (rules to tasks): every RG-ST39 and INV/PROP has a task and a row in the plan's table.
- Over/Under-engineering (beyond F-6): one record, one port with three real kinds and a fake; no loop, no cache, no force removal.
- Régressions on gestures: `grant` and `take` keep their steps, one call is added after them; existing tests stay unchanged.

## Recommendation
Back to the Planner for F-1 to F-6 (specs, archi and plan amended together); F-7 to F-9 folded as notes.

---

## Iteration 2 (plan v2, specs v2): PASSES WITH RESERVATIONS

Changes checked against the documents:
- **F-1 closed**: RG-ST39-2.1 now ties a gesture to every work item it can be linked to (the verified depositor's, the copy marker's, the declared one) and the gate holds for all of those that have a record; matrix rows 69 and 70 added; INV-ST39-7 reworded. Residual (stated in the specs, not a flaw of the plan): a session whose token was removed from its environment deposits as unverified and can choose its `copy`; the threat model excludes a hostile session (frame PROP-53 retired), the gate is against drift, and the pilot still gives every go.
- **F-2 closed**: RG-ST39-1.11 serialises every transition under the lock; T-5 runs them there; row 76 (two processes).
- **F-3 closed**: T-6 deletes a record it created if the launch fails and no session references it; row 71.
- **F-4 closed**: RG-ST39-1.11 final rule, `chantier_ended` refusal, `end` closes the open decision item; rows 72 to 74.
- **F-5 closed**: RG-ST39-4.4 split into hard refusals (`changes`, `go_running`, `unreadable`, `session_live`, `shared`) and covered reasons (`not_proven`, `go_authorized`, `no_rule`); row 75.
- **F-6 closed**: `show` and `list` never call the forge; `end` is the only reader of the review and the only writer of `end` and `alert`.
- F-7 and F-8 folded (limits in RG-ST39-4.1, canonical comparison in T-2); F-9 noted in A-5.

### Reservations (minor, no iteration 3)
- **F-10 [MINOR]** The decision item of a phase can stay open for a work item whose cycle the pilot never touches again; no timeout is built (RG-28.7 dormancy is out of V1). Accepted.
- **F-11 [MINOR]** `end` holds the launch lock while it runs `docker down` and reads the forge; launches wait seconds. Ceiling named in the archi; per-work-item locks if it hurts.
- **F-12 [MINOR]** Phase names `da`, `code` and role words in the built-in cycle are a vocabulary this story invents; ST-38b formalises roles. A rename is a cycle-set away.

Verdict: the plan holds. Phase 6 (skeleton) waits for ST-42 to merge and for the answers to A-1 to A-4.
