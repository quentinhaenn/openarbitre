# ST-184: Agenda from the calendar snapshot

Light cycle (size S, zone Gen: `crates/web/ui/**` and `crates/cli/**`; no frozen-contract, authorization, presence or executor file touched). Epic: `.ctdd/cadre/refonte-6b-epics.md`, row ST-184. Builds on ST-180 and ST-182.

## Need

Since ST-180 every calendar read answers from a stored snapshot and nothing in the page fetches it: the agenda stays `empty`. Opening a screen that reads the calendar must fill it, and the pilot must see its age and be able to fetch it again.

## Acceptance criteria

- AC-1 Opening Agenda, Cockpit or a project page reads `plan.calendar.version` and posts `plan.calendar.refresh` only when the status is not `ok` or the snapshot is 120 s old or more, and a calendar is connected.
- AC-2 Agenda shows a Refresh button and the age ("not fetched yet", "updated 1 min ago"); the button forces a fetch. A failed or refused refresh is said, and the last good events stay.
- AC-3 A refresh that wrote re-reads the screens.
- AC-4 `empty` reads as "not fetched yet", never as a read error; the Cockpit's next slots do not say "Nothing more today" for a calendar that was not read.
- AC-5 The sync drawer stays live (unchanged).
- AC-6 `plan.calendar.refresh` declares `force: "yes"`, as `prs.refresh` does: ST-180 read a `force` the catalogue refused.

## Counter disagreements (epic, "Counters")

None of them is a calendar read: badge, inbox and project counters belong to ST-185.
