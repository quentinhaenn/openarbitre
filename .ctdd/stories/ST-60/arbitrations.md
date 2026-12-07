# ST-60 arbitrations

Each item has a reversible default, taken unless Quentin says otherwise.

## A-1: does `why` belong to the deposit key?
- Options: (a) **no: the same request with another `why` is "already deposited", the first `why` stays**; (b) yes: another `why` is another request.
- Default: (a): the key stays that of ST-33 and `gesture.rs` is not touched. Upgrade path: (b) is one line in `Gesture::key` (Full), its own story.

## A-2: how long is `why`?
- Default: 300 characters, one constant in `note.rs`.
