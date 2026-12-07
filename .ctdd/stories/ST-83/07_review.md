# ST-83 phase 8: review (also the devil's advocate)

Reviewer: Opus, 2026-12-07. Base: `origin/st-83/memory-sides` at the PR head before these fixes.

## Verdict: APPROVED

`first` / `second` match what `answer` keeps for explicit and edge-based pairs; promotions get empty sides. Contract change is add-only and documented. One documentation inaccuracy fixed, the missing wiring test added.

## Rules

| Rule | Status | Notes |
|------|--------|-------|
| RG-1 `MEMORY_LINE` | OK | `crates/agents/src/session.rs:235`, one line, names `arbitre memory assert` (the real subcommand); literal test `crates/agents/tests/session.rs:357`. |
| RG-2 `first`/`second` per example | OK | `crates/cli/src/wiring/arbitre_memory_vocab.rs:411-427`. |
| RG-3 first = `pair.a` | OK | `answer` drops `pair.b` on `keep_first` (`crates/memory/src/answer.rs:189-193`); `sides` puts `side_ids(pair.a)` in first (`answer.rs:280`). Edge pairs: `side_ids` maps an edge id to both ends, and `answer` retires edge `pair.b`. Now tested through `execute` for both motifs. |
| RG-4 environment only, at most three | OK | `by_scope` filters `scope.environment` (`answer.rs:238`), shared with `examples`: no new read path. |
| RG-5 add-only | OK | `statements` unchanged; `examples` output identical (same ids, same `by_scope`). CONTRIBUTING.md memory line lists the new outputs. |

## Findings

- [BLOCKING checked, none] Side swap. `keep_first` keeps `pair.a`; `first` is built from `pair.a` in `sides` and matched to the example by `partition()` (project + environment), the same key `by_scope` groups on. No mismatch for explicit pairs, edge pairs (single-valued, disjoint) or promotions (`sides` returns empty, wiring falls back to empty lists).
- [MAJOR, fixed] R-1 The per-partition wiring in `question_show` was untested: the PR's test calls `answer::sides` directly. Added `show_first_is_the_explicit_side_keep_first_keeps` and `show_first_is_the_edge_side_keep_first_keeps` (`crates/cli/src/wiring/arbitre_memory_vocab.rs`, tests module): they run `question.list` → `question.show` → `answer keep_first` through `execute` as `UiUser` and assert the literal `first`/`second` against the statement left standing (explicit) or the edge left live (edge). Placed in the wiring tests and not in `crates/cli/tests`: the pilot route needs an open presence window (WebAuthn), and `execute` is what that route calls.
- [MINOR, fixed] R-2 Schema said `first`/`second` are "Of those" (of `statements`), but each side is capped at three on its own: for an edge pair (up to four ends) a side can hold a statement absent from the union `statements`. Description now "The side `keep_first` keeps, at most three." (`arbitre_memory_vocab.rs:201-202`).
- [MINOR, open] R-3 For an edge pair the shared end (the subject) appears in both sides; the UI should show what differs. Note for the UI follow-up after PR #300.
- [MINOR, open] R-4 `question_show` loads the snapshot twice (`examples`, then `sides`). Acceptable at pilot click rate.
- Scope leaks: none new. `question.show` is `pilot_only`; `sides` reads through the same `by_scope` filter as `examples`.

## Fixes after review

- Two wiring tests (above). Wrong case tried: swapping `(a, b)` to `(b, a)` in `question_show`'s `map_or` fails both.
- Schema wording (R-2).

## Checks

- `cargo fmt --check`: clean. `cargo clippy -q --all-targets --all-features -- -D warnings` on `arbitre-memory`, `arbitre-agents`, `arbitre`: clean.
- `cargo test -q --all-features`: `arbitre-memory`, `arbitre-agents` green; `arbitre` green with `--no-fail-fast` (46 binaries ok). The `conformance` binary timed out ("no hang", `support/surfaces/cli.rs:41`) in two of three runs on a loaded machine; it does not touch this diff. The GitHub `ci` check decides.
- ponytail-review: lean, nothing to cut.
