# ST-230 - Phase 8 review (independent)

Tree reviewed: `a4776edb`, against `origin/main`. Skills: `reviewer`, `ponytail:ponytail-review`.

## Verdict: CHANGES REQUESTED

The scale, `size-adjust` and the class migration are right. Two things are not: the top bar still overlaps with live data, and is worse than `main` in several cases; and some messages are still at 13 px, against R-4.

## Findings

### F-1 [MAJOR] The top bar covers the places as soon as the service answers
`g3.css:481-490`, `App.tsx:176-226`. The committed captures show the offline bar with "Usage unavailable": no quota chips, no Touch ID chip. With a stubbed service (usage 42 % / 31 %, quota normal, no project selected) the scope filter sits on "Knowledge" and "More".

Gap in px between the places and the first chip, `main` -> this branch (negative = overlap):

| State | 768 | 1024 | 1280 | 1366 | 1400 | 1440 | 1512 | 1600 | 1728 |
|---|---|---|---|---|---|---|---|---|---|
| Window closed | -467 -> -582 | -211 -> -131 | -300 -> -91 | -214 -> -5 | -180 -> -185 | -140 -> -145 | -68 -> -73 | **20 -> -131** | **116 -> -3** |
| Closed, "the screen was locked" | -573 -> -711 | -317 -> -131 | -406 -> -91 | -320 -> -5 | -286 -> -314 | -246 -> -274 | -174 -> -202 | -86 -> -260 | **32 -> -132** |
| Window open here | -572 -> -705 | -316 -> -402 | -405 -> -362 | -319 -> -276 | -285 -> -314 | -245 -> -274 | -173 -> -202 | -85 -> -254 | **32 -> -126** |
| Open elsewhere | -575 -> -734 | -319 -> -425 | -408 -> -385 | -322 -> -299 | -288 -> -337 | -248 -> -297 | -176 -> -225 | -88 -> -283 | **32 -> -155** |
| Closed, with a pin chip | -616 -> -747 | -360 -> -291 | -453 -> -251 | -367 -> -165 | -333 -> -346 | -293 -> -306 | -221 -> -234 | -133 -> -300 | -5 -> -172 |

- The overlap is mostly older than this story, but the story claims to fix it. With the window closed, 1600 and 1728 px were clean on `main` and no longer are. From 1400 px up, every state of the table is worse.
- Only the closed chip shrinks to its icon. "Window open", "open elsewhere" and the pin chip keep all their words.
- Offline together with quota chips also overlaps (-257 at 1440 px, longer chip texts); it is better than `main` (-510).
- 768 to 899 px gets no rule and is 115 to 160 px worse. There the filter is partly off screen.

Fix: let the header content shrink or wrap by available width instead of by viewport bands (a container query on the header), or drop chip words in all presence states and move quota details to the title. Check with live-shaped data at 1024, 1280, 1440, 1600 and 1728 px, and commit those captures.

### F-2 [MAJOR] R-4 is broken in at least seven places, and its guard cannot see them
The first was measured in Chrome; the others are read from the markup and the stylesheets:
- `g3.css:512` `[data-offline]` (`role=alert`): the stylesheet overrides the `text-sm` given in `App.tsx:181`. Measured: 13 px.
- `g3.css:636` `.fnd`: the errors of a law check (`Laws.tsx:228`).
- `GateReads.tsx:95` `role=alert` inside `.vwhy` (13 px in `g3.css`).
- `Laws.tsx:74`, `:75`, `:78`: status lines with `t-fine`.
- `ReviewG3.tsx:546`: `role=alert` inside a `t-fine` paragraph.
- `App.tsx:354` `ModeWord`: "Quota: reserve" in the error colour; the colour comes from a table, so the guard misses it.
- `SetupPanel.tsx:118`: "not trusted: cannot validate" inherits `text-xs` from its `h3`.
- To decide: `Agenda.tsx:200`, a planning warning in `text-xs text-soft`.

`smallMessages` reads only one tag holding both `text-xs` and the role or colour. Fix the sites, then extend it to `t-fine` and to the 13 px rules of `g3.css` that style a message.

### F-3 [MEDIUM] The R-3 guard lets many raw sizes through
`guards.test.ts:30-33`, run on hostile strings. Missed: `fontSize: 11` and `fontSize: '11px'` (inline style), SVG `fontSize="11"`, `text-[clamp(10px,1vw,12px)]`, `text-[length:11px]`, `text-[calc(1rem-4px)]`, `text-[11pt]`, `[font:11px_x]`, `font-size: 9pt`, `80%`, `small`, `1.2vw`, `calc(.8*var(--text-xs))`, `--fs: 11px; font-size: var(--fs)`, and `text-3xl` and above (Tailwind defaults, outside the six steps).
Caught: `font:` shorthand, `clamp()` in CSS, media queries, `text-[.7rem]`, `[font-size:11px]`.
No current source uses a missed form, except the terminal's `fontSize`, which is out of scope. Fix: an allow-list (a size is `var(--text-<step>)` or `em`), refuse any `text-[` starting with a digit, `length:`, `clamp` or `calc`, refuse `fontSize` outside `TerminalDock.tsx`, and set `--text-*: initial` in `@theme` before the six tokens so other steps do not exist.

### F-4 [MINOR] The Gantt still assumes 11 px text
`RoadmapGantt.tsx:16`, `CHAR_PX = 6`. Measured per character at 13 px: 5.5 for a sentence, 6.3 for capitals and digits (`main`, at 11 px: 4.2 for a sentence). Milestone labels in capitals can touch, and epic titles have less room in the fixed 190 px gutter. Fix: `CHAR_PX = 7`, and check `GUTTER` on a long title. Not seen on a rendered chart.

### F-5 [MINOR] Settings overflows a little more at 390 px
Inner overflow of 20 to 22 px, 9 to 11 px on `main`. The page itself does not scroll sideways.

### F-6 [NIT] Undeclared or approximate details
- The Notifications button is hidden from 900 to 1599 px. It is a disabled placeholder, so nothing is lost, but the story does not say so.
- `max-[1399px]` in Tailwind excludes 1399 px while the CSS rule includes it.
- 13.5 px texts (`.imeta`, `.ev .state`) went down to 13 px nominal; `size-adjust` more than makes up for it.

## Checked and right
- R-1: seven Alegreya faces at 112 %, Cinzel and JetBrains Mono untouched, tested.
- R-2: the six tokens as specified.
- R-5: with font sizes removed, the two stylesheets differ only by the tokens, the top bar and phone tab bar rules, and one comment. No colour moved.
- No behaviour change in a `.tsx`: outside size classes, only the two `<span>` wrappers in `App.tsx` and `UsageChips.tsx`.
- The icon-only Touch ID button keeps its accessible name (`sr-only` text) and its title.
- `Sessions.tsx:107`, `w-40`: the longest label, "Failed or unobservable", still fits on one line at 14 px (20 px high at 1440 and 390 px), with almost no room left.

## Complexity (ponytail)
- `g3.css:481`: shrink: the 900-1399 brand rule repeats the one of the 768-1260 block. Raise that block's limit for the brand instead.
- net: -1 line possible.

## What I ran
- `npx tsc --noEmit`: clean. `npm test`: 956 pass, 0 fail.
- `vite build` of `origin/main` and of this branch in a scratch folder; headless Chrome on both, stubbed service, 7 states then 5 states, 15 to 16 widths each.
- Horizontal overflow on 12 routes at 1440 and 390 px with the service down, so mostly empty pages.
- The size guard on 33 hostile strings, from a copy.
- The `w-40` label: its text put into the fixture rows of `#/agents?m=fixture`, since no fixture row is in that state.

## Not run
- `npm run render`, `render/review-live.mjs`, cargo, anything against the real service.
- A screen reader; accessible names were read from the markup.
- Pages filled with real data, and a rendered Gantt.

## Answers (stream lead)
- F-1: fixed. Quotas moved to the status line, chips shortened, `render/bar.mjs` added: 5 states (closed, reserve mode with a pinned request, open elsewhere, open here, offline) at 15 widths from 768 to 1920 px, no overlap. It failed on 58 combinations before the fix. Captures with live-shaped data added.
- F-2: the seven sites and the Agenda warning are at 14 px or more; a base rule covers a status or alert that inherits accessory text; the guard also reads `t-fine`. A colour that comes from a table is still not seen by the guard.
- F-3: the guard is now an allow-list, run on 17 hostile strings; `--text-*: initial` removes the other steps.
- F-4: `CHAR_PX = 7`.
- F-5: accepted as is: 10 px more inside a scrolling block of Settings, the page does not scroll sideways.
- F-6: said in the story; the two breakpoints are gone.
- ponytail: the repeated brand rule is gone.
