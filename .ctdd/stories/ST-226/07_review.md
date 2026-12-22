# ST-226 review

Independent Opus reviewer, read-only, correctness and over-engineering, two passes on 2026-12-22.

## First pass (`1078f312`): changes required

| Finding | Outcome |
|---|---|
| H1 a refresh could drop the note being typed | the buttons keep one place in the row; entries keyed by session and nature |
| H2 a number planned in a task shown as a GitHub pull request | only the number the engine serves counts |
| H3 a replaced or unobservable session read as "Arbitration" | it asks nothing; the served word decides, not a sentence |
| H4 a declared validation hidden by its session's permission | both show |
| M1, M2, M4, M5 sentences the engine contradicts | reworded |
| M3 a blocked prerequisite read as "No agent could start" | the cause of the refusal decides the question |
| Lows: message owed by a lost session, request title, 44 px target, links that name no session | fixed |
| Cut: conditions no story raises yet, unreachable prerequisites, comparisons on sentences | removed (R-3a) |

## Second pass (`877c87cb`): two sentences to change

| Finding | Outcome |
|---|---|
| "Resume" promised while a lost session forbids it | the sentence asks to declare the session ended first |
| `escalation_exhausted` said as a launch limit | its own question |
| Low: a lost loose session without its date; a blocked task with no engine view hides a lost session | fixed |
| Low: an open "Send it again" confirmation closes when its loose session starts to ask | left: older than this story, no typed text lost |

The reviewer has not read the changes made after the second pass; each has its test, except the date of a loose session.

## Not checked
A live browser (focus, screen reader, contrast, dark theme). H1 was checked by reading.
