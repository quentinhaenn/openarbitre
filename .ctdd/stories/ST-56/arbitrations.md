# ST-56 arbitrations

Each item has a reversible default, taken unless Quentin says otherwise.

## A-1: where do the new actions live?
- Options: (a) **a new Std file, `agents_subs.rs`**; (b) `agents_pilot.rs` (Full, so the full cycle).
- Default: (a), with the test that a tick never touches the go. Switch to (b) if the review sees a path to the authorization.

## A-2: sub-steps or `steps`?
- Options: (a) **a separate `sub` field on every form; the `steps` of a by_hand request stay the 2 to 4 things done outside**; (b) reuse `steps`.
- Default: (a): (b) would change the by_hand contract.

## A-3: limits and untick
- Default: 12 sub-steps of 200 characters; a tick can be undone (`done` false); sub-steps cannot be removed (an index never moves).
