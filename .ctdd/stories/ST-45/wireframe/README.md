# ST-45 wireframe: annotated desktop screenshots

**Legend, SIMULATED:** every action in the prototype is simulated; toasts and run outcomes carry a grey **SIMULATED** tag (hover it for the meaning). Nothing ran. In the real product each action shows pending / applied / error from the server, file edits carry a version check, and the Touch ID window and critical-target prompts are enforced by the server (ST-36 pilot route), not by the page.

Desktop only (1440x960), Light theme (other themes are a later story: contrast is not verified for them). Shot from the throwaway prototype with `./shoot.sh`; each number matches a magenta marker on the image. **Real** = read from `arbitre serve` today; **stub** = sample data, with the backend it needs.

Other deliverables: [jargon.md](jargon.md) (plain words, AC-9.3), [notifications.md](notifications.md) (what notifies, AC-8.1).

## Journey 1: open, see what needs me, understand, decide

### 01a-overview.png: the big picture
1. Four numbers across projects: waiting requests (and how many are high risk or by hand), sessions running out of the limit, pull requests for me, today's load against capacity. Each opens its screen. *Stub except the count of requests (real).*
2. My agent: the chat not tied to a project; it reads every project's knowledge and the global notes, cites them as cards, and can pass a message to a project's orchestrator. *Stub; needs a chat story and the cross-project read rule (RG-26.7, AC-10.5).*
3. Projects that need you now (something critical or high) come first as cards: orchestrator line, story progress, top 2 requests. The others fold into one line each under "Show all N projects" (built for ~10 projects). Counts: a red pill with a dot for critical + high, a grey one for the rest, full breakdown on hover. *Requests real; orchestrator and progress stub.*

### 01b-project-needs-you.png: a project's home
1. The orchestrator in one line (what it does now, its state); "Talk to it" unfolds its chat. *Stub; needs an orchestrator-per-project story.*
2. Sessions of the project: the orchestrator, then the sessions under it, then the ones started by hand; each state in words. *Stub; real source is `agents.session.list` (ST-38a).*
3. Needs you: the top 5 requests, most urgent first, above the fold; "See all N" opens the whole list with filters (critical or high, merges, by hand, choices, source changed), built for ~200 requests. Requests with sub-steps sit above it in "In progress for you". *Real (`agents.gesture.list/show`); risk and order derived client side.*
4. One request: title, origin (session or orchestrator), age, command, level in words with an icon. A request on a critical target says **Critical · Touch ID** on the row. Merges, high-risk and critical requests show **Review** (they open the panel); low-risk ones can be authorized from the row; by-hand, checklist and choice requests always open the panel (**Open**). A request whose source changed is struck through with **Re-check** (row 3). Rows are keyboard reachable (Tab, Enter).

### 01c-decide.png: the request panel
1. Project and level.
2. **Also requested on the same object**: another active request targets the same PR (here a Codex session asks to merge #212 after a rebase). Authorizing one marks the others out of date; the row in the list carries the same warning. *Needs: the server flags requests on the same object (PR, branch, deploy, migration); a pilot merge marks an agent merge request stale, and the reverse.*
3. Impact in two lines: what happens and its effect ("The agent merges PR #212 into main of acme/bulq-app").
4. The action bar, at the top and sticky: Authorize (short, stable label; **Authorize (Touch ID)** on a critical target), Refuse (optional reason), Answer, "Remind me" (moves it down my list; needs a small defer action), the Touch ID rule. *Real action exists (`agents.gesture.authorize`).*
5. What will happen in detail: the exact command, where, effect, the PR.
6. Why it asks, in the agent's words. *Stub text; needs a "why" field on the deposit.*
7. The session that asked, its last steps, "Enter the session", "Answer it". *Stub session data.*
8. What the project knows, folded to 2 titles ("Show the summaries"); hover or click opens a card. *Stub; needs gesture-to-note links (ST-41/42).*

## Journey 2: after the go, follow the run to its outcome

### 02a-critical-touch-id.png
1. Touch ID prompt, before the order is sent. The button on a critical target reads **Authorize (Touch ID)**; the open window chip says "critical still asks" (hover: which targets). The Touch ID window opens only through it (never one click on the chip). A critical target ("production", from Settings › Safety, `critical_targets`) shows **Critical · Touch ID on every go** on the row and the panel, and asks again on every go, even while the window is open. *Real backend: presence (ST-36, the proof is checked server side by the pilot route), `critical_targets` (ST-44).*

### 02b-unknown-outcome.png
1. The outcome after a go: running, then done, failed or **outcome unknown** (the executor lost contact). On unknown there is no retry (it could deploy twice): "Check live state" or "Ask the session to check". The row in the list is locked the same way: "Outcome unknown, do not retry", the cause and the time, and "Check live state" as its only action. *Real outcomes from the executor (ST-37); live-state check is new.*

## Journey 3: see what a session waits for, answer it

### 03a-session-waits.png: the Sessions panel
1. Filter by state: waiting for you, working, silent, idle or finished. Closed list of states: working, waiting for your permission, waiting for your answer, silent, idle, finished.
2. The session's state in words.
3. Its last steps, a message box and a terminal (both stubs; chat and terminal stories don't exist yet). Stop, clean, start a session. *Real source: `agents.session.list/stop/launch` (ST-38a).*

### 03b-answer-decision.png (the options sit under the question)
1. The action bar for a choice: "Choose an option below", or Refuse, or Answer with text.
2. The options in the body, each with its own Choose button. *Real: `agents.gesture.decide`.*
3. Why it asks.

## Journey 4: reorganize the day

### 04-reorganize-day.png
1. Planned load against capacity; capacity up or down; red when over, with **Push overflow to tomorrow (N)…**, which first shows what would move (04b) and waits for confirmation; "bring back" undoes it.
2. Tasks that slipped from yesterday: a banner, and a **Slipped from yesterday** badge on each, listed first until reordered. *Stub: needs the slipped-day logic (new).*
3. Quick filters: all, mine, from agents, critical or high.
4. The list in order: drag, or keyboard on the handle (Space, arrows); a line marks where capacity runs out. *Real reads (`plan.list`); reorder exists (`plan.move`).*
5. Day calendar: blue blocks are planned work (my tasks and agents' requests), not calendar events; drag blocks, drop tasks from the list; grey blocks come from my calendar (stub, after V1; none on a weekend); week view marked "after V1".

### 04b-push-overflow.png
1. The proposal before anything moves: tasks without a time on the calendar first, from the bottom of the list, until the day fits the capacity; **Move N** or Cancel.

## Journey 5: merge a pull request

### 05a-pr-merge.png: PR panel, window closed
1. Touch ID window chip: read-only status; opening it asks Touch ID.
2. What it decides: each decision with its risk and files (instead of the code). *Stub; needs the decision-diff story (US-16/17).*
3. Rules that must hold, ok or violated (a violated one blocks the merge).
4. Checks.
5. Merge state, exclusive: **Direct merge (by you)** or **Agent merge requested #id**, never both.
6. **Merge now**: pilot-only, one click while the Touch ID window is open; Touch ID once when closed (journey 2a prompt), never once per merge.
7. **Hand to an agent**: deposits one request in Needs you, authorized once; the state then switches to "Agent merge requested". *Needs: PR reading source, pilot merge route behind presence.*

### 05b-pr-window-open.png
1. Window open, time left, close button.
2. Merge is now one click, no Touch ID.

## Journey 6: review a plan before the build

### 05c-pr-agent-merge.png
1. A PR an agent already asked to merge: the state says **Agent merge requested #id**; Merge now and Hand to an agent are gone, only "Open the agent's request" remains.

### 06-plan-review.png
1. The story's 8 steps; "Architecture" is dashed: not required for this kind of code (Normal).
2. "Plan waiting for your review": tasks, effort, how it is delivered, what to watch.
3. **Approve: next step** lets the orchestrator start the next step right away; it runs no command itself, so no Touch ID. Or Request changes (a note to the orchestrator). The same review is a request in Needs you.
4. The planned tasks, grouped by the pull request they land in ("Planned PR 1 of 2: T-1 to T-2"), each with the status its agent sets. *Stub; needs a plan-status file written by the agent and a "waiting for plan review" state in the orchestrator.*

## Journey 7: states that are not "to do"

### 07a-stale-request.png
1. The obsolete command is greyed and struck: "Obsolete: its source changed, this command will not run".
2. The action bar: the reason (PR #207 merged by hand), then **Re-check** or **Dismiss**; no Authorize. *Real flag (`stale`, ST-34).*

### 07b-service-down.png
- The local service does not answer: banner, the list shows the last known state, actions wait. (Empty states: "Nothing waits for you in this project"; loading: grey placeholder rows.)

## Journey 8: note a friction while using it

### 08-capture-friction.png
1. Where I am, attached automatically (project, screen, open request or story).
2. One line, Enter to save (opened with the pen icon or the F key, ignored while typing in a field). An attached screenshot stays on this machine. The Inbox lists them for triage: make it a story, backlog, drop. *Stub; could ride on `arbitre.item.*`.*

## Journey 9: where a project stands

### 09-progress.png (real data for openarbitre)
1. What waits for me across the project's stories (here: ST-07 acceptance test).
2. Every story with its kind of code and its 8 steps (done, in progress, waiting for you, not started, skipped, not required). Read from this repository's story files and pull requests by `prototype/ctdd_snapshot.py`.

## Journey 10: a request with sub-steps

### 10a-subgestures-pinned.png
1. The top-bar pin: the open request with sub-steps and its progress ("3/6"); a click lists every pinned request and opens one. It stays until every sub-step is ticked or the request is closed.
2. "In progress for you": pinned at the top of the project's Needs you, above the ranked list, with its progress bar. *Stub; needs a checklist field on the deposit (agents can deposit one) and a tick action.*

### 10b-subgestures-panel.png
1. The sub-steps: each ticked by the pilot (kept across reloads, seen by the session that asked); "Add a sub-step" for the pilot; **Close** asks for confirmation while sub-steps are not ticked ("3 sub-steps not ticked. Close anyway?"); the last tick does not close it by itself, it turns the button into **Complete and close**. Ticks and added sub-steps are shared with the session that asked.

## Layout notes
- While a side panel is open, the sidebar folds to icons so the page behind keeps its width; button labels are short and stable ("Authorize merge", "Merge now", "Re-check", "Close").
- Story ids use the regular font (the mono zero read as an 8: "ST-07" looked like "ST-87"); the step columns carry their numbers 1 to 8.
