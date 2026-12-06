# UX: ST-36, the stack, the gesture cards, the presence window and the go

Input: `01_story.md`. Taken as given: the ST-35 page (plain HTML, system font, `prefers-color-scheme`, no component library, connection state "live / reconnecting", banner for the catalogue's own message), the CLI words (`state`, `blocked`, `unverified depositor`). Native first: HTML `<dialog>` for confirmations, `<button>`, `<details>`, WebAuthn prompts drawn by the OS. No component library, no icons that carry meaning alone.

## 1. Context of use

| Who | Where | Attention | Frequency |
|---|---|---|---|
| Quentin | a pinned tab or Dock app next to the terminal and the editor | low: glance between two agent turns, then one decision | many glances a day, a few acts an hour |
| Quentin, when a gesture is risky (production, critical) | same tab | high, wants to read the command | a few times a week |

A go is a **sudo-like** gesture: the cost of a fingerprint must be paid once per sitting, not per click, and must reappear exactly where an error would hurt (critical target). The screen must never look "armed" by accident: whether the window is open is visible from across the room.

## 2. Journeys

**J1. Look.** Open the tab: stack, current gesture, pinned question. Nothing to do: close the tab. *No context switch.*

**J2. Open the window and give a go (non-critical).** Card shows "go" disabled-looking with "Presence window closed" → click **Open presence window** → Touch ID prompt → bar turns to "Window open, 14:52 left" → click **Go** → card says "Authorized". *Retained between steps: nothing (the card keeps the fingerprint).* One OS prompt, two clicks.

**J3. Go on production.** Click **Go** → a dialog (not a toast) shows object, scope "production", full command in a block, working copy, revision, branch line, and the field "Type the target name to confirm" (full-text confirmation) → **Authorize production** enabled only when the text equals → if the gesture changed less than 30 s ago: "Refused: changed 12 s ago, wait 18 s" on the dialog, with a live countdown. *No copy-paste from another window: the target name is on screen next to the field.*

**J4. Go on a critical target.** Same dialog as J3 (critical targets are production), then the OS prompt again (fingerprint bound to this gesture), labelled "Critical target: your fingerprint is asked for every go". Window stays open afterwards but is not used for the next critical go.

**J5. Answer a decision / by-hand gesture.** Decision card: question, one button per option (letters as in the deposit) → click → "Answered: b". By-hand: **Open the address** (new tab), steps listed, **Done** → "Done". Send back: **Send back…** opens a one-line note (200 characters counter), **Send to agent**.

**J6. It went wrong.** Refusal appears *on the card*, red-bordered **and** prefixed by the word "Refused:"; the card refreshes. Stale revision: "The working copy moved on since the deposit. The session must deposit again; then give a new go." (no button repairs it: the pilot cannot).

**J7. First launch.** Banner on the stack: "No authenticator enrolled. Enrol this Mac to give goes" → **Enrol** → Touch ID prompt → banner disappears. The stack is readable throughout.

## 3. Information hierarchy

Top to bottom, one column, 720 px max.

1. **Status bar** (always visible, sticky): left, presence: `Window closed` or `Window open, 14:52 left` with **Close** link; right, connection `live` / `reconnecting`. Open = filled bar with the word "open"; closed = outline bar with the word "closed". Words carry the meaning, fill is a bonus.
2. **Pinned question** (if any): a card, with "N more waiting".
3. **Current gesture** card, with "why this one".
4. **Rest of the stack**: compact rows (title, kind, status, due with the word "overdue"), click opens the card in place.
5. **Settings** link in the footer (not in the primary path).

### Gesture card (one anatomy, three kinds)

```
+----------------------------------------------------------------+
| Merge PR #33 of repo X                    [critical target]    |
| from session claude · unverified depositor · approval          |
| blocks 2 · blocked: no                                         |
|----------------------------------------------------------------|
| Authorize (kind)                                               |
|   command   gh pr merge 33 --squash                            |
|   scope     production     target  prod-eu                     |
|   copy      ~/work/x  rev 3fa9c1e  (a working branch revision) |
|   object    pull request #33 @ v7                              |
|   fingerprint  9c1d..e204                                      |
|----------------------------------------------------------------|
| [ Go ]  [ Send back... ]  [ Done ]                             |
+----------------------------------------------------------------+
```

- **Authorize kind**: facts block as above; actions **Go** (primary), **Withdraw go** (replaces Go once authorized), **Send back…**, **Done**.
- **By hand kind**: address (https link, "opens in a new tab"), numbered steps (2 to 4), category in words; actions **Done**, **Send back…**. No Go.
- **Decision kind**: question in a larger type, options as buttons "a. …", "b. …"; once answered: "Answered: b. …" and the buttons vanish. **Send back…** is secondary.
- **Blocked**: facts shown, actions replaced by the sentence "Blocked by: #12 'fix test', #15 (unknown: source unreachable)". An unknown blocker counts and is named as such.
- **Authorized**: line "Authorized at 14:03, fingerprint 9c1d..e204" and **Withdraw go**.
- **Stale**: line "Stale: working copy moved on (head changed). The session must deposit again." No Go.
- **Executing / outcome** (ST-37 writes them): one line when present, nothing otherwise. Never an empty placeholder.

Color codes (each with a word): critical = marker "critical target" in the warning colour; refused = "Refused:" prefix; overdue = word "overdue"; unverified depositor = text always shown. Without colour (print, high contrast) nothing is lost.

## 4. States

| State | What the user sees | What they can do |
|---|---|---|
| Loading | table header, one line "loading" | nothing |
| Empty stack, sources fresh | "Nothing to do. Sources read 20 s ago." | nothing |
| Empty stack, source stale/unreachable | "Not up to date: github not read since 14:02 (unreachable)" in the warning colour | wait; the card never says "nothing to do" |
| Window closed | status bar outline, **Open presence window** button on the status bar; action buttons show their label and, on click, open the window prompt first (never a silent no-op) | open it |
| Window opening (OS prompt) | button shows "Waiting for your fingerprint…", rest inert | cancel at the OS |
| Prompt cancelled / no authenticator | message under the bar: "No fingerprint given: window stays closed" / "This browser has no authenticator" | retry |
| Window expiring (< 1 min) | bar says "Window open, 0:48 left" | extend = open again (new proof) |
| Screen locked | on return: "Window closed: the screen was locked." (one line, until dismissed) | open again |
| Server restarted | "Window closed: the server restarted." | open again |
| Action refused | on the card, "Refused: <reason>" with the plain reason (changed since displayed: "Look again: the gesture changed"; blocked; executing; already answered; cannot be verified now: source unreachable) | the card refreshes; act again if still valid |
| Many gestures (50) | rest of the stack scrolls, card for the current only | browser find |
| Server unreachable | `reconnecting`; last data greyed; every action disabled with the word "offline" | wait |
| Double click on Go | second response: "Already authorized" (no error styling) | nothing |

## 5. Design options

**Option A (recommended): one page, sticky status bar, cards in place, `<dialog>` for production and send-back.**
Sketch: as sections 2 and 3. Solves: presence always visible, one anatomy for three kinds, confirmation where it is needed. Cost: about 350 lines of view model and markup in `crates/web`, no dependency. Sacrifices: no multi-gesture comparison side by side.

**Option B: separate screens (stack list page, card page per gesture, settings page) with routing.**
Solves: deep links to a gesture, simple back button. Cost: a router, three pages, more state to keep in sync (window state per page): about 700 lines. Sacrifices: the glance (J1) needs a click to reach the card.

**Option C: the current gesture only, "one at a time" like `plan.now`, stack hidden behind a link.**
Solves: minimal, matches the CLI's "one gesture at a time". Cost: about 250 lines. Sacrifices: the pilot cannot see the queue, and the pinned question is easy to miss.

Recommendation: **A**. Card and window rules do not depend on the choice, so B stays reachable later.

**Sub-choice, confirmation of production** (Q for the Specifier): typing the target name (recommended, full text, no shortcut, cheap) vs. a checkbox "I read the command" (a shortcut, rejected by RG-25.3).

**Sub-choice, window length shown**: counting down in the bar (recommended; the page ticks once a second only while a window is open, so nothing runs at rest) vs. showing only the expiry time (no tick at all). The expiry time is also shown beside the countdown.

## 6. Verifiable criteria

- UX-1 : With the window closed, clicking Go opens the fingerprint prompt, never does nothing and never authorizes.
- UX-2 : The status bar shows the words "Window open" or "Window closed" on every screen, and the minutes left while open.
- UX-3 : A non-critical go inside an open window takes exactly one click and no prompt.
- UX-4 : A go on a production gesture shows a dialog with the full command and the target name, and the confirm button stays disabled until the typed text equals the target name.
- UX-5 : A production go within 30 s of the last change shows the time left in seconds and does not authorize.
- UX-6 : A go on a critical target always opens the fingerprint prompt, even with the window open.
- UX-7 : Every refusal is shown on the card, starts with "Refused:", and gives the reason in one sentence; none is only a colour.
- UX-8 : A card never offers an action that is refused for a state it already knows (blocked, executing, answered, stale): it shows the reason instead.
- UX-9 : The unverified depositor and the critical-target markers are present as text whenever they apply.
- UX-10 : An empty stack with a source not read in time says "Not up to date" and the age; it never says "Nothing to do".
- UX-11 : The page works with the keyboard alone (Tab order: status bar, cards, actions; Enter on a focused button acts; Escape closes a dialog) and every control has a visible text label.
- UX-12 : The send-back note shows the characters left and refuses over 200.
- UX-13 : Opening an address uses a link with `rel="noopener noreferrer"` and only for https.
- UX-14 : At rest (no window open) the page sets no timer other than its change request already in place.
