# ST-80: UI frictions batch (new project, themes, critical targets, progress headers, knowledge)

Light cycle (`docs/decisions/light-cycle.md`): size M, zone `Gen`/`Std`. UI (`crates/web/ui`) plus one read-only action, `arbitre.dirs.list` (add-only; no authorization, presence or executor change). Source: pilot frictions of 2026-12-07.

## Need

Eight small frictions found while using the interface; none changes a rule.

## Acceptance criteria

- AC-1 Repository picker (new project). `arbitre.dirs.list {path}` returns at most 30 absolute subdirectory paths of the parent of `path` whose name starts with its last segment (`/h/me/w` lists `/h/me/work`; `/h/me/work/` lists its children). Refused with `path_invalid`: a relative path, a path outside `$HOME` (`/`, `/h/me/../`), a typed symlink leading outside. Symlinks are never listed; dotdirs only when the typed segment starts with `.`. The form shows chosen repositories as chips (Enter or leaving the field adds, × removes), suggests directories with a trailing slash, and stores the path without it (`/a//` becomes `/a`). The server input is the same list of strings.
- AC-2 Contrast. In `tokyo`, `dracula` and `solarized`, the text shades `z500` to `z900` reach 4.5:1 on the page, card and hover surfaces (test reads `index.css`). Tokyo borders `z200`/`z300` are lighter.
- AC-3 Focus. A modal puts the focus on its `data-autofocus` field once open (inbox capture, hand-to-agent, production confirmation, Today cancel); the first field of New project has `autoFocus`.
- AC-4 After a successful creation the pilot lands on `#/project/<trimmed name>`; a refusal or a closed window stays on the form.
- AC-5 Critical targets are chips (unique, trimmed, never blank), coloured by label (same label, same colour), Enter adds, × removes; Save sends the same `critical_targets` list.
- AC-6 Progress task rows have a header (Task, Note, Status, a pull-request icon named "Pull request", Last update). The last update shows a short age (`just now`, `5 min ago`, `3 h ago`, `3 d ago`) with the exact stamp as tooltip; a stamp that is not a date is shown as received.
- AC-7 The Knowledge page no longer carries the "New project" link.
- AC-8 Notes. Finding: the server lets the pilot assert (`arbitre.memory.assert` is not pilot-only; `UiUser` writes as verified `user`, global scopes need `global:employer` / `global:personal`); the interface simply had no form. Knowledge gets "Add a note to <scope>": kind (finding, decision, trap, convention), text up to 2,000 characters, optional `<repo>:<path>` per line. Blank or too long is not sent.

## Tasks

- T-1 `arbitre.dirs.list` (`crates/cli/src/wiring/arbitre_dirs.rs`, registered in `arbitre.rs`) with Rust tests.
- T-2 `ChipInput` (`ui.tsx`), `settings.ts`, `projects.ts`, `NewProject.tsx`, `Settings.tsx`, `store.tsx` (`setting` returns the outcome).
- T-3 `Modal` focus, `index.css` themes, `progress.ts` / `Progress.tsx`, `Knowledge.tsx`, `questions.ts`.

## Left out

- A native folder dialog: a browser never gives an absolute path (hence the suggestions).
- DOM tests: the client tests run on `node --test` without a DOM; focus (AC-3), navigation (AC-4) and the chip widget are pure wiring around tested helpers and were not run in a browser here.
- Sandbox: `arbitre.dirs.list` is open to any caller of the catalogue (MCP sessions included), like every non-pilot read; it only names directories under `$HOME`.
