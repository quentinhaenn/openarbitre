# ST-77: UI prototype gaps (themes, inbox keyboard triage, level badges)

Light cycle (`docs/decisions/light-cycle.md`): size M, UI only (`crates/web/ui`), no server change, no frozen-contract change. Reference: the ST-45 prototype (`prototype/ui/src`).

## Need

The ST-45 prototype had three things the real app lost: themes and fonts, keyboard triage in the inbox, red/grey level badges with a project menu in the sidebar. Bring them back, wired only to what the app already reads.

## Acceptance criteria

- AC-1 Theme and font. Settings > Appearance lists 4 themes (`light`, `tokyo`, `dracula`, `solarized`) and 4 fonts (`inter`, `jetbrains`, `plex`, `system`). Choosing one sets `data-theme` / `data-font` on `<html>` and stores it in localStorage; at startup the stored values are applied before the first render; an unknown stored id falls back to `light` / `inter`. No new dependency: fonts are used when installed, with a fallback stack.
- AC-2 Inbox keys. On To triage: `j` moves the current row from row 1 to row 2 (never past the ends), `x` or space select, `s` / `b` / `d` triage to story / backlog / drop (the selection when there is one, else the current row). Ignored while typing in an input, textarea or select, with a modifier, and space on a button or link. `F` still opens the capture. Export downloads the inbox as Markdown. `u` (back to new) is left out: no backend action.
- AC-3 Badges. Sidebar "Needs you" and each project show red for critical and grey for the rest: 1 critical among 3 waiting reads `1` red, `2` grey. Selecting a project opens a sub-menu (Needs you, Progress, Today, Sessions, Pull requests, Knowledge) whose links keep the project in the hash. Needs, Sessions and Knowledge are filtered or preselected by it; Today, Pull requests and Progress carry no project in their data, so they show everything with a one-line note.

## Tasks

- T-1 Themes and fonts: `theme.ts`, `index.css`, `main.tsx`, `screens/Settings.tsx`.
- T-2 Inbox keyboard triage: `inbox.ts`, `screens/Inbox.tsx`.
- T-3 Level badges and project menu: `levels.ts`, `ui.tsx`, `route.ts`, `App.tsx`, `screens/{Needs,Sessions,Knowledge}.tsx`.

## Left out

- High level and PR badges: the server states `critical` only; `prs.list` carries no level.
- Filtering Today, PRs, Progress by project: no project in their data.
