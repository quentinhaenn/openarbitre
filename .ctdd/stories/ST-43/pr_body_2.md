## ST-43 PR 2: usage gauges in the top bar and the 80 % banner

Stacked on #212 (PR 1). Interface only; no Rust change.

### What changes
- `crates/web/ui/src/usage.ts`: pure `usageView(data, nowMs)` (value / old / reset / unavailable, `high` from 80, alerts) and `resetTime` (local `HH:MM`, weekday when not today).
- `UsageChips.tsx`: 5 h and 7 d chips in the top bar next to the Touch ID chip (Quentin's decision A-3, replaces the plan's sidebar block); a hook re-reads with the store and re-computes every 30 s. Accessible text always carries the value or the reason.
- `App.tsx`: one `role="alert"` banner per live 80 % alert beside the enrolment banner; Hide keeps in memory only.
- `GREYED.usage` (ST-43) when the catalogue lacks `agents.limits.show`; "cannot read the usage" on a failed read (never 0 %).
- `crates/web/dist` rebuilt.

### Trade-offs
- Left out: the "n blocked by the usage limit" sub-line on the overview card (RG-ST43-4.4): it needs `blocked`, filled by PR 3.
- The chip shows `short` text, the full text is in the tooltip and a screen-reader span.
- The page recomputes age and reset itself from `read_at` / `resets_at`; the server `old` flag is not trusted.
- No React test harness exists; only the pure logic has tests.

### Wrong cases tried
Threshold `>` for `>=`; age `>=` for `>`; reset `>` for `>=`; alert `<` for `<=`; percentage upper bound dropped; weekday dropped; unavailable shown as `0 %`. Each failed `usage.test.ts`.

### Checks
`npm test` (41 pass), `npx tsc --noEmit` and `npx vite build` (what `npm run build` runs) green, dist committed. Not run: `scripts/ci.sh`. Real page: built binary, temp store with a stored report, headless Chrome screenshot: both chips in the top bar (5 h red at 85.5 %, 7 d at 41 %), banners for the alert. Greyed and failed-read states not looked at.
