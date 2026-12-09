# ST-122: vocabulary versions and edge alerts stop colliding (chantier 3, epic 3A)

Audit 2026-12-09 ch.3.2 point 5.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| 3.2.5 `tbox-version/<latest+1>` overwritten by CRDT | confirmed, already acknowledged | `answer.rs:61` and `:166` take `n = latest + 1`; `record.rs:782` `version_id(v.n)` is the record id; two devices that write at once write the same record, last write wins, one vocabulary change is lost. The `ponytail:` at `answer.rs:75-76` names it ("one pilot") |
| 3.2.5 `edge_alert` frozen at `at = 0` | confirmed | `ops.rs:641` `unseen(0, seen)`: with any `seen` mark the alert is counted seen forever, and without one it can never be re-armed; `MemEdge` has no retirement time (`record.rs:149-157`) |

## Acceptance criteria
- AC-1 A vocabulary version record id is `<at, zero-padded 16 digits>-<call seed>`; versions are read sorted by `(at, id)` and numbered `n = 2, 3, ..` in that order (1 is the built-in). Legacy numeric ids `tbox-version/<n>` read as before and sort before every new id. No two concurrent writers share an id.
- AC-2 `vocabulary(n)`, `Tbox::at` and the UI's version numbers keep meaning "the n-th change"; a concurrent pair gets two consecutive numbers, both kept.
- AC-3 A retired edge records `retired_at`; `edge_alert` uses it (`retired_at`, else the attestation time for a legacy edge, never 0), so an alert seen at time s counts again iff retired after s.
