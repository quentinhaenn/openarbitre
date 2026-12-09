# ST-146: calendar sync keeps the two environments apart

Chantier 5, epic E5-C. No dependency. Crates: `arbitre-plan`, `arbitre-cli`. The UI half (`Environments.tsx` loses its poll after the OAuth return) is chantier 6.

## Need
Two Google accounts, one per environment, share one planner. A block key, an event id and the mirror file all ignore the environment, so one account's blocks can be deleted for the other's, the small items of both environments never reach the calendar, and a connected account is not seen by the next run.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| 6.1 mirror not written by `show` | confirmed | `arbitre_environment.rs:487-492` returns before `mirror_write` (`:500`); `calendar.rs:225-227` says `show` mirrors; the binding is written by a poll only (`:323-340`) |
| 6.2 one `<date>/daily` for all | confirmed | `draw.rs:147`; items of both environments give `mixed_environments` and the block is left alone (`calendarsync.rs:75-93,:152-160`) |
| 6.2 `own_blocks` | confirmed | `calendar.rs:92-112` dedupes and records the owner by event id alone |
| 6.2 `reconcile` on a changed environment | confirmed | `reconcile.rs:42-47` groups by key; `Block.environment` is never read; the survivor keeps its account |

## Acceptance criteria
- AC-1 After `arbitre.environment.show` or `arbitre.calendar.connection` finishes a binding, `calendar-environments.json` holds it.
- AC-2 Small items are drawn per environment: key `<date>/daily/<env>`; the old `<date>/daily` own blocks are deleted by the next sync (one run).
- AC-3 `own_blocks` keeps two events with the same id on two accounts, and updates go to the right account.
- AC-4 `reconcile` matches by `(environment, key)`: an item moved to another environment deletes the block of the old one and creates the block in the new one; two accounts holding the same key lose nothing.

## Contract change (thawed until v2)
`Drawn.block.key` for small items gains `/<env>`; `DrawItem` gains `environment`; `OwnBlock` is matched on `(environment, key)`. Migration: legacy keys are unmatched and replaced in the first sync after the upgrade (a delete and a create, once).

## Tasks
T-1 mirror and bind on show, T-2 keys with environment, T-3 `own_blocks` by account, T-4 `reconcile` by environment. See `04_plan.md`.

## Out of scope
OAuth finishing without any poll (the connect thread has no store handle; a later `show` finishes it: stated); the UI poll.
