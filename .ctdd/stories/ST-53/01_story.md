# Requirements: ST-53, Pull requests for me (list and merge)

Sources: `.ctdd/cadre/04_plan.md` v4.3 (epic 4, row 8; v4.2 sheet of ST-53: "PRs assigned to the pilot read through `Forge` (ST-34), checks, the session holding the PR, a pilot-only merge route behind presence; the decision summary comes from lane D and lands second"); frames `05a-pr-merge`, `05b-pr-window-open`, `05c-pr-agent-merge` (`.ctdd/stories/ST-45/wireframe/`); the greyed part `prs` (`crates/web/ui/src/greyed.ts`); ST-36 (presence window, pilot route), ST-38a (sessions and their branch), ST-39 (work items and the enforced cycle). Code read at `368db29`. Written in English; phases 1 to 5 applied by hand (the skills returned instructions only; their formats were followed).

**This pass covers the list and the merge.** The decision summary of a pull request ("What it decides", "Rules that must hold" in the frames) is epic 3 and not built yet: it is a second slice, and this story only keeps a clean seam for it. "Hand to an agent" (frame 05c) belongs to ST-57 and stays greyed.

## Context

Pull requests that wait for the pilot are spread over GitHub, and the pilot cannot tell from OpenArbitre which ones are ready, which are held by a running agent session, or whether merging is safe. Today a merge is done by hand on GitHub, outside every rule the tool holds (presence, work item cycle). This story gives the pilot one screen: the pull requests for them, their checks, the session that holds each, and a merge that only the pilot can make, only while present, and only when the pull request is in the state the pilot saw.

## Target users

- **The pilot**: reads the list, decides, merges.
- **An agent session**: cannot merge through this route (pilot-only); it only appears on the screen as the holder of a pull request.

## User Stories

### US-1: See the pull requests for me
**As** the pilot, **I want** one list of the open pull requests that are for me, with their state, **so that** I know which ones need me without opening GitHub.

**Acceptance Criteria:**
- [ ] AC-1.1: The list shows every open pull request assigned to the pilot or waiting for their review (A-1), across repositories, with title, repository and number, author, size (lines added and removed), last update, and the reason it is for me (assigned, review requested, both).
- [ ] AC-1.2: Each row shows the checks as one of: pass, fail, running, none; the detail view names each check with its own state.
- [ ] AC-1.3: Each row shows whether it can be merged now, and if not the first reason in plain words (draft, conflict, checks failing, checks running, no checks, blocked by the repository's rules, behind its base, state unknown yet).
- [ ] AC-1.4: The screen always says which GitHub account it reads and merges as, so the pilot sees whose account acts.
- [ ] AC-1.5: When more pull requests exist than the screen reads, it says so ("more than 50"); it never pretends to be complete.
- [ ] AC-1.6: When GitHub cannot be reached, the screen says so and keeps the last list it had, marked as old, never as current.

**Cases:**
- Nominal: three pull requests assigned, one draft: three rows, the draft says "draft".
- Edge: one pull request is both assigned and review-requested: one row, both reasons.
- Edge: no pull request for the pilot: an explicit empty state, not a blank screen.

### US-2: See which session holds a pull request
**As** the pilot, **I want** each pull request to name the agent session that works on it, **so that** I do not merge a branch an agent is still changing.

**Acceptance Criteria:**
- [ ] AC-2.1: A pull request whose branch is the branch of a session launched by OpenArbitre names that session, its work item and its state (working, waiting for you, stopped).
- [ ] AC-2.2: A pull request from a fork never names a session, even if its branch has the same name as one.
- [ ] AC-2.3: A pull request with no such session says "No session".
- [ ] AC-2.4: Merging a pull request whose session is still working asks one extra confirmation that names the session.

### US-3: Merge now, only me, only while present
**As** the pilot, **I want** to merge a pull request in one click while my presence window is open, **so that** merging is fast for me and impossible for anyone else.

**Acceptance Criteria:**
- [ ] AC-3.1: Merging runs only from the interface, only for the pilot, only while the presence window is open. A session, the command line and the agent tools cannot merge through OpenArbitre.
- [ ] AC-3.2: With the window closed, the click opens the Touch ID prompt first, then merges (frame 05a); with it open, no touch is asked (frame 05b).
- [ ] AC-3.3: The merge is made on the state the pilot saw: if the pull request changed since (new commit), nothing is merged and the screen says it changed.
- [ ] AC-3.4: A pull request that is draft, in conflict, with checks failing, running or absent, blocked by the repository's rules, behind its base, or no longer open is refused with the reason, and nothing is merged. The tool never bypasses a repository's protection.
- [ ] AC-3.5: The pull request is merged with a merge commit, never squashed (A-2), with a commit title and message the pilot sees and can edit before confirming; the message is never taken silently from the pull request's description.
- [ ] AC-3.6: After a merge, the screen shows it merged, and OpenArbitre keeps a record of it (what, when, which commit).
- [ ] AC-3.7: If the answer to the merge is lost (timeout), the screen does not claim success or failure: it reads the pull request again and says what it finds, or says it cannot tell.

**Cases:**
- Nominal: window open, checks pass, clean: merged, row leaves the open list, record kept.
- Edge: two clicks in a row: one merge, the second says "already merged".
- Edge: the pilot's screen locks during the merge: the merge that was already sent stands; no new merge starts without presence.
- Edge: the repository forbids squash: refused with GitHub's reason.
- Error: GitHub unreachable at merge: refused, nothing merged, the pilot can retry.

### US-6: The frames are the target (ST-45, 05a to 05c)
**As** the pilot, **I want** the screen to behave as the frozen frames show, **so that** what was agreed is what I get.

**Acceptance Criteria (each is a behaviour of a frame):**
- [ ] AC-6.1 (05a): the list has the columns pull request (title, `owner/repo #n`, lines added and removed), project, session, checks; the header reads "Pull requests for you" with the sentence about reviewer or assignee and one-click merging while present.
- [ ] AC-6.2 (05a): the project of a row is the project of its holder session, else of a request that cites the pull request, else none.
- [ ] AC-6.3 (05a): the panel shows repository, `#n`, lines, the reason it is for me ("Review requested", "Assigned"), "Worked on by the session X" and when it was updated.
- [ ] AC-6.4 (05a): the panel has the sections "What it decides" and "Rules that must hold" (not available yet, AC-4.1), "Checks" with each check's name and state, and "Merge state".
- [ ] AC-6.5 (05a, 05c): the merge state is exclusive: "Direct merge (by you)", or "Agent merge requested #id" when a request of scope merge citing this pull request is active; in the second case Merge now and Hand to an agent are gone and only "Open the agent's request" and GitHub remain.
- [ ] AC-6.6 (05a): buttons Merge now, Hand to an agent (not available yet), GitHub. The sentence under them says "Touch ID once, then the window stays open" when the window is closed and "No Touch ID needed (window open)" when it is open (05b).
- [ ] AC-6.7 (05a): Merge now is one click while the window is open and asks Touch ID once when closed, never once per merge.
- [ ] AC-6.8 (05a): the sidebar entry Pull requests is a real screen, not greyed.

### US-5: One GitHub account per environment
**As** the pilot, **I want** the list and the merge to run as the GitHub account of the environment (employer or personal) I am looking at, **so that** the two never mix.

**Acceptance Criteria:**
- [ ] AC-5.1: The screen shows one list per environment, each labelled "Reading as <login>".
- [ ] AC-5.2: The pilot sets the login of an environment from the interface, behind the presence window. Nothing else (a session, the command line) can set it.
- [ ] AC-5.3: An environment with no login set shows nothing from GitHub and says so; it never falls back to the account the machine happens to be signed in as.
- [ ] AC-5.4: A login that is not signed in on the machine is reported by name; nothing is read or merged.
- [ ] AC-5.5: A merge uses the account of the list it was started from.

### US-4: A seam for the decision summary
**As** the team, **we want** the pull request panel to leave room for "What it decides" and "Rules that must hold", **so that** epic 3's summary lands without reworking this screen.

**Acceptance Criteria:**
- [ ] AC-4.1: The panel shows those two sections as not yet available (greyed, naming the story), keyed on the pull request's repository, number and head commit.
- [ ] AC-4.2: When the decision summary exists and its verdict is fail, the merge is refused and the violated rules are listed (frame 05a, "a violated rule blocks the merge"). When the summary is not available yet, the merge is not blocked and the screen says "decision check not available yet". When it exists but cannot be read, the merge is refused (nothing is assumed).
- [ ] AC-4.3: The pilot can always derogate: after a fail verdict (or a summary that cannot be read) the panel offers "Merge anyway", which needs a written reason (an empty or blank reason is refused), runs only for the pilot behind the presence window, is recorded by OpenArbitre with the reason and the violated rules, and is visible on the pull request itself, in the merge commit message (A-10).

## Global rules

- Only the pilot merges; every merge needs the presence window; nothing in the merge route can be reached by a session.
- The screen shows facts read from GitHub at the time stated; it never shows a guess as a fact.
- Text coming from a pull request (title, author, check names) is data: shown as text, never interpreted.

## Out of scope

Left out of the frames on purpose (reasons in `arbitrations.md`, A-9):
- "Hand to an agent" (frame 05a, 05c): it deposits a request in Needs you and is bound to the exclusion rules of ST-57; shown disabled with the story named.
- (Moved in scope on 2026-12-07: the verdict check, AC-4.2.) The decision count in a row and the content of "What it decides" / "Rules that must hold", and "a violated rule blocks the merge" (README 05a item 3): epic 3's summary; this story only keeps the seam (AC-4.1).
- The "pull requests for me" number on the overview (frame 01a): it would read GitHub on every overview open; stays greyed.
- The server side of "a pilot merge marks an agent merge request stale, and the reverse": ST-57.

- The decision summary, rules that must hold, per-decision verdicts (epic 3, second slice).
- "Hand to an agent" and the other active request on the same pull request (ST-57).
- Review actions (approve, request changes, comment), updating a branch that is behind, closing or reopening a pull request, creating one.
- Merge methods other than a merge commit; merging with administrator bypass (never).
- Pull requests of a repository the pilot's account cannot see; other forges than GitHub.
- Notifications when a pull request becomes mergeable.

## Assumptions

- Decided (A-1): "for me" = assigned to the pilot or review requested of them.
- Decided (Quentin, 2026-12-07): merge commit only (A-2); one GitHub account per environment, employer or personal, never the ambient account (A-5).
- Decided (A-10, Quentin, 2026-12-07): a fail verdict of the decision summary refuses the merge server-side; the pilot may derogate with "Merge anyway" and a written reason, traced (journal and merge commit message).
- Decided (A-3, A-4): merging with checks running or absent is refused; an unvalidated work item phase is warned, not blocking.

## Open questions

See `arbitrations.md` (A-1 to A-6).

## Tasks

See `04_plan.md`.
