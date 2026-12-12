# ST-191 — Open a terminal on a session from the app (light cycle)

Light cycle (size S, zone Gen: `crates/web/ui/**` only; no frozen-contract, authorization, presence or executor file touched: the shell opens through the existing `terminal/open`, under the same presence rule).

## Origin

Pilot friction: "No quick way from the tool to attach a terminal to a running session. Real blocker." First story of the component interaction pass (2026-12-12).

## Need

A background session that waits (a permission, a question) can only be reached today by typing `claude attach <name>` in a shell opened by hand. The pilot wants one click from the session's row to a terminal attached to it.

## Acceptance criteria

- AC-1 A session row on the Sessions screen has a **Terminal** button when the session is live (not `stopped`, not `not_found`), has a copy, and its tool is `claude`. Otherwise the button is not shown.
- AC-2 A click opens the terminal dock (shown if hidden), adds a tab labelled `attach <session id>` in the session's copy, and that shell runs `claude attach an-<session id>` once, as its first input.
- AC-3 A session id outside `[a-z0-9-]` gives no button: nothing reaches a shell from a malformed id.
- AC-4 With the Touch ID window closed, the button is disabled and its title is the dock's sentence (`Open the Touch ID window to use a terminal.`).
- AC-5 A tab opened by hand from the dock sends no first input (unchanged).

## Tasks

- T-1 `src/terminal.ts`: `attachCommand(s: { id, state, copy, tool })` returns `claude attach an-<id>\r` or `null` (AC-1, AC-3); `openTerminal(req: { dir, label, run? })` and `onOpenTerminal(fn)` over one window event. Tests first in `terminal.test.ts`.
- T-2 `src/screens/TerminalDock.tsx`: `Tab` gets `run?`; `Shell` posts `run` to `terminal/<id>/in` once, right after the open; the dock adds a tab on `onOpenTerminal`. `App.tsx` shows the dock on the same event.
- T-3 `src/screens/Sessions.tsx`: the greyed Terminal becomes a button wired to `openTerminal` (AC-1, AC-4).

## Out of scope

- Any server change: `terminal/open` already accepts a session copy.
- A tool other than Claude Code.
