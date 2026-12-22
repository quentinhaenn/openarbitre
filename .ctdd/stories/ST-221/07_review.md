# ST-221 review (phase 8)

Reviewers: one independent Sonnet reviewer (correctness + ponytail pass), one Opus pass (effort medium) on the Full-zone diff. Both read-only.

## Fixed after review

- Stale-snapshot double delivery (both reviewers): a tick that read a push as `pending` could reserve after another tick settled it `unconfirmed` and restored the session. `reserve_resume` now takes `Plan::Pending(state, push)` and re-reads the push under the lock (`push_settled`). Test: `a_tick_on_a_stale_snapshot_cannot_deliver_a_push_that_settled_meanwhile`.
- Other pending pushes of a session with an `unconfirmed` one are held (order, no forked copy): `another_pending_push_waits_while_the_session_has_an_unconfirmed_one`.
- `resend` clears `alerted` and `attempts`; the key of a direct-resume push is made before the reservation; the reconcile leg of the test now asserts success.
- Contract: `resume_failed` wording, no-prompt case, `origin = session:<id>`, held pushes, UI scope. ST-38b decision line completed.

## Not changed (reasoned)

- `tool_ref_error` maps `DeliveryUnconfirmed` like `Unconfirmed`: required exhaustive arm, no launcher returns it on launch.
- Stop-then-wake plus unconfirmed has no dedicated test: the restore uses the same `restore` variable as the existing failure path.
- Three test layers (adapter, wiring, binary) for the over-cap case are kept on purpose: the pilot asked for an end-to-end test with a fake tool.
- UI: the PWA shows no word for `unconfirmed` and no gesture for `agents.push.resolve`; out of scope, listed in the contract.

## Wrong case tried

Red first: with the old `resume` mapping, 3 adapter tests and 7 wiring/binary tests failed (a timeout wrote `resume_failed` and the push retried: the fake tool was called once per tick, up to the cap).
