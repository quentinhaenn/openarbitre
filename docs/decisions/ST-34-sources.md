# Decision ST-34: sources and reconciliation

- Date: 2026-12-05 · Story: ST-34 · Sources: `.ctdd/stories/ST-34/` (specs v3, archi, plan v3).
- Status: adopted. Code comments point here; this file holds the *why*.

## Shape

`core/source.rs` is pure (`reconcile_source`, `gesture_status`, `candidates`, `question_ops`, `answer`). `arbitre-sources` does the I/O (`forge.rs`: `gh`; `refresh.rs`: which objects, in what order, how many). `cli/wiring/sources.rs` loads, calls both, writes. Deviation from the cadre plan wording: "`arbitre_sources::refresh`" is only the I/O half; ST-36 calls the action `source refresh` (or `wiring::sources::run`), because `arbitre-sources` must not know the agents records.

## D-3: who closes a gesture

The frozen `may_set_status` refuses a source on a module-created item. The run applies the status change as `Actor::Module("agents")` with `Author::System` and records "closed by github, forge version v" in `arbitre/source/g:<id>` and in the signal. No frozen amendment; item history shows `module:agents`, the fact carries the truth. Rejected: opening `may_set_status` to every source.

## D-5: when it runs

Only the action `source refresh` starts a run. A read (`source status`, `item list`) never calls the forge and never writes; it returns `due` (a verifiable active gesture has a reading older than `sources.max_age`) and the reading age. ST-36's page calls the action when `due`, at most every `max_age / 2`. A mutex-and-generation guard in `serve/refresh.rs` makes a call during a run wait and return its result; across processes, writes are idempotent. Wrong case tried: guard removed, two requests make 4 forge calls instead of 2.

## D-6: the grouped question

One `pending_decision` (creator `arbitre`, id `source-already-done-<n>`, options `all_done`, `none`) over the gestures the pilot flagged with `source suspect` (by-hand only; the tool never adds one by itself, Q3 (c)). `source suspect` and `source answer` are `pilot_only`: the answer closes the gestures as the pilot, retires the question and clears the flags in one atomic apply (a run never closes anything for the pilot). A run retires the question when no candidate is left.

## Other choices

- **Readings**: one record per object (`o:<kind:locator>`), written only when the object was actually read, so no write at rest. A failed reading replaces the previous one: the gesture is `unknown` at once and the shown age is the failed attempt's, not the last success's (ponytail: add a `last_ok` field if the pilot needs the last good time).
- **CI**: only a passed run closes (Q2 (b), `ForgeObject.passed`); a failed run leaves the gesture active and is not flagged.
- **Alerts** are signals (`source`: `sources`), one per millisecond so ids differ; they follow the apply, so a failed apply leaves none.
- **Serial reads** (ponytail: parallel if the budget ever grows); one source (add a trait when a second lands).
