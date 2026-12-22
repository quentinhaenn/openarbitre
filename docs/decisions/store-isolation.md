# A development build never opens the default store

**Date**: 2026-12-22. **Story**: ST-227. **Status**: signed by the pilot (error id, change in `agents_exec.rs`). Contract: `docs/contract/ST-227.md`.

## Why

On 2026-12-22 development builds opened the pilot's real store several times (`.ctdd/cadre/mvp/README.md`, night log). Three causes:

- without `--store` or `ANVIL_STORE`, any build opens the platform default, which is the pilot's store;
- with `--store` alone, the code index was still written beside the default store: `cache_db()` did not see the option;
- unit tests that call the actions in their own process named no store: one opened the default store, others wrote its code index.

A rule given to agents is not a technical guarantee (pilot).

## Decision

1. **One function decides the store**: `store::selected` (`crates/cli/src/store.rs`). The commands, `serve`, `mcp`, the status line, the executor and the code index all use it.
2. **A development build refuses the default**, with the error id `store_not_named` (category `tool_error`, exit 3). "Development" is a build with debug assertions, or a unit test in any profile. Naming the store, the real one included, always works. Top-level help, the help of the foundation and of the modules on by default, and `--version` need no store; a module that is off reports the missing store first.
3. **The code index sits beside the selected store.** Without a location it is a private temporary cache.
4. **Test children name their store**: `cmd()` in `crates/cli/tests/support/mod.rs` sets `ANVIL_STORE` to a store in the test's own directory.

## Hooks (added 2026-12-22)

`ANVIL_STORE` isolates the store, not git. That day a timing loop over the actions of a module, run in a worktree with a throwaway store, called `diff.hook.install`: it rewrote the `pre-push` hook of the whole clone, which the pilot had suspended, for 49 seconds. One push of another session ran it; the real store was refused by rule 2.

**A development build writes a hook only when the file written lies in the system temporary directory** (`hook_development_build`). The real file counts, once every link is followed (`hook::target`), and a link that leads nowhere is refused. The file is then replaced, never written through, so a link put there after the check, or a hard link, is not followed; a hooks directory replaced meanwhile stops the write. It is the file written that counts, not the one the command runs in: worktrees share the hooks of their clone, and `core.hooksPath` can name any place. Tests of the action use an independent repository there.

Limits: a hooks directory replaced by a link in the instant between the check and the write can receive a temporary file, removed at once, and empty directories, which stay; a build with `TMPDIR` set to a parent of a real clone is not stopped, nor is a release build.

**These limits are accepted provisionally** (pilot, 2026-12-22), for the current local setting only. The trust given to `TMPDIR` is not to be widened: any new use of it as a guard needs its own decision.

## Rejected

- Comparing the default path with the pilot's home: a test with its own `HOME` would pass and hide a call that names no store.
- A marker inside the real store: it must be opened to be read.

## Limits

- **A release build still opens the default store**, wherever it was built: that is what the pilot runs. Agents that build one, for a drill or a measure, must name the store.
- With a release build, `--store` as the last word, with no value, falls back to the environment, then reads the default store, before the usage error if there is one (`pre_scan`).
- `scripts/build-ui.sh` ends with `serve install`: run in a worktree that has its own release binary, it copies that interface beside the real store and points the service at that binary. It does not open the store.
- A build made before this change is not protected: rebuild each target directory.
- The guard prevents accidents. It does not stop a program that names the real store.
- The interface's terminal and the executor remove every `ANVIL_*` variable, and sessions started by Anvil are given none for the store. A development build run there names no store, so it is refused; an installed release build opens the default store, even when the interface runs on another one.
