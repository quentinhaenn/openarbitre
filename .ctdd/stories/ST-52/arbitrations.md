# Arbitrations for Quentin: ST-52

Defaults below are taken and the work continues; a different answer is cheap to apply.

## A-1 : Where do the tasks of a store story come from?
- **Question**: the ST-39 store keeps phases but no tasks; the agent writes `tasks` in `state.json` of its copy. PL-16 says "store for phases, `state.json` only for repositories it does not run".
- **Options**: (a) phases from the store, tasks from the copy's `state.json` (read-only, no change to `crates/agents/`); (b) add a `tasks` field to the work item record, written by a new action (touches `crates/agents/`, a new write path for agents).
- **Recommendation**: (a). Tasks are already where the agent writes them; (b) doubles the source of truth and needs the busy crate.

## A-2 : Can the pilot approve or request changes on a repo-only story?
- **Question**: a story known only by its `state.json` (this repository today) has no store record, so `decide` has nothing to answer.
- **Options**: (a) read-only, buttons absent, the screen says "answer in the orchestrator session"; (b) a new action writing `state.json` (a write into a branch, against "phases live in the store").
- **Recommendation**: (a).

## A-3 : Where does the note of "Request changes" go?
- **Question**: frame 06 says "Request changes (a note to the orchestrator)". `agents.chantier.decide` takes `chantier` and `option` only; a `ph-` decision item refuses `choose`; the history `Entry` has no note. No existing field carries it.
- **Options**: (a) no note in this story: "Request changes" = `decide resume`, the screen says the note is not sent; (b) a follow-up story adds an optional `note` to `decide`, stored add-only in the history entry (touches `crates/agents/`, `Entry` and its codec, when the crate is free); (c) send the note as a reply to the work item's session through the existing reply path (to be checked, the session may be stopped).
- **Recommendation**: (a) now, (b) as a small follow-up story; (c) is fragile.

- **Decided (Quentin, 2026-12-07): option (b) plus the relay of (c) through the ST-38b pushed reply (PR 3).** Detail of the two choices left to the implementer: A-9, A-10.

## A-4 : Which button sends the plan back, `resume` or `back-<phase>`?
- **Question**: "Request changes" on a plan that is `to_validate` can keep the plan current (`resume`, the planner reworks) or go back to the specs (`back-specs`).
- **Options**: (a) `resume` only; (b) also a menu of earlier steps.
- **Recommendation**: (a): the common case is a change of plan, and the pilot can use `reopen` from the CLI for the rest.

## A-5 : Grouping of tasks by pull request
- **Question**: frame 06 groups tasks as "Planned PR 1 of 2: T-1 to T-2"; the `tasks` map has no such key.
- **Options**: (a) optional `pr` (whole number) on each task, documented in AGENTS.md, written by the planner; (b) parse the plan file text.
- **Recommendation**: (a): parsing prose is brittle; tasks without `pr` fall in group 1.

## A-6 : Approve needs the presence window (Touch ID)
- **Answered 2026-12-07 by Quentin: option (a).** The presence window is kept, no go gesture; the buttons are disabled while it is closed.
- **Question**: the story said approve has "no presence window". The pilot route runs every pilot action through `gate::go`, which requires the open window (`crates/cli/src/serve/gate.rs`, `window`). `agents.chantier.decide` is pilot-only, so approving a plan from the screen needs the window; so does Request changes.
- **Options**: (a) keep it: the screen disables the buttons with "open the presence window" while it is closed (no go, no confirmation); (b) a second route or a non-pilot variant of `decide` without the window: changes the presence and authorization rules (frozen contract, full cycle, a story of its own).
- **Recommendation**: (a): a plan approval starts agent work, the window is the existing proof of presence, and the cost is one Touch ID the pilot already gives for every other answer.

## A-9 : Which session receives the note?
- **Question**: frame 06 says "a note to the orchestrator". A work item has sessions (planner, skeleton, ...); the project's orchestrator session is another one and no work item names it.
- **Options**: (a) the session that handed the plan over (the `submitted` entry of the phase): its role fits the phase after `resume`, it knows the plan; (b) the orchestrator session of the project (needs a lookup by repo, `orchestrates`; a work item without one has no reader).
- **Decided by Quentin, 2026-12-07: (b), the project's orchestrator, because the wireframe is the requirement.** Fallback to (a) when the project has no live orchestrator; the screen says so before and after sending. The project is derived in the screen and sent as `project` (the server cannot read the project list: archi 19). No session to reach is never a refusal: the note stays in the history.

## A-10 : A note with `validate` or `back-<phase>`: refused or ignored?
- **Question**: the screen sends a note only with Request changes (`resume`). An API caller may send one with another option.
- **Options**: (a) refuse `phase_invalid` field `note` (loud, nothing written); (b) ignore it (silent loss); (c) accept on `back-<phase>` and store it without a push (no reader).
- **Default taken (a)**, reversible by relaxing one condition in `decide_with`. A push after `back-<phase>` would fail on every tick (the submitter's role is not allowed in the earlier phase, `reserve_resume`).
