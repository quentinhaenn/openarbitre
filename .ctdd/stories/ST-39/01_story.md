# Requirements: ST-39, End of work item (enforced cycle and cleanup)

Sources: `.ctdd/cadre/04_plan.md` v4.1 § ST-39 and v4.2 ("What changes from v4.1 to v4.2", PL-16: ST-52 reads the phases stored here); `.ctdd/cadre/01_story.md` US-28 and US-32; frame `02_specs.md` SPEC-US-28 (RG-28.0 to 28.6) and SPEC-US-32 (RG-32.1 to 32.3, 32.5 to 32.7); `05b_da_specs_v4.md` (N-6, N-8, N-9, Q4 and Q2 of iteration 3); `.ctdd/stories/ST-38a/` (sessions, copies), `ST-37` (executor), `ST-44` (go). Code read at `ae8c29c`. Written in English. Phase 1 applied by hand: the `story-writer` skill returned instructions only; its rules were followed (business level, explicit out of scope, marked assumptions), in the ST-42 file layout. Another session is still changing `crates/agents/` and `crates/memory/` for ST-42: this story is specified now and implemented after it merges.

## Context

OpenArbitre launches agent sessions, each in its own working copy, grouped under a "work item" (chantier). Two things are still missing. First, nothing makes a work item follow the C-TDD cycle: an agent can launch a coder before the plan was validated, and a merge can be authorised while the review was never done. Second, nothing cleans up: every session leaves a working copy, a stopped session and sometimes Docker containers, the disk fills, and the pilot cannot tell what is safe to delete. This story makes the cycle a rule the tool holds (phases stored in OpenArbitre, validated by the pilot, merge refused until all are validated) and gives every work item an inventory and an end: what is proven recoverable is returned by itself, the rest comes to the pilot as one question, and unsaved work is never returned.

## Target users

- **The pilot**: validates phases, sends a work item back to an earlier phase, amends the remaining phases, sees what a work item created and how much space it takes, answers the one cleanup question.
- **An agent session**: reads the phase it is in, hands its work over, and is refused a role outside the current phase or a merge before the cycle is complete.

## User Stories

### US-1 : Each work item follows its phases, stored in OpenArbitre
**As** the pilot, **I want** every work item to carry an ordered list of phases that agents cannot edit, **so that** the cycle is enforced by the tool and not by the agent's good will.

**Acceptance Criteria:**
- [ ] AC-1.1 : A work item gets its phase list when it is created, from the pilot's default cycle (settable per repository), else from the built-in cycle (need, specifications, plan, devil's advocate, code, review). The list is never read from a file of the work item's branch: editing such a file changes nothing.
- [ ] AC-1.2 : Creating a work item is open to any session; the list it receives is not. A new work item starts at its first phase, so a session cannot start by launching a coder on it.
- [ ] AC-1.3 : Each phase names the roles allowed to work in it and whether the pilot must validate it (yes by default). Its state is one of closed, in progress, to validate, validated; the current phase and the past states are shown.
- [ ] AC-1.4 : Launching a session whose role is not allowed in the current phase is refused with the phase and the allowed roles.

**Cases:**
- Nominal: a plan-writer is launched while "plan" is in progress: accepted; a coder is launched at the same moment: refused ("code" is closed).
- Edge: an agent commits a changed cycle file to its branch: the work item's phases do not change.

### US-2 : The pilot validates, sends back and amends phases
**As** the pilot, **I want** a finished phase to come to me as a decision (validate, resume, or send back to an earlier phase) and to amend the remaining phases, **so that** I keep control of the cycle without editing files.

**Acceptance Criteria:**
- [ ] AC-2.1 : A session of an allowed role hands its phase over; if the pilot must validate it, one decision reaches the pilot's stack (validate, resume, one option per earlier phase); otherwise the phase is validated and the next one opens.
- [ ] AC-2.2 : A phase opens only when the previous one is validated.
- [ ] AC-2.3 : Sending back to an earlier phase puts it in progress and closes every later phase (to be validated again); the history is kept.
- [ ] AC-2.4 : Amending replaces the phases that are not validated by a new list (first one in progress, the rest closed); validated phases and the history do not change. Only the pilot can amend or validate: no session can, and the action is absent from what sessions are offered. An empty list is refused while no phase is validated.
- [ ] AC-2.5 : Whenever a change leaves a phase unvalidated, any merge go already given for that work item is withdrawn.

**Cases:**
- Nominal: specs and plan validated, devil's advocate in progress; the pilot amends to "code, review": devil's advocate is gone, code is in progress, review closed.
- Edge: the review sends the work back to the specifications: specifications in progress, every later phase closed, history shows both moves.

### US-3 : A merge needs every phase validated
**As** the pilot, **I want** the go to merge to be refused until all phases are validated, **so that** a merge cannot jump the plan or the review.

**Acceptance Criteria:**
- [ ] AC-3.1 : A go on a gesture of scope merge is refused, naming the first unvalidated phase, while any phase of its work item is not validated; accepted when all are.
- [ ] AC-3.2 : A merge go cannot be obtained by leaving the work item out: the work item of a gesture is the one its working copy belongs to, not only the one the agent declares.
- [ ] AC-3.3 : A work item ends when all its phases are validated and its main review is merged (or it has none). A review merged outside the tool while a phase is unvalidated ends the work item "outside the cycle" with an alert "cycle bypassed".

**Cases:**
- Nominal: all validated, go accepted, review merged: work item ended.
- Edge: someone merges in the forge while "review" is in progress: ended outside the cycle, alert shown.

### US-4 : Everything a work item created is listed, with its space
**As** the pilot, **I want** to see for each work item the working copies, sessions and Docker Compose projects it created and the space they take, **so that** I know what the work costs me on disk.

**Acceptance Criteria:**
- [ ] AC-4.1 : A resource belongs to a work item only through a marker set when it was created (copy: its path under the work item's directory; session: its identity; Compose project: the name of its copy). Anything else is "outside any work item", listed apart, never returned by itself.
- [ ] AC-4.2 : The inventory per work item and its total space are shown; the space freed at the end is shown with the work item.
- [ ] AC-4.3 : A new kind of resource can be added without changing the rules that decide the end of a work item.

**Cases:**
- Nominal: two copies, their two sessions and one Compose project: 5 resources, "6 GB".
- Edge: a Compose project launched from the copy under another name is outside any work item.

### US-5 : At the end, what is proven recoverable is returned, the rest is one question
**As** the pilot, **I want** the end of a work item to return by itself what is proven safe to return and to ask me once about the rest, **so that** the disk is freed without ever losing work.

**Acceptance Criteria:**
- [ ] AC-5.1 : A working copy is returned only when it has no uncommitted change, its review is merged according to the forge, and its head is the review's head or an ancestor of it (a squash merge and a deleted branch count). A stopped session is returned when its conversation is kept; a Compose project is returned by stopping and removing its containers and networks, never its volumes or images.
- [ ] AC-5.2 : Whatever is not proven is never returned by itself and comes to the pilot as one grouped question listing each resource with the reason. A kind without a rule is never returned by itself. A copy used by a go not yet run is kept; a copy whose go is running is never returned, whatever the answer.
- [ ] AC-5.3 : The state is read again at the moment of returning each resource, not at the moment the end was decided.
- [ ] AC-5.4 : A resource shared by two work items is returned only after both have ended or been abandoned.
- [ ] AC-5.5 : Unsaved work is never returned: a copy with changes is kept even if the pilot says "return everything".

**Cases:**
- Nominal: squash-merged review, branch deleted by the forge, clean copy at the review's head: returned, "6 GB freed".
- Edge: one local commit not pushed: in the question. A new kind with no rule: in the question. Pushed between the end and the return: judged at the return.

## Business rules

- Phases, their states and the history live in OpenArbitre only; the pilot alone sets or changes them.
- "Recoverable" is a proof, never a guess: when a fact cannot be read (forge, repository, Docker), the resource is kept and the reason says so.
- Returning a resource is idempotent and one resource at a time; a failure on one never stops the others.

## Out of scope

- Time and cost measures per phase (RG-32.4), dormant work items and their reopening (RG-28.7), forced removal of a copy with changes, Docker images, volumes and caches as kinds (after V1; they will be new kinds).
- The progress view of the cycle (ST-52 reads what is stored here) and the screens for phase decisions (interface stories); here, the actions the screens will call.
- Reading `state.json` of a repository (ST-52, for work not launched by OpenArbitre).
- Deleting local branches of squash-merged work (kept; a leftover branch costs nothing).
- Starting the end automatically from the refresh loop (arbitration A-3).

## Assumptions

- [HYPOTHESE] A work item created before this story (sessions already launched, no stored phases) is not enforced and shown "no cycle"; only work items created from now on are.
- [HYPOTHESE] The main review of a work item is given once (by one of its sessions or the pilot); a session cannot change it afterwards.
- [HYPOTHESE] A stopped session counts as "conversation kept": the tool keeps the transcript until someone purges it, which OpenArbitre never does (A-1).
- [HYPOTHESE] A merge gesture has the scope `merge` (ST-33); other scopes are not gated (A-4).

## Open questions

All in `arbitrations.md`: A-1 (what "archived" means for a session), A-2 (removal of a copy with changes on the pilot's accord), A-3 (who starts the end), A-4 (which go is gated), A-5 (default cycle order and roles), A-6 (story size and PRs).
