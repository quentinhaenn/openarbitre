# ST-15b: devil's advocate on the plan (phase 4), and how each finding is handled

Pass on `04_plan.md` v1, Full zone. Findings adopted as written, then the pilot's decisions of 2026-12-08 (which override the DA's simplifications: both environments, focusTime, a button) are folded in. Changed: `01` to `04`, `zones.toml`, `state.json`. Rule ids are in `02_specs.md`.

| # | Finding | Handling |
|---|---|---|
| 1 | "Own" was only marker + well-formed key: a copied marker on a foreign event passes | Own = marker AND `id == event_id(key)` AND no `recurringEventId` AND `organizer.self`. One function `is_own`, used by `own_blocks` and by the pre-write guard (RG-ST15B-1, T-2, T-3). |
| 2 | Writes went through the union read closure: any bound account could be hit, even an implicit one | A block is written only to the account explicitly bound to its environment (`implicit == false` in `wiring/calendar.rs::resolve`), and only to that account's `primary`; else `calendar_not_ready`. The write client is built per account, never from the union read closure (RG-ST15B-9, T-4). |
| 3 | A patch or delete between the guard's get and the write can overwrite a colleague's change | `If-Match: <etag>` from the guard's `get` on patch and delete; `412` is `Refused` (skipped, the next run re-reads). `etag` added to the fields read (RG-ST15B-2, 5, T-3). |
| 4 | Delete of an event already gone had no defined guard result | Guard `get` 404/410, or `cancelled` with a matching id: `Ok`, no request sent (RG-ST15B-5). |
| 5 | A `403` rate limit was read as a refusal and the run went on | `403` with reason `rateLimitExceeded` or `userRateLimitExceeded` is `Unreachable` (run stops), like `429` (RG-ST15B-6). |
| 6 | The preview lists titles to any caller | Same visibility as `plan.day` for sessions; a non-pilot caller gets counts only (RG-ST15B-7). |
| 7 | Id alphabet and instants not pinned | base32hex lowercase, no padding; `start`/`end` are whole seconds before writing and stamping; a test each (RG-ST15B-3, T-3). |
| 8 | A binding change strands blocks | Contract doc states it: blocks left on a calendar that is no longer the bound one are not deleted (T-8). |
| 9 | Google behaviours guessed, and T-6 came too late | New **T-0 spike before T-3**, raw `curl`, about 15 min, on a scratch calendar the pilot provides (name to come), **run with the pilot**. Its questions are in `04_plan.md` T-0; its results amend the specs before T-3. |
| 10 | Wrong cases not enumerated | Listed in `02_specs.md` and per task: copied marker on a foreign id, recurring instance, non-organizer: refused, zero requests; 412: skipped; implicit binding: zero writes; 403 rate limit: stopped; block with no environment: refused, zero requests. The `SimAgenda` conformance cases become one shared table run against both adapters (T-4). |
| 11 | Generation-suffix fallback is speculative | Dropped. Restore by `events.update` stays; if T-0 shows restore fails, a re-used key is `Refused` and the contract says so (RG-ST15B-4). |

## Pilot decisions 2026-12-08 folded in
- Both environments are written, each to the primary calendar of the account explicitly bound to it; no binding: `calendar_not_ready`, never a fallback.
- `focusTime` where the account accepts it, plain busy event otherwise, decided per account (T-0 and the API error); the preview says which.
- A button on Today (preview, then apply with Touch ID), not CLI only.
- Primary calendar only; busy, no reminders, `sendUpdates=none`, titles as planned.

## New risk found in this pass (not in the DA list)
A block has no resolvable environment today (`03_architecture.md`, "Environment of a block"): the join plan item to project to environment is not on `main`. Handled by a resolver injected into the action and a per-block refusal; the join itself is open question Q-6 for the pilot. Also: the port (`Block`, `OwnBlock`) needs an add-only `environment` field (ST-15a port change), since `update`/`delete` by id must know which account to talk to.
