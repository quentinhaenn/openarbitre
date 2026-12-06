# Requirements: ST-46, React interface, every wireframe screen

Sources: frame `.ctdd/cadre/04_plan.md` v4.2, "ST-46" and "Greyed parts" (on branch `origin/plan/v4.2` until it merges); the ST-45 wireframe (`.ctdd/stories/ST-45/wireframe/`, 19 frames, `jargon.md`, `notifications.md`); `review_proto_v5.md` section 5 (backend reality); decision `docs/decisions/ST-45-interface-stack.md`. Written in English.

## Story

As the pilot, I want the whole wireframe rebuilt as the real interface served by `arbitre serve`, so that I use one interface every day: **real** where the server API exists, **greyed and marked "Not implemented yet"** where it does not, naming the story that makes it real. No invented data reaches the build.

## Acceptance criteria

- **AC-1 Real parts.** Needs you and the request panel (`agents.gesture.*`), Touch ID window and chip (`/api/presence`, pilot routes), Settings (Safety, Touch ID, window length, run limit, critical targets), Today (`plan.*`), Sessions (`agents.session.*`), Knowledge (`arbitre.memory.*`) read and write through the server. Every displayed value comes from the API.
- **AC-2 Greyed parts.** Every other part of the 19 frames and Settings is present, disabled, tagged "Not implemented yet" with its story (ST-49 to ST-57, "after the V1", or "no story yet"). The mapping is the sheet's table "Greyed parts".
- **AC-3 Nothing guessed.** A field the API lacks is shown absent or greyed. No client-side risk score, project, age or outcome. The client does not decide what the server can state.
- **AC-4 Pilot safety stays on the server.** Every pilot action goes through `POST /api/pilot/<action>`; the page only asks for the window, the proof and the typed production confirmation the server demands. Refusals read as plain sentences.
- **AC-5 States.** Empty, loading, "service down" (07b, last known state kept), stale request (07a), blocked, authorized, running.
- **AC-6 Access.** Every row and action reachable by keyboard; AA contrast on the light theme; plain words of `jargon.md`; colour never alone.
- **AC-7 Build.** Vite, React, TypeScript; lockfile committed, exact versions, `ignore-scripts`; each dependency justified; built files committed and served as today; `cargo build` never needs Node.
- **AC-8 Leptos gone.** The Leptos code and its build step are removed at the end, and what referenced them is adjusted.
- **AC-9 CI.** A check "committed build = sources" exists, in a separate `ci-change` PR.

## Out of scope

Any new server action (ST-49 to ST-57), themes other than Light, week calendar, notifications, mobile layout.
