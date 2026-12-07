# ST-84 PR 1 review (phase 8)

Scope: Google consent scoped to events, client lookup, per-calendar read with titles, foundation actions `arbitre.calendar.*` and `arbitre.environment.*`, union agenda. Review by the implementing session, against the devil's advocate findings F-1 to F-8; the independent `reviewer` and `ponytail-review` pass is asked of the pilot's session before merge.

## Findings of the devil's advocate

| Id | Answer | Where |
|---|---|---|
| F-1 | `oauth::connect_with` calls `accept` before `save`; `Rejected` stores nothing | `oauth.rs`, test `an_account_the_caller_refuses_is_never_stored` |
| F-2 | `why_not`: an account serving the other environment, or an environment bound to another account, is refused before anything is stored; A-5 holds only with no binding at all and one account in the index | `arbitre_environment.rs`, `calendar.rs` `resolve` |
| F-3 | `disconnect_with` deletes the credential first, clears the binding only after | `arbitre_environment.rs`, test `a_disconnect_that_cannot_delete_keeps_the_binding` |
| F-4 | `union` returns the first error only when no environment answers; a binding without credential here is skipped | `calendar.rs`, three union tests |
| F-5 | Bindings read per call (mirror file, rewritten by every writing action and by `show`); one `Google` per (account, calendars), so the access token survives between calls. Deviation: the mirror is a file, not the record, because the agenda is built before the store is open (`ponytail:` comment, upgrade path: pass the store to the agenda) | `calendar.rs` |
| F-6 | One deadline for the whole union (`Google::deadline`, `events_until`); a 404 skips that calendar, `Refused` only when every one is unknown | `google.rs`, two tests |
| F-7 | The client file is read through the opened descriptor: regular file, mode 0600, owner = user, symlink refused; the session launcher drops `ARBITRE_GOOGLE_CLIENT_SECRET` (`scrub`), as `lease.rs` drops `ARBITRE_*` | `client.rs`, `claude_code.rs` |
| F-8 | Decided by the pilot: every title flows, private events included, as data and never in instructions. PR 2 (T-6) | not in this PR |

## Wrong cases tried

Each tried once, watched failing, reverted.

- `why_not`: `a != account` turned into `a == account`: `an_account_of_the_other_environment_or_a_bound_environment_is_refused` fails.
- `resolve`: `index.len() == 1` turned into `!index.is_empty()`: the A-5 test fails.
- `events_until`: the 404 arm matching 405: `st84_an_unknown_calendar_is_skipped_unless_every_one_is` fails.

## Known limits

- The first connection needs a restart to feed `plan` (A-10); later ones are read per call.
- The binding is written when the connection is polled (`arbitre.calendar.connection`) or `show` is read, not by the consent thread (it holds no store). A credential stored while nobody polls stays unbound until the next poll; the A-5 default can then adopt it only if it is the lone account.
- The live `calendarList` probe (A-1) is `#[ignore]`d and run by hand.
