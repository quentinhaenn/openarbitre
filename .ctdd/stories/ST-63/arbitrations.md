# Arbitrations for Quentin: ST-63

The plan holds the recommended option of each entry; a different answer is cheap to apply before phase 6, except A-1, which changes the frozen contract.

## A-1 : What is an epic in the store?
- **Question**: the v4.3 plan says "an epic is a parent item grouping stories". `ItemType` is frozen and an item of a new type is a "work item" (`is_work`: type is not `knowledge`).
- **Options**: (a) a record `agents/epic/<name>` of the `agents` module, not an item: add-only amendment (three actions, four error ids, one record), no frozen type touched, no entry in the stack or the `blocks` graph; (b) a new `ItemType::Epic` with stories as children through `parent`: amends a frozen enum, an epic must then be excluded from `is_work`, `playable`, the plan stack and the ranking, and `parent` still carries neither milestone nor story order; (c) reuse a `pending_decision` item with a convention: pollutes the pilot's stack.
- **Recommendation**: (a). Same shape as the work item record, none of the ripple of (b). Cost: an epic cannot be blocked by or block an item, which nobody asked for.

## A-2 : How is a story linked to its epic and to its progress?
- **Question**: the epic must know its stories and each story's phases and tasks.
- **Options**: (a) the epic stores `ID=Title` per story; the work item of a story is the one named `lower(id)` (`ST-63` gives `st-63`), the story files are `.ctdd/stories/<id>/` of the epic's repository; nothing else is stored; (b) each story entry also stores an explicit work item name; (c) the work item stores its epic.
- **Recommendation**: (a). One key per story already exists in both places. Stories run by hand in this repository have no work item, so the story files path covers them with the same id. Cost: a work item named otherwise shows "no progress yet"; (b) can be added later, add-only.

## A-3 : Who may declare, re-declare and drop?
- **Question**: "no manual entry" means sessions declare. Trust of a declaration is the same as a deposit's `repo`.
- **Options**: (a) `open` is open to any caller and replaces the declaration (last wins), refused when the repository differs from the stored one; `drop` is `pilot_only`; the declared data is display only; (b) only a proven session (`verified`) may declare; (c) first declaration locked, only the pilot edits.
- **Recommendation**: (a). (b) would block sessions launched outside OpenArbitre (this repository's `claude --bg` epic sessions, the main use case); (c) is a manual entry in disguise.

## A-4 : Wait for ST-52's reader, or read the work item here?
- **Question**: PR 2 joins progress. ST-52 is being specified in parallel; the branch did not exist when this was written.
- **Options**: (a) wait: PR 1 and PR 3 can merge first (epics and stories shown, "no progress yet"), PR 2 follows ST-52; (b) read `agents.chantier.show` here for phases and add tasks and story files later: two readers to merge into ST-52's.
- **Recommendation**: (a). One reader, ST-52's; the first useful state (declared roadmap) ships anyway. Default if ST-52 slips beyond PR 3: ship without progress, no fallback reader.

## A-5 : Tell sessions to declare an epic in their launch message?
- **Question**: a session declares only if it knows it can. The tool description reaches any session that lists tools; a launch line like ST-42's `Capability::Memory` would live in `crates/agents/` (the launcher), which has one writer and is busy.
- **Options**: (a) not in this story: the orchestrator's prompt (the epic sessions launched with `claude --bg`) gets the exact `arbitre agents epic open ...` line from `docs/decisions/ST-63-epics.md`; a follow-up PR adds the launch line when `crates/agents/` is free; (b) add the line now and take the lock on `crates/agents/`.
- **Recommendation**: (a). The first users are epic sessions launched by hand, which read the decision file. Cost: sessions launched by OpenArbitre do not get the hint until the follow-up.

## A-6 : Where does the roadmap live in the interface?
- **Question**: journey 9 (progress) is the `progress` route, today a placeholder with the nav label "Progress".
- **Options**: (a) the `progress` route becomes the roadmap, page title "Roadmap", nav label unchanged; (b) a new `roadmap` route and nav entry beside Progress; (c) show epics on the project page and the overview as well.
- **Recommendation**: (a). No route or nav change, and ST-52's per-story progress will land on the same page. (c) is out of scope here, cheap as a follow-up once the read model exists.

## Answers
None yet. Defaults assumed: A-1 (a), A-2 (a), A-3 (a), A-4 (a), A-5 (a), A-6 (a).
