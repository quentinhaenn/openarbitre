# E-1 — Skeleton and red tests (phase 6)

Sheet: `01_story.md` (N-1..N-4 of the second devil's-advocate pass applied). Tests first, then a fresh coder (`docs/decisions/tests-first-coder.md`).

## Skeleton (no logic)

- `crates/ctdd/src/rt.rs`: `when(id, case, guard)`; the case key is accepted and ignored (old body).
- `crates/ctdd/src/verdict.rs`: `Record.case: Option<String>`, always `None` from `records`; counting unchanged (hits, not distinct cases).
- `crates/cli/Cargo.toml`: dev-dependency `anvil-ctdd` with feature `rt`.

## Tests written

- `crates/ctdd/tests/verdict.rs`, `rt.rs`, `rt_off.rs` (T-2).
- `crates/cli/src/wiring/law_tests.rs`: `fixture(keys, hits)`, `IDLE`, tests `verify_blocks_ten_hits_of_one_case`, `verify_blocks_nine_distinct_cases` (T-3).
- `crates/cli/tests/agents_card_cases.rs`: six tests, one per rule, tagged `// CTDD: <id>, RG-E1-5` (T-5).

## Red now (7), each for the coder's T-4

| Test | Failure today |
|---|---|
| `anvil-ctdd::verdict ten_hits_of_one_case_count_once_and_are_vacuous` | verdict counts 10 hits, not `1 of 10` |
| `anvil-ctdd::verdict a_malformed_record_line_is_skipped_and_reported` | three-field `hit` line not parsed (malformed) |
| `anvil-ctdd::verdict a_hit_without_a_key_or_with_an_empty_one_is_malformed` | two-field and empty-key `hit` accepted or not parsed with a key |
| `anvil-ctdd::rt when_returns_the_guard_and_records` | hit line has no key |
| `anvil-ctdd::rt an_empty_case_key_panics` | no validation |
| `anvil-ctdd::rt a_case_key_with_tab_or_newline_panics` | no validation |
| `anvil::modules::law::tests::verify_blocks_ten_hits_of_one_case` | `law verify` passes ten hits of one case |

## Green now

- `NINE` and `IDLE` verdict controls, `verify_passes_a_rule_exercised_enough`, status/drift tests (`law_tests`).
- The six `agents_card_cases` tests: production is correct. Their power to fail comes from the mutation demo (T-7); the INV-02 `listed_for` mutation only fails once T-4b routes `tools/list` through `listed_for`.

## For the coder

T-4: `rt.rs` and `verdict.rs` only, no test touched. T-4b: `crates/cli/src/mcp/call.rs` `list` as in the sheet (N-1). Guard: `git diff --name-only <start>..HEAD` must list no test file.
