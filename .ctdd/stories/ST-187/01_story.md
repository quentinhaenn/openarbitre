# ST-187 — A foreign `anvil` on the PATH (light cycle)

## Need

Foundry also ships an `anvil` command. Nothing Anvil runs by itself may call it by mistake, and the pilot gets a short name when the long one is taken.

## Acceptance criteria

1. The git `pre-push` hook runs the binary that installed it, by absolute path, whatever `anvil` the PATH holds. A path with spaces or a quote works.
2. When that binary is gone, the hook says `anvil: not found, decision summary skipped` and the push goes on.
3. `serve install` adds an `alias` field, `ln -s '<binary>' '<binary dir>/anv'`, when the first executable `anvil` on the PATH is not this binary; no field otherwise. It creates nothing.

## Tasks

- T-1: `anvil_diff::hook::script(binary)` replaces the `HOOK` constant; `install(dir, binary)`; caller in `crates/cli/src/wiring/diff.rs` passes `current_exe()` canonicalized (as `serve/mod.rs::install` does).
- T-2: `alias_hint(binary, path_var)` in `crates/cli/src/serve/mod.rs`, wired into `install`.
