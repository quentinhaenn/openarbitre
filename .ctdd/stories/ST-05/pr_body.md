## ST-05: the planning extension of the item (`arbitre plan`)

New crate `arbitre-plan` (no_std, depends on core only): module `plan` with `add`, `edit`, `done`, `delete`, `reopen`, `list`, `show`. One registration line in `crates/cli/src/modules.rs`, one dependency line, one sentence in CONTRIBUTING ("Adding a module"), README.

### Trade-offs and where to find them
- **No `wiring/plan.rs`** (P-1): `Plan` implements `Module<S: Store>` in the crate. `lib.rs` has a ~15-line copy of `map_store` (archi: a third copy calls for a core helper).
- **Item ids** (`new_id`, lib.rs): the foundation's generated id shares its first 32 characters (device), which would make every 4-character prefix ambiguous. `plan` passes its own id: FNV-1a hash prefix, then device and time. Stable across store copies (conformance check 5). Ceiling: two adds in the same millisecond collide (refused `item_invalid`).
- **done -> deleted** (`set_status`): core refuses it. Done in one apply as `SetStatus(Active)` then `SetStatus(Deleted)`. Follow-up for ST-A1: allow the transition (plan P-7).
- **Edit of a done item** (`check_edit`): refused by the module only; core `Update` does not check status (plan P-6).
- **Extension record** always written whole (P-5) and only when it changes; an item without record reads with defaults, a read never writes.
- **Titles** are not stripped of control characters (P-10); surfaces escape.

### Wrong case tried
`d < today` -> `<=` (3 tests fail), commitment default 60 -> 61 (4), proposed duration following the type change always (2), creator check removed (2), duration bound 2400 -> 2401 (2).

### Tests
plan crate: 22; CLI acceptance: 7; conformance runs on `plan`. Mutation suspended: catch-up on `crates/plan/src/item.rs`, `crates/plan/src/lib.rs`.
