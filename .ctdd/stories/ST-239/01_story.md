# ST-239 - Every phase is approved on the page, after its evidence was shown

Full cycle since the engine part joined, size M; interface in zone Gen, `crates/diff` and `crates/cli/src/wiring/repo.rs` in zone Full. Pilot, 2026-12-22: "No acceptance without evidence that can be consulted and was actually consulted", then GO on the evidence rule and on Approve / Request changes for every phase that waits, then yes to the read-only extension of `repo.files`: "The comparison must be on the two exact commits concerned, and also cover creations, deletions and renames. An incomplete read forbids the approval."

Who may approve does not move: `agents.chantier.decide` stays pilot only, behind presence, bound to `rev` and `digest`. The page uses the verbs the engine already serves (`docs/contract/ST-217.md`, `VerbRow`). The one contract change is `docs/contract/ST-239.md`.

## Found in the code
- The Story page offered its buttons for the `sheet` phase only (`waiting` is `plan` or empty). `da`, `skeleton`, `code` and `review` wait for the pilot in both built-in cycles, and nothing in the interface could approve them.
- `decideInput` sent `project` only with a note: Approve never named it, and "Allow one more round" dropped it. Two projects holding the name gave `name_ambiguous`.
- The page never sent `cycle`, so a sheet approved there always confirmed the Full cycle.
- With no pull request, no read listed the files changed between two commits. `repo::changed_between` gives names only: no kind, no rename, and a path that is not UTF-8 is altered.
- The sheet was on the page, folded, and need not be opened. Its text and the `digest` sent came from two separate reads.

## Rules
- **R-1 where** The page offers Approve and Request changes on any phase of a store work item that `agents.chantier.show` says is `to_validate`, when the engine serves `validate` and `resume`. "Allow one more round" is the served `resume_extend_cap`.
- **R-2 evidence per phase** Each part must have been opened on this page, with its content, before Approve.

| Phase | Evidence |
|---|---|
| `sheet` | the sheet, folded until opened; the plan (tasks, effort, delivery, watch) is always in view |
| `da` | the devil's advocate's document |
| `skeleton` | the change (R-12), files that tag a rule first; what Anvil checked |
| `code` | the change (R-12); the tasks; what Anvil checked, and that it ran no test |
| `review` | the review document |
| a phase of a custom cycle | the change (R-12) |
| `sheet`, `da`, `review`, when they carry commits | the change (R-12) as well |

- **R-3 nothing to read** No document, an unreadable one, no commit, an incomplete list of changes, a changed file that cannot be read, or the `repo` module off (it is by default): Approve is locked and says why. Reading is said while it lasts. A file that is not text, or too large, is named as not shown and does not lock.
- **R-4 what was shown is what is approved** A new hand-over (`rev`, `digest`) folds everything again. At the click a document is read once more; if its text is not the one shown, or cannot be read, nothing is sent. The engine refuses a `rev` or `digest` that moved.
- **R-5** The reason is beside the button, with a button that opens the next part to read and moves the focus to it.
- **R-6** Request changes never waits for evidence, and keeps the note typed when the hand-over changes.
- **R-7 identity** (it wins over R-6: a work item whose repository belongs to no project says so, and both buttons are off) A decision always carries project, work item and `rev`, and an approval its `digest`. A missing one is said and nothing is sent. The page shows the project, the revision and the commit beside the buttons.
- **R-8 homonyms** Links to a work item carry its project. A name held by two projects with no project in the address gives a choice, never a guess.
- **R-9 cycle** Approving the sheet needs an explicit choice, Full or Light, with nothing preselected; the size may be given. What Anvil proposes is said beside it, with its reasons. Light against the proposal says what it lightens.
- **R-10 the whole change** `repo.files` with `since` lists every path that differs between the two exact commits, with its kind, or refuses. It never returns a shortened list.
- **R-11 the module is proposed, never switched** (pilot, 2026-12-22: "propose explicitly the activation of the `repo` module when it is needed, without automatic activation"). Off, a hand-over that carries commits keeps Approve locked, says why, and offers "Turn on repository reading" beside it: `anvil.module.switch` behind the presence window. Only that click switches it, never Approve nor opening the page; the change is then read again and still has to be opened. Request changes stays available. A hand-over with no commit to show offers nothing.
- **R-12 one base for every phase** (after the devil's advocate, 2026-12-22). The change shown goes from the last commit the pilot approved (the last `submitted` entry of a phase before its `validated` entry `by: pilot`) to the head handed over. A phase validated automatically, or sent back, is no base. An approved commit stays the base when its phase is reopened later: the pilot saw it, and what came after is shown. Before any approval, the base is where the session of the first hand-over started. It is shown for every phase whose head differs from that base, `sheet`, `da` and `review` included: Light commits its red tests with the sheet, and work refused then carried back to an earlier phase stays in the copy. No base known: Approve is locked.
- **R-13 nothing changed is said, not locked.** Same commit, or a complete list with no row: a scaffold or a build shows "No file differs", which is opened like any evidence. Before: locked, with the command line as the only way out.

## Does the engine have to hold the evidence rule too?
No. The engine cannot know what a screen showed; what it can hold, it already does (`rev` and `digest` required, ST-208 RG-208-8).

## Other places that accept without evidence (listed for the pilot, unchanged here)

| Where | Today | Recommendation |
|---|---|---|
| Settings, role cards: one Accept for all the cards of a project | the tools and actions of each role are listed above it | Keep one Accept, show what changed since the last acceptance, and lock it while a card cannot be read. A card says what an agent may do: worth a story. |
| Project setup: "Validate n ticked" | every item is on screen, ticked and editable one by one | Leave: the item is its own evidence. |
| Inbox: Accept, Accept ticked, Accept all | the proposal is on its row | Leave: sorting of notes, reversible. |

## Tasks
- T-1: sheet, red tests (`approval.test.ts`, `pilotWrites.test.ts`, `render/approval.mjs`).
- T-2: `approval.ts` (R-1 to R-4, R-8), `sendVerb` identity and page send (R-7, R-9); `decideInput` and `store.decide` go.
- T-3: `screens/Approval.tsx`, `Story.tsx`, links (R-1 to R-9). Reuse `itemVerbs`, `sendVerb`, `toDocs`, `docHeading`, `warningWord`, `useReads`, `runInWindow`.
- T-5: `repo.files` with `since` (R-10): `reads::changes` in `crates/diff`, `wiring/repo.rs`. Reuse `resolve_commit`, `read_run_capped`, `MAX_LIST`, `MAX_LS_BYTES`.
- T-4: `render/approval-live.mjs`: Full and Light cycles on a real server and a throwaway store, with a fake `claude`.
