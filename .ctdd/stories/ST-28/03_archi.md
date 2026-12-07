# Architecture: ST-28, what changed between two iterations

Crate `arbitre-diff` (the comparison and the text), plus the CLI wiring of the `diff` module (the action, the line record, the two add-only keys of the stored summary). No new crate, no change to `arbitre-core`, `.github/`, `scripts/`. **No new shared dependency**: `sha2` is already in `[workspace.dependencies]` and is inherited with `workspace = true` (`CONTRIBUTING.md` "Dependencies"); T-1 checks that the boundary check of `scripts/` accepts the line in `crates/diff/Cargo.toml` and, if it does not, falls back to storing the substance text itself (ceiling: larger records, no hash) instead of asking for an amendment.

## Reuse (read before write)
- ST-64: the record `diff/summary/<head>` and its `body` (canonical encoding of the contract), `Summary::{to_value, to_body, from_body}`, the lookup "stored, else computed offline, never stored, never fetched" used by `diff.summary`, the clone resolution of `--pr`, the data-only checkout, `revalidate`, the error constructors. **`diff.delta` calls the same lookup function**; if it is private to `diff.summary`'s handler, T-5 makes it a shared helper (a move, not a copy).
- ST-26: `extract::Decision` (id, summary, files, locations). ST-28 adds one field, `digest`, filled where the decision is built (the fact sets are already in hand there: `extract/mod.rs`, `extract/paths.rs`, `rust/structure.rs` produce the substance lines; no second read of any file).
- ST-27 (merged contract): `Review`, `Review::from_body` (`crates/diff/src/verdict.rs`) and the reading of a PR's `diff/verdict/<PR key>/` records shared with `diff.verdict.list`. ST-28 imports them; it defines no verdict type and reads no file of the branch.
- ST-22 to ST-24: nothing. ST-28 never runs the check.
- The core's `encode` / `Value` (no null, no float): the delta is a `Value`; empty text stands for none (`since`).

## Target changes

| File | Change | Zone |
|---|---|---|
| `crates/diff/src/delta.rs` (new) | `Iteration`, `Entry`, `Delta`, `delta(previous, current, reviews)`, `Iteration::from_summary_body`, refusals of RG-ST28-2 as an error type | Full |
| `crates/diff/src/delta_render.rs` (new) | `render(&Delta) -> String` (RG-ST28-4) | Std |
| `crates/diff/src/extract/mod.rs`, `extract/paths.rs`, `rust/structure.rs` | `Decision.digest` and the substance lines | Std (already, ST-26) |
| `crates/diff/src/line.rs` (new) | `Line` (`heads` list), `append(line, head)`, bounds, decode/encode (RG-ST28-6) | Std |
| `crates/diff/src/summary.rs` | none by this story beyond what ST-26's PR 4 does: `decisions` (with `digest`) rides through `from_body`/`to_body` as an add-only key | Full (existing) |
| `crates/cli/src/wiring/diff_delta.rs` (new) | `diff.delta` handler: input check, lookups, line selection, reviews read from the store, render | Gen |
| `crates/cli/src/wiring/diff.rs` | registers `diff.delta`; `summarize` appends to the line (same `apply`; it stores no `reviews`); `revalidate` reports `line_unreadable` | Gen (ST-64's declaration) |
| `docs/diff-check.md` | "What changed between two iterations": the command, the line, the loss alert, the limits | doc |
| `CONTRIBUTING.md` | glossary rows: iteration, delta, digest, review, line | doc |

## Data flow
`summarize` (ST-64) → extract (digests) → one `apply`: summary record, line record. `delta`: lookup current, choose previous (explicit, else the line), lookup previous → `Iteration` ×2; with `--pr`, the PR's verdict records → `reviews` (`Review::from_body`) → `delta()` → `render()` → output. Every step after the lookups is a pure function.

## Patterns respected
- Pure function in the library, wiring in the CLI (ST-22 onwards); add-only keys on the stored summary (ST-64 D-1); pure read for GET reachability (ST-35 INV-166); one source for zones (not used here); ids opaque (ST-26).
- A deliberate shortcut gets a `ponytail:` comment: the line is a bounded list in one field (ceiling 50 heads, cost of a read-modify-write; upgrade: one record per head with a sequence).

## Classification DDD
| Component | Zone | Rigour |
|---|---|---|
| `delta()` (what is settled, what is stale) | Core | Full; mutation catch-up on `delta.rs` when it resumes |
| digest and substance | Supporting (part of the extractor) | Std |
| `line.rs`, `delta_render.rs` | Supporting | Std |
| wiring, docs | Generic | Gen |

## Dependencies
Internal: ST-26 PR 4 and ST-27 (see the plan; T-1 waits for ST-27's `Review`, T-6 for its reading helper). External: none new.

## Constraints and limits
- **Backward compatibility**: only add-only keys; a stored summary without `digest` stays readable by `diff.summary`, and is refused by `diff.delta` with the reason (cured by `summarize` again).
- **Contract with ST-53/ST-29**: `diff.delta` output keys are add-only; consumers ignore unknown keys.
- **Bounded context**: `delta` knows summaries and reviews, not git, not the store (the wiring reads the records). The only git use is the branch name (`git symbolic-ref`) in the wiring, already a pattern there.
- **Verdicts are not historical**: the reviews are the store's state at the call, so a delta of an old pair shows today's verdicts. Documented limit.
- **Concurrency**: two `summarize` for one branch at once: the line is read-modify-written inside one `apply` per call; last write wins, a lost append only means a missing head in the line (the delta then compares with an older one, or says first). Acceptable and documented; not locked.
- **Record id characters**: `branch:<name>` carries `/`, `:`, `#`; ST-64's `clone/<owner>/<repo>` already uses `/`. T-4 tests the three characters through the store; if refused, ids become hex of the key (readability lost, nothing else).
- **Clock, randomness, network**: none (INV-ST28-1, INV-ST28-7).

## Anti-patterns met
- The ST-26 sheet's "modified is a change of `summary`" cannot satisfy INV-78 (a dependency bumped twice keeps one sentence): corrected by the digest rather than worked around (CONFLIT-A).
- `crates/cli/src/wiring/diff.rs` is 435 lines and growing: the new handler goes in its own file, `diff.rs` only registers it.
