# ST-45 wireframe: annotated desktop screenshots

Desktop only (1440x960), Light theme (other themes are a later story: contrast is not verified for them). Shot from the throwaway prototype with `./shoot.sh`; each number matches a magenta marker on the image. **Real** = read from `arbitre serve` today; **stub** = sample data, with the backend it needs.

Other deliverables: [jargon.md](jargon.md) (plain words, AC-9.3), [notifications.md](notifications.md) (what notifies, AC-8.1).

## Journey 1: open, see what needs me, understand, decide

### 01a-overview.png: the big picture
1. Four numbers across projects: waiting requests (and how many are high risk or by hand), sessions running out of the limit, pull requests for me, today's load against capacity. Each opens its screen. *Stub except the count of requests (real).*
2. My agent: the chat not tied to a project; it reads every project's knowledge and the global notes, cites them as cards, and can pass a message to a project's orchestrator. *Stub; needs a chat story and the cross-project read rule (RG-26.7, AC-10.5).*
3. One card per project, ordered by its most urgent request: orchestrator line, story progress, top 2 requests. *Requests real; orchestrator and progress stub.*

### 01b-project-needs-you.png: a project's home
1. The orchestrator in one line (what it does now, its state); "Talk to it" unfolds its chat. *Stub; needs an orchestrator-per-project story.*
2. Sessions of the project: the orchestrator, then the sessions under it, then the ones started by hand; each state in words. *Stub; real source is `agents.session.list` (ST-38a).*
3. Needs you: the top 5 requests, most urgent first, above the fold. *Real (`agents.gesture.list/show`); risk and order derived client side.*
4. One request: title, origin (session or orchestrator), age, command, risk in words with an icon. Merges and high-risk requests show **Review** (they open the panel); low-risk ones can be authorized from the row. A request whose source changed is struck through with **Re-check** (row 3). Rows are keyboard reachable (Tab, Enter).

### 01c-decide.png: the request panel
1. Project and risk.
2. What will happen: the exact command, where, effect, the PR it touches.
3. Why it asks, in the agent's words. *Stub text; needs a "why" field on the deposit.*
4. The session that asked, its last steps, "Enter the session", "Answer it". *Stub session data.*
5. What the project knows about this (project and global notes); hover or click opens a card, not the page. *Stub; needs gesture-to-note links (ST-41/42).*
6. The go: on a merge an agent asked for, the button says what and into what ("Authorize: the agent merges #212 into main"). *Real action exists (`agents.gesture.authorize`).*
7. Refuse (with an optional reason) and Answer are separate, labelled actions; "Remind me" moves it down my list (needs a small defer action).

## Journey 2: after the go, follow the run to its outcome

### 02a-critical-touch-id.png
1. Touch ID prompt. The Touch ID window opens only through it (never one click on the chip). A critical target ("production", from Settings › Safety, `critical_targets`) asks again on every go, even while the window is open; the panel shows "Critical target: production". *Real backend: presence (ST-36), `critical_targets` (ST-44).*

### 02b-unknown-outcome.png
1. The outcome after a go: running, then done, failed or **outcome unknown** (the executor lost contact). On unknown there is no retry (it could deploy twice): "Check the live state" or "Ask the session to check". The row in the list shows the same state. *Real outcomes from the executor (ST-37); live-state check is new.*

## Journey 3: see what a session waits for, answer it

### 03a-session-waits.png: the Sessions panel
1. Filter by state: waiting for you, working, silent, idle or finished. Closed list of states: working, waiting for your permission, waiting for your answer, silent, idle, finished.
2. The session's state in words.
3. Its last steps, a message box and a terminal (both stubs; chat and terminal stories don't exist yet). Stop, clean, start a session. *Real source: `agents.session.list/stop/launch` (ST-38a).*

### 03b-answer-decision.png
1. Why it asks.
2. The session that asked. The choices are the buttons themselves ("Built-in, simple", "Hosted…"), plus Refuse and Answer with text. *Real: `agents.gesture.decide`.*

## Journey 4: reorganize the day

### 04-reorganize-day.png
1. Planned load against capacity; capacity up or down; red when over, with "move something to tomorrow".
2. Tasks that slipped from yesterday. *Stub: needs the slipped-day logic (new).*
3. The list in order: drag, or keyboard on the handle (Space, arrows); a line marks where capacity runs out. *Real reads (`plan.list`); reorder exists (`plan.move`).*
4. Day calendar: drag blocks, drop tasks from the list; grey blocks come from my calendar (stub, after V1); week view marked "after V1".

## Journey 5: merge a pull request

### 05a-pr-merge.png: PR panel, window closed
1. Touch ID window chip: read-only status; opening it asks Touch ID.
2. What it decides: each decision with its risk and files (instead of the code). *Stub; needs the decision-diff story (US-16/17).*
3. Rules that must hold, ok or violated (a violated one blocks the merge).
4. Checks.
5. **Merge into main myself**: pilot-only, one click while the Touch ID window is open; Touch ID once when closed (journey 2a prompt), never once per merge.
6. **Hand to an agent**: deposits one request in Needs you, authorized once (01c item 6). If an agent already asked to merge this PR, the panel links to that request instead of offering both. *Needs: PR reading source, pilot merge route behind presence.*

### 05b-pr-window-open.png
1. Window open, time left, close button.
2. Merge is now one click, no Touch ID.

## Journey 6: review a plan before the build

### 06-plan-review.png
1. The story's 8 steps; "Architecture" is dashed: not required for this kind of code (Normal).
2. "Plan waiting for your review": tasks, effort, how it is delivered, what to watch.
3. Approve (runs nothing, so no Touch ID) or Request changes (a note to the orchestrator). The same review is a request in Needs you.
4. The planned tasks, each with the status its agent sets. *Stub; needs a plan-status file written by the agent and a "waiting for plan review" state in the orchestrator.*

## Journey 7: states that are not "to do"

### 07a-stale-request.png
1. A request whose source changed (PR merged by hand): it cannot be authorized as is; "Ask the session to re-check" or "Dismiss". *Real flag (`stale`, ST-34).*

### 07b-service-down.png
- The local service does not answer: banner, the list shows the last known state, actions wait. (Empty states: "Nothing waits for you in this project"; loading: grey placeholder rows.)

## Journey 8: note a friction while using it

### 08-capture-friction.png
1. Where I am, attached automatically (project, screen, open request or story).
2. One line, Enter to save (opened with the pen icon or the F key). The Inbox lists them for triage: make it a story, backlog, drop. *Stub; could ride on `arbitre.item.*`.*

## Journey 9: where a project stands

### 09-progress.png (real data for openarbitre)
1. What waits for me across the project's stories (here: ST-07 acceptance test).
2. Every story with its kind of code and its 8 steps (done, in progress, waiting for you, not started, skipped, not required). Read from this repository's story files and pull requests by `prototype/ctdd_snapshot.py`.

## Journey 10: a request with sub-steps

### 10a-subgestures-pinned.png
1. The top-bar pin: the open request with sub-steps and its progress ("3/6"); a click lists every pinned request and opens one. It stays until every sub-step is ticked or the request is closed.
2. "In progress for you": pinned at the top of the project's Needs you, above the ranked list, with its progress bar. *Stub; needs a checklist field on the deposit (agents can deposit one) and a tick action.*

### 10b-subgestures-panel.png
1. The sub-steps: each ticked by the pilot (kept across reloads, seen by the session that asked); "Add a sub-step" for the pilot; "Close the request" says how many are not ticked.
