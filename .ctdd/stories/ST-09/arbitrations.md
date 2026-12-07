# Arbitrations for Quentin: ST-09

Defaults below are taken and the work continues; a different answer is cheap to apply.

## A-1: 450 or 360 minutes?
- **Question**: SPEC RG-8.2 says 450 (7 h 30, "not settable"); ST-59 shipped a settable capacity, default 360.
- **Options**: (a) base = the ST-59 setting; (b) a second constant of 450 for calendar days.
- **Default**: (a). One source of truth; raise the setting to 450 for the spec's figure.

## A-2: Which hours of the day does a meeting eat? (RENVOI-8)
- **Question**: does a meeting at 20:00 reduce capacity?
- **Options**: (a) the whole local day counts; (b) a work-hours window (a new setting).
- **Default**: (a), RG-8.2 literally (`∩ d`). The window is a later setting; free intervals are the whole day until then.

## A-3: `f_tient` real now?
- **Question**: the v4.2 note says `f_tient` becomes real in this story.
- **Options**: (a) now, threading the agenda through every scoring site (stack, list, show, first sight); (b) once a real calendar is wired.
- **Default**: (b). The framing asks for the foundation only; scoring has about six call sites and no calendar is connected on any surface yet, so "capacity unknown" is still true everywhere. Recommendation: do it in the story that wires a real calendar.

## A-4: Which statuses count? (AMB-1, AMB-2)
- **Default**: tentative and unanswered events count (protects the capacity); declined and "free" ones do not; an all-day event zeroes the day only when busy (a free-marked birthday does not).

## A-6: Overflow onto a closed day (DA F-6)
- **Question**: Friday's overflow is proposed for Saturday (capacity 0).
- **Options**: (a) keep ST-59's "tomorrow"; (b) next open day.
- **Default**: (a). Spreading work over open days is the next story ("Plan the week"); changing `to` here would change ST-59's contract.

## A-5: Weekend
- **Default**: capacity 0 on Saturday and Sunday only when a calendar is connected (so no calendar = ST-59 exactly). `fits` still keeps the first task.
- Superseded by ST-12 A-10 (2026-12-07): the weekend is always closed, with or without a calendar.

## Decision (pilot)
- **Decision (Quentin, 2026-12-07):** all defaults kept (A-1 to A-6). The weekend rule of A-5 stays superseded by ST-12 A-10, which is itself changed (per-weekday capacity, weekend 0 by default).
