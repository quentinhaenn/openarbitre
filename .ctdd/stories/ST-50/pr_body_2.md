## Orchestrator per project and its chat: the interface (2/2)

PR 2 of 2 of ST-50 (T-6 to T-8), after the server PR (#206). Only `crates/web` and the story files change; no Rust. Every control is greyed or hidden while the catalogue lacks its action, so it is green on its own. Plan: `.ctdd/stories/ST-50/04_plan.md` (v3); the why: `docs/decisions/ST-50-orchestrator.md`.

### What it does
- Project home: the orchestrator in one line (state, what it does with its age from 2 minutes, "N messages not received yet", alert, model gap). **Talk to it** unfolds the thread and a message box; **Retire** (pilot only, inline confirmation); **Start it** when there is none (first repository with an absolute path).
- Overview cards: the same line under the project name, from one `agents.orchestrator.list` read.
- Sessions order on the project home: orchestrator, its children (`parent`), the rest; the same on Sessions when one project is chosen.
- Sessions: a **Message** toggle per row with the delivery of that session's pilot messages and the box; **Terminal** stays greyed (ST-51).

### Trade-offs and where they are
- A-7: no Touch ID prompt from these controls. `store.tsx` `run` sends only with the window open; otherwise the buttons are disabled with "Open the Touch ID window first: this needs it." (`orchestrator.ts` `needsWindow`). A refusal or a send that did not run keeps the text.
- Pure words in a new `ui/src/orchestrator.ts` instead of `model.ts`, to leave `model.ts` to other lanes; `Session` gains `parent` and `orchestrates` there.
- `useRead` gains `enabled`, so nothing is fetched when the catalogue lacks the action.
- `greyed.ts`: `orchestrator` removed, `messages` reworded to the terminal with ST-51 (key kept for `Panel.tsx`).
- `card.ts`: four refusal sentences (`unreachable`, `orchestrator_exists`, `orchestrator_unknown`, `launcher_cannot_push`).

### Wrong cases tried
20 variants of `orchestrator.ts` broken once each, a named test fails, restored: age threshold (120 to 90), hours divided by 60, pending singular, age without a doing line, gap word, the `active` and `waiting_permission` sentences swapped, `not_found` reachable, "try" plural, skipped sentence, thread side unchecked, blank time accepted, pilot-text suffix unchecked, push origin unchecked, pending not waiting on the state, children ranked last, window message inverted, relative repository accepted, no trim on send, malformed row kept. One survivor (the sort tie-break) was an equivalent mutant: the code was removed.

### Frames
- Covered: 01a.3 (card line), 01b.1 (the line, Talk to it, Start it, plus Retire), 01b.2 (order, each state in words), 03a (message box per row, Terminal greyed).
- Left out: the chip layout of 01b.2 (the list keeps its rows), the last-steps terminal block of 03a, ranking and the progress bar on cards (other stories).
- Visual check on a scratch store (fake `claude`, planted records, headless Chrome): the project home, the thread unfolded, Retire confirmation, Start it, Sessions with a box, window closed and open (open: the presence read faked in the browser; the real server then refused the send and the text stayed). Not run from the page: a real start, send and retire (needs a real Touch ID window).

### Review (phase 8, `07_review.md`)
- `useRead` fetched actions the catalogue lacks (row 54): fixed with `enabled`.
- The "did not run" sentence now covers a closed window and a busy guard.
- Ponytail: the redundant sort tie-break removed.

### Mutation catch-up (suspended this sprint)
Nothing in Rust. `ui/src/orchestrator.ts` is covered by `node --test` and the variants above; the Rust catch-up is the one named in PR 1.

### Checks
`npm test` (65 pass), `npm ci && npm run build` (typecheck included), `crates/web/dist` rebuilt and committed. No cargo check (no Rust touched). `scripts/ci.sh` not run locally.
