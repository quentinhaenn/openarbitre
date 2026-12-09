# ST-117: devil's advocate (2026-12-09, all decided)

## Blocking (B4)

Locking only the `#[test]` fns by `body_hash` and skeleton leaves everything around them free. A coder can keep every test byte-identical and still change what they prove:

- shadow `assert_eq!` with a local `macro_rules!`;
- add `#![cfg(any())]` so the file compiles to nothing;
- swap the target of a `use ... as` alias;
- edit a helper in `tests/common/mod.rs` or a fixture file.

Decision: lock EVERY top-level item of a locked Rust test file by hash (uses, macros, helpers, inner attributes), plus helper modules and the non-Rust fixtures under `tests/` (SHA-256 of bytes). The only allowed change is a new `#[test]` fn. Red tests: `shadow_macro_is_caught`, `inner_cfg_any_is_caught`, `use_as_swap_is_caught`, `common_helper_edit_is_caught` (and `fixture_edit_is_caught`, `new_helper_fn_is_caught`), each `LockedChanged`.

Scope: Rust only. TypeScript tests cannot be locked; their guard remains the local `git diff` of `tests-first-coder.md`. That decision is amended in this story.

## Also

- Missing literals added: `empty_allowed_allows_nothing`, `deleted_file_outside_is_reported`, `reports_are_sorted_by_path`.
- Wrong-case lines added for T-1, T-2 and T-3.
- `bounds.rs` is Full through `scripts/full-paths.toml` (ST-115 lands first), not by omission.
- Coder B4 Sonnet.
