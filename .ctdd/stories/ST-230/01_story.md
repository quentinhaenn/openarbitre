# ST-230 - One type scale, readable at real size

Light cycle, size M, zone Gen (interface only). Asked by the pilot on 2026-12-22, from the first real use (P1): the desktop text is too small to read comfortably.

## Measured
x-height in % of the nominal size, headless Chrome, canvas `measureText('x')` at 100 px:

| Font | x-height | Width of one sentence |
|---|---|---|
| Alegreya Sans (the interface) | 46.1 | 1927 |
| Alegreya (reading) | 45.6 | 2056 |
| JetBrains Mono | 55.0 | 3120 |
| Arial | 51.9 | 2259 |
| system-ui (macOS) | 50.8 | 2087 |

At the same nominal size our text looks 11 % smaller than Arial and 9 % smaller than the system font: 13 px of Alegreya Sans has the x-height of 11.5 px of Arial. The screens mostly use 12 and 13 px. Raising nominal sizes alone would hide the cause. (A first version of this table had a row for Inter; Inter is not installed here and the row measured the fallback font. It is removed; the 112 % below was derived from Arial and does not change.)

## Rules
- **R-1 apparent size.** The `@font-face` rules of Alegreya and Alegreya Sans carry `size-adjust: 112%`: their x-height becomes Arial's (51.6), and lines stay narrower than Arial's. Cinzel and JetBrains Mono are unchanged. One place, every screen follows.
- **R-2 one scale, six sizes.** Declared once in `@theme` of `index.css`, used by the Tailwind classes and by `g3.css` as `var(--text-…)`:

| Token | Size | For |
|---|---|---|
| `--text-xs` | 13 px | accessory metadata only: counts, times in a column, code gutters |
| `--text-sm` | 14 px | useful secondary information, controls |
| `--text-base` | 16 px | running content, entry titles |
| `--text-lg` | 18 px | lead, serif reading text |
| `--text-xl` | 22 px | section title |
| `--text-2xl` | 30 px | page title |

- **R-3 no size outside the scale.** No raw `px` or `rem` font size in a stylesheet or a class. A relative size (`em`) stays allowed for code inside a sentence. A guard test refuses the rest.
- **R-4 a message is never accessory.** A status, an alert, a warning or an error is at least `--text-sm`.
- **R-5 contrast.** Every text role keeps WCAG AA (4.5:1) on the grounds it sits on (`theme.test.ts`, unchanged, still green). The colours of G3 do not move.

## Out of scope
- The terminal's own font size (an xterm option, a number).
- The layout of Work (ST-231) and Needs you (ST-232).

## Tasks
- T-1: red tests: the guard in `guards.test.ts`, the scale in `theme.test.ts`.
- T-2: tokens, `size-adjust`, `index.css` and `g3.css` on the scale.
- T-3: the classes of every screen on the scale; R-4.
- T-4: captures at 1440 and 390, overflow fixed where the larger text breaks a fixed width.

## Added during implementation
- **Top bar** (rewritten after the review). Larger text made an old overlap worse once quotas and the Touch ID window were live. The quotas move to the status line at the bottom (they stay in the top bar on a phone); the presence, pin and offline chips show an icon and a figure, their full words stay in the title and for screen readers; the "Anvil" word gives way to its mark below 1600 px; the disabled Notifications button is no longer shown. `render/bar.mjs` checks 7 busy states at 19 widths, and the open list on a phone: nothing covers anything.
- **Messages.** A status or an alert inside accessory text is never below 14 px (`index.css`, base layer).
- **Phone tab bar.** The count of a place wrapped under its label and pushed the icon out of the bar (already so before this story); it now sits on the icon's corner.

## Captures
`captures/side.png`: one entry before, after, and in the system font at Confluence's sizes (16 and 14 px), at real size. The other files: pages of the built interface on fixture data. Pages with live data were checked too and are not committed: they can show private work.
