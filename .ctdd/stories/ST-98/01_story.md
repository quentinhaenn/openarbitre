# ST-98 readable calendar (titles, colours)

Size S, zone Gen, light cycle (`docs/decisions/light-cycle.md`). UI only; no contract change (`docs/contract/ST-98.md`).

## Need
Pilot live test 2026-12-08, Today screen. Every calendar event read "Meeting · 9:00 to 11:00", all in the same grey. Decision already taken: keep every title, private events included.

## Acceptance criteria
- AC-1: `plan.day.timeline` already outputs `title` (ST-84); the UI reads it and shows it. Only an empty title falls back to "Meeting" (calendar) or "Planned block".
- AC-2: calendar events are sky, planned blocks indigo (tokens already used in the UI), dark text on a light fill. No focus kind exists in the contract: nothing to colour.
- AC-3: a short event keeps its title on one line, truncated with an ellipsis; the full text is in the `title` attribute.
- AC-4: colour is not the only cue: an icon plus screen-reader text ("Calendar event: " / "Planned block: ") carry the kind.

## Limit
The UI theme is light, not dark: the contrast follows the existing light tokens.

## Tasks
- T-1: `title` in `toTimeline`, `eventTitle`, test. Files: `crates/web/ui/src/timeline.ts`, `timeline.test.ts`.
- T-2: render. File: `crates/web/ui/src/screens/Timeline.tsx`.
