# A development build never opens the default store

**Date**: 2026-12-22. **Status**: built; the new error id and the change in `agents_exec.rs` (zone `Full`) wait for the pilot.

## Why

On 2026-12-22 development builds opened the pilot's real store several times (`.ctdd/cadre/mvp/README.md`, night log). Two causes:

- without `--store` or `ANVIL_STORE`, any build opens the platform default, which is the pilot's store;
- with `--store` alone, the code index was still written beside the default store: `cache_db()` did not see the option.

A rule given to agents is not a technical guarantee (pilot).

## Decision

1. **One function decides the store**: `store::selected` (`crates/cli/src/store.rs`). The commands, `serve`, `mcp`, the status line, the executor and the code index all use it.
2. **A development build refuses the default**, with the error id `store_not_named` (category `tool_error`, exit 3). "Development" is `cfg!(debug_assertions)`. Naming the store, the real one included, always works. Help, usage and `--version` need no store.
3. **The code index sits beside the selected store.** Without a location it stays in memory.
4. **Test children name their store**: `cmd()` in `crates/cli/tests/support/mod.rs` sets `ANVIL_STORE` to a store in the test's own directory.

## Rejected

- Comparing the default path with the pilot's home: a test with its own `HOME` would pass and hide a call that names no store.
- A marker inside the real store: it must be opened to be read.

## Limits

- **A release build still opens the default store**, wherever it was built: that is what the pilot runs. Agents that build one, for a drill or a measure, must name the store.
- A build made before this change is not protected: rebuild each target directory.
- The guard prevents accidents. It does not stop a program that names the real store.
- The interface's terminal removes every `ANVIL_*` variable, and sessions started by Anvil are given none for the store. Both are kept: a development build run there names no store, so it is refused.
