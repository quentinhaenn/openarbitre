# ST-221 specs

Vocabulary of `docs/contract/ST-216.md` is reused; no ST-216 row is amended. `Unconfirmed` keeps its launch meaning (session `lost`).

**RG-221-1 Adapter.** `ClaudeCode::resume` waits `launch_timeout` (default 60 s; `with_launch_timeout` shortens it). `Ran::TimedOut`, `Ran::Unreadable(e)` and exit 0 whose output `parse_resumed` rejects give `LaunchError::DeliveryUnconfirmed(why)`. Unchanged: non-zero exit (`launch_failure`), `SpawnFailed` (`Other`).

**RG-221-2 Push settle.** In `deliver`, `DeliveryUnconfirmed` writes on the push: `state = unconfirmed`, `unconfirmed_at = now`, `error = why`; `attempts` unchanged; text kept. On the session: the reservation is undone to the state before it (`restore`), nothing else (no `lost`, no alert, no link). Any other `Failed` is as before.

**RG-221-3 Never retried.** The tick, the push round and a reconcile select `pending` pushes only; an `unconfirmed` one is inert until the pilot settles it. `push_alerts` ignores it.

**RG-221-4 Direct resume.** `session_resume` with a prompt and `DeliveryUnconfirmed`: a new push (`origin` `pilot`, or `session:<id>` for a session caller; `kind` `pilot`; `text` the cleaned prompt) is stored `unconfirmed` in the same write as the settle; the answer is the refusal `delivery_unconfirmed` naming the push id. Without a prompt: the refusal only, state restored.

**RG-221-5 `agents.push.resolve`** (`pilot_only`, mutating, presence as every pilot mutation). Input `id`, `outcome` (`delivered` | `resend`). Push not found: `push_unknown`. State not `unconfirmed`: `push_not_unconfirmed`. Other outcome: `outcome_invalid`. `delivered`: `state = delivered`, `delivered_at = now`, `via = pilot`, `error` empty. `resend`: `state = pending`, `error` empty, `created_at = now` (the late alert counts again), `unconfirmed_at` empty.

**RG-221-6 Views.** `push list` rows: `state` may be `unconfirmed`; new `unconfirmed_at` (ms text, empty otherwise). `session list` rows: new `unconfirmed_replies` (integer).

## Scenarios

- S-1 fake tool exit 0 then no answer within the timeout, resume of a pending push: push `unconfirmed`, session `stopped`, not lost; three more ticks: the tool log holds one call.
- S-2 same with 1 MiB + 1 output.
- S-3 `resolve resend` then a tick: a second call (the pilot's decision). `resolve delivered`: no call, state `delivered`.
- S-4 `resolve` on a `pending` push: `push_not_unconfirmed`.
- S-5 non-zero exit on resume stays `resume_failed` with `attempts + 1`.
