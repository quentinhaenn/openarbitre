# ST-22 trials on Rust OSS repositories (T-11, RG-ST22-T.1)

Shallow clones (`git clone --depth 1 --branch <tag>`) of ripgrep 16.0.0, regex 1.13.2 and tokio 1.54.1. The invariants file of each trial is `trials/<repo>.toml`, copied untracked into the clone's `.arbitre/`. Command: `arbitre diff check` at the clone root, debug build, one run on an idle laptop.

| Repository | Exit | Time | checked_files | Violations | Unreadable | not_checked |
|---|---|---|---|---|---|---|
| ripgrep | 1 | 0.6 s | 83 | 7 (all probe) | 0 | 24 |
| regex | 1 | 1.6 s | 176 | 59 (all probe) | 0 | 54 |
| tokio | 1 | 1.4 s | 771 | 151 | 0 | 40 |

## Classification

- **ripgrep**: `globset-is-below-ignore` holds (0). Probe `ignore` -> `globset`: 7 violations, all true (`crates/ignore/src/gitignore.rs:18` and others import `globset::*`).
- **regex**: `syntax-is-the-bottom` holds (0). Probe `regex_automata` -> `regex_syntax`: 59 violations, all true.
- **tokio**: `probe-util-uses-tokio`: 148 true. `stream-does-not-use-util`: 2 true (`tokio-stream/src/wrappers/{broadcast,watch}.rs` import `tokio_util::sync::ReusableBoxFuture`; my expectation was wrong, not the tool). `util-does-not-use-test`: 1 true (`tokio-util/src/sync/tests/loom_cancellation_token.rs:4` uses `tokio_test`, test-only code, which counts: M-2).
- **False violations: 0.** Unreadable entries: 0 (no tree-sitter-rust lag on these code bases).
- **Limits seen** (`not_checked` `.rs` files): packages with a custom `[[bin]]`/`[lib]` `path` (ripgrep's root package, regex's `regex-cli`, `regex-test`, `fuzz/`; tokio benches and integration crates) are listed, not guessed (archi m-A). Documented in `docs/diff-check.md`.

No fix needed in the reader.
