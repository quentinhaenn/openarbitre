# Arbitrations for Quentin: ST-49 (phases 1 to 5 done, implementation waits for ST-42 PR 3)

The plan holds the recommended option of each entry; a different answer is cheap to apply before phase 6.

## A-1 : Is the project stored on requests, sessions and items, or derived at reading?
- **Question**: the frame row says gestures, sessions, work items and knowledge "carry" the project. Knowledge already does (scope). For the rest, a module cannot read `arbitre/project` (modules depend on the foundation only), and requests name their repository only as free text.
- **Options**: (a) derive at reading in the foundation (`arbitre.project.list`): nothing stored, a repository move moves its open requests and sessions, no frozen type touched; (b) store a `project` field at deposit and launch: needs a repository-to-project port in `arbitre-core` (foundation amendment of a frozen contract) or a resolver injected into the agents module, goes stale on a move, and leaves everything created before the story without a project unless migrated.
- **Recommendation**: (a). Same rule as ST-42 D-5 (live bind). What it gives up: the history of "which project was this request in when asked" (no story needs it; ST-54 stores its own context text at capture) and a project on a plan item with no request or session behind it (out of scope, A-7).

## A-2 : Where does the new reading live?
- **Question**: `arbitre.memory.project.list` and `.set` exist.
- **Options**: (a) a new reserved word `project` with one read action `arbitre.project.list`; `memory project set` stays the way to declare; (b) extend `arbitre.memory.project.list` with the counts; (c) move `project set` under the new word as well.
- **Recommendation**: (a). The project is no longer a memory-only notion, and ST-50 will add `arbitre.project.*` actions; (b) puts requests and sessions under the memory namespace; (c) is churn on ST-41 code, tests and the interface for no behaviour. The word is a foundation amendment by addition.

## A-3 : A request from an agent OpenArbitre did not launch: grouped or "no project"?
- **Question**: its project can only come from what the depositor wrote (a session id it claims, or a `repo` text). Anyone can write anything.
- **Options**: (a) group it from what it declares, marked `declared` ("placed by what the agent said"); (b) put every unproven request under "no project".
- **Recommendation**: (a). (b) hides most requests today (sessions are not all launched by OpenArbitre, and every report point is unproven). The grouping decides only where a request is listed; nothing authorizes from it (INV-ST49-4).

## A-4 : Does ST-49 include the React screens?
- **Question**: ST-49 is lane F (server) and "makes the project parts of ST-46 real"; `crates/web` belongs to lane U.
- **Options**: (a) one story, two PRs: server first, then the interface (project home, menu counts, overview cards, filters on Needs and Sessions); (b) server only, the interface as a small lane U story afterwards.
- **Recommendation**: (a). The screens are about 90 min and the only proof that the notion is useful; (b) leaves ST-46's greyed parts greyed after the server exists. PR 2 is separate so it can be reviewed apart.

## A-5 : Count critical requests in this story?
- **Question**: "projects that need you now" in frame 01a ranks by critical or high; the server states critical (ST-44) but not high.
- **Options**: (a) ship `waiting` and `critical` per project; a project "needs you now" when `critical > 0`; (b) ship `waiting` only and leave urgency to a later risk story.
- **Recommendation**: (a), reusing the computation of `gesture show` through one shared helper; if sharing it is not one small change, fall back to (b) in the same PR (task T-2 risk). "High" stays greyed.

## A-6 : Start order with ST-42
- **Question**: T-3 reuses ST-42 PR 3 pieces (`proven`, `same_dir`); ST-42 is in implementation (PR 1 merged, PR 2 in review).
- **Options**: (a) write phases 1 to 5 now, implement after ST-42 PR 3 merges (T-1 and T-2 may start earlier); (b) implement now with a local copy of the identity function and merge later.
- **Recommendation**: (a). A second implementation of "same repository" is exactly the defect ST-42 F-4 fixed; the lane order of the frame (ST-42 then ST-49) already says so.

## A-7 : A work item with no request or session behind it
- **Question**: a task the pilot adds in the plan has no repository, so no project.
- **Options**: (a) it stays "no project" for now; ST-54 and later stories add an explicit project where their capture knows it; (b) add an optional `project` field to the plan item now.
- **Recommendation**: (a). (b) amends the item contract for a case no screen needs yet; the project home lists requests and sessions, as the frames show.

## A-8 : Project removal, rename and the disjointness check
- **Question**: `memory project set` replaces a project but nothing removes or renames one, and it checks disjointness by exact text (`/w/a` and `/w/a/` can sit in two projects; this story then shows the repository as "no project" rather than guess).
- **Options**: (a) out of scope; the ambiguity is handled by the reader; a follow-up small story makes `project set` compare canonical paths and adds remove; (b) do both here.
- **Recommendation**: (a). Both change ST-41 code that ST-42 PR 3 is also editing; keep this story read-only.

## Minor points (grouped, defaults taken)
- Project order is by name, requests and sessions by id; the order the pilot sees comes from `plan.list` (unchanged).
- "No project" is shown only when it has something; the interface labels it "No project".
- A project "needs you now" when `critical > 0` (A-5); the cards' orchestrator line, story progress and "my agent" stay greyed with ST-50, ST-52, ST-55.
- ST-54 and ST-55 need nothing from this story beyond the project names and a membership code that treats "no project" as a normal bucket (archi decision 8).

## Quentin's answers (2026-12-06)

- **A-1 to A-8**: all accepted as recommended. Minor points: defaults accepted.

## A-9 : Reports from agents in the project counts (found in PR 2, default taken)
- **Question**: `arbitre.project.list` counts every request that waits for the pilot, including a `blocking` report point of a session; the interface lists only authorize, by-hand and decision requests (`toCard`), so a project can read "3 waiting" with 2 rows, and "Needs you" never shows those points.
- **Options**: (a) keep: server counts what waits, the project home says how many rows are reports; (b) count only the forms the interface shows (a server rule shaped by the client); (c) show blocking reports in Needs you (a UI story: they are asks the pilot should see).
- **Recommendation**: (c) in a small lane U story; until then (a). Default taken: (a).
