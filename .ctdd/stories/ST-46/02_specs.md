# Specs: ST-46 (short)

Format: RG = rule, INV = invariant. Frames refer to `wireframe/README.md`.

## Real or greyed, per frame

| Frame | Real | Greyed (story) |
|---|---|---|
| 01a Overview | nothing derived; the request count is on Needs you | whole screen (ST-49, ST-50) |
| 01b Project home | Needs you list (all requests, server order from `plan.list`), top 5, filters, "Done in this visit" | project grouping, orchestrator, project name (ST-49, ST-50); the list says it is not grouped yet |
| 01c, 03b, 07a Panel | what/effect, command, where, steps, options (choose), authorize, refuse with reason (send back), done, withdraw, re-check, stale reason | also requested (ST-57), why it asks (no story), sub-steps (ST-56), session that asked (ST-50, ST-51), knowledge (ST-55), Answer with text (ST-50, ST-51), Remind me (no story) |
| 02a Touch ID | prompt, window, critical re-prompt, typed production confirmation | |
| 02b Outcome | "Running since", Done, refusal sentence | outcome unknown, check live state (no story) |
| 03a Sessions | list, state, stop, start (`agents.session.*`) | message box, terminal (ST-50, ST-51); orchestrator role |
| 04 Today | list in server order, move up/down (`plan.move`), done, add (`plan.*`) | slipped, capacity, push overflow (no story), calendar (after V1) |
| 05a-c PRs, 06 plan review, 08 inbox, 09 progress, 10a-b sub-steps | | ST-53, ST-52, ST-54, ST-52, ST-56 |
| Knowledge | project list, search, read (`arbitre.memory.*`) | global notes, links from a request (ST-55) |
| Settings | Safety: enrol/remove authenticator, window minutes, run limit, critical targets | agents, steps by kind of code, notifications, files (no story) |
| 07b Service down | banner, last state kept, retry every 2 s | |

## Rules

- **RG-1** A part is real iff the catalogue (`GET /api/actions`) offers every action it needs; otherwise greyed (`availability`). Parts with no API at all are listed in `greyed.ts` with their story.
- **RG-2** Request order is `plan.list` position; a request outside it goes last. "Needs you" holds the list entries whose `status` is `active`; one that leaves during the visit moves to "Done in this visit" with its server status.
- **RG-3** The badge of a request is its kind and scope in words (Critical, Live product, Merge, Test environment, Draft, By hand, Your choice), never a risk score.
- **RG-4** A pilot call is `{input, seen: {fingerprint, version?}}` plus `confirm` (production) and `proof` (critical), as `card.rs` did (ST-36).
- **RG-5** A go with the window closed first opens it (Touch ID); a critical target asks again for every go; a production go is typed with the target, else the object locator, else refused client side ("nothing to name").
- **RG-6** The service down: banner, last known state, retry every 2 s; a read failure is not a refusal.
- **RG-7** Refusal ids map to plain sentences; an unknown id shows the server message.

## Invariants

- **INV-1** No data file, no simulated store, no localStorage state in the build.
- **INV-2** The page never sends a pilot action to a non-pilot route.
- **INV-3** Every greyed part carries "Not implemented yet" and is not clickable.

## States and a11y

Rows are `role=button` with Enter and Space; modals are native `<dialog>` (focus trap, Escape); status messages are `aria-live`; greyed parts are `aria-disabled`; text colours are zinc-600 or darker on white (AA).
