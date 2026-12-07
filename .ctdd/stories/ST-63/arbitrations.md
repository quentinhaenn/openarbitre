# Arbitrations for Quentin: ST-63

The plan holds the recommended option of each entry; a different answer is cheap to apply before phase 6, except A-1, which changes the frozen contract. A-7 and A-8 were added by the devil's advocate (`05_da_review.md`). A-1 is kept: checked against `item.rs:278` (`is_work`) and the `edge_invalid` rule, an epic item would enter the stack and the `blocks` graph.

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

## A-4 : Wait for ST-52, or read the work item here?
- **Question**: PR 2 joins progress. ST-52 is now specified (`st-52/story`): open read `agents.progress.list`, rows per story, store rows win.
- **Options**: (a) consume ST-52's core once per `list` (PR 2 after ST-52's server PR), the epics section lives on ST-52's Progress page (PR 3 after ST-52's UI PR); PR 1 ships alone if ST-52 is late; (b) read `agents.chantier.show` here: a second reader to merge into ST-52's.
- **Recommendation**: (a). One reader, one page, one story row. Cost: PR 2 and 3 are blocked on ST-52; no fallback screen.

## A-5 : Tell sessions to declare an epic in their launch message?
- **Question**: a session declares only if it knows it can. The tool description reaches any session that lists tools; a launch line like ST-42's `Capability::Memory` would live in `crates/agents/` (the launcher), which has one writer and is busy.
- **Options**: (a) not in this story: the orchestrator's prompt (the epic sessions launched with `claude --bg`) gets the exact `arbitre agents epic open ...` line from `docs/decisions/ST-63-epics.md`; a follow-up PR adds the launch line when `crates/agents/` is free; (b) add the line now and take the lock on `crates/agents/`.
- **Recommendation**: (a). The first users are epic sessions launched by hand, which read the decision file. Cost: sessions launched by OpenArbitre do not get the hint until the follow-up.

## A-6 : Where does the roadmap live in the interface?
- **Question**: journey 9 (progress) is the `progress` route, and ST-52 builds `screens/Progress.tsx` there too.
- **Options**: (a) one page, ST-52's Progress page, titled "Progress": epics grouped by project on top, the stories no epic carries below it (no story twice), ST-52's story row reused; (a') same, page renamed "Roadmap" (touches ST-52's title and nav); (b) a new `roadmap` route and nav entry beside Progress; (c) show epics on the project page and the overview as well.
- **Recommendation**: (a). No route, nav or title change; one screen for epic and story progress. (c) is out of scope here, cheap as a follow-up once the read model exists.

## A-7 : How do in-flight stories show their phases?
- **Question**: ST-52 reads `<repo>/.ctdd/stories/*/state.json` of the repos it is given. An epic session's stories run in their own worktrees (`.claude/worktrees/...`), and their `state.json` is on the story branch until its PR merges. The declared repo (the checkout) does not hold them, so a hand-run story shows "no progress yet" for most of its life; a story launched through OpenArbitre is fine (work item and its copies).
- **Options**: (a) accept it: progress of hand-run stories appears when their files land; (b) ST-52's repo reader also scans `<repo>/.claude/worktrees/*/.ctdd/stories/*/state.json` with its latest-mtime rule (a change in ST-52, one more directory listing; ties this to Claude Code's worktree layout); (c) the epic declares several paths (main checkout and worktrees), repeatable `repo`, re-declared as worktrees appear: heavy for the session, and project grouping must pick one.
- **Recommendation**: (b), as a finding sent to ST-52. Default in this story: (a) with the limit written (AC-2.2, archi ceilings); nothing here changes if (b) lands.

## A-8 : Is the epic drop reachable, and how?
- **Question**: `pilot_only` actions are absent from the CLI (`cli/mod.rs:20`) and the tool server, so the draft's "reachable by CLI" was false; with no button, `drop` was dead code, yet a wrong repo can only be corrected by dropping (`epic_repo_mismatch`).
- **Options**: (a) a "Drop this epic" button with confirmation on the epic card (the one pilot gesture of US-4); (b) no drop action, and a re-declaration with another repository replaces the epic (the mismatch refusal is removed: any session can then take any epic by name); (c) drop through the CLI by making it not `pilot_only` (any session could then drop epics).
- **Recommendation**: (a). Small UI (one button, one test), keeps the mismatch guard, keeps drop out of sessions' hands.

## Answers
- **A-1: answered 2026-12-07 by Quentin, option (a), confirmed.** An epic is a record that groups work to do, not a task itself (unlike gestures and sub-gestures). The specs stay on the record design (`agents/epic/<name>`).
- Defaults still assumed: A-2 (a), A-3 (a), A-4 (a), A-5 (a), A-6 (a), A-8 (a).
- **A-7: answered 2026-12-07 by Quentin, option (b), "do it now".** ST-52's reader also scans `<repo>/.claude/worktrees/*`, so a story in progress in an epic session shows its phases and task status live in the roadmap. Implemented in ST-52, not in ST-63.
