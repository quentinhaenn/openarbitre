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

## `law verify` on this branch (T-6)

`anvil law compile` regenerated `laws/agents.spec` (six `\checks` lines added); `laws/agents.law` is unchanged. `anvil law verify`, exit 0:

```
INV-01 PASS 96 cases
INV-02 PASS 187 cases
INV-03 PASS 12 cases
REF-01 PASS 41 cases
REF-02 PASS 144 cases
REF-03 PASS 305 cases
```

## Mutation demo (T-7)

Scratch git worktree outside the repository, one mutation at a time, reverted after each run; the new tests are `agents_card_cases` (`-p anvil`), the verifier mutation runs `anvil-ctdd` and the `law_tests` verify tests. Detected 10 of 10 (9 mutations of RG-E1-7 plus the verifier break).

| Rule | Mutation | File | Observed (test that fails) |
|---|---|---|---|
| INV-01 | `Mode::Auto => "default"` | `crates/agents/src/adapters/claude_code.rs` `launch_args` | FAIL `inv_01_every_card_launches_in_its_own_mode_word_...` |
| INV-01 | `--permission-mode` dropped when `tools` is `Some` | same | FAIL `inv_01_...` |
| INV-02 | `listed_for` always `true` | `crates/agents/src/card.rs` | FAIL `inv_02_the_real_tools_list_shows_exactly_...`; `law verify`: `INV-02 FAIL rust:anvil::tests::agents_card::a_proven_session_lists_exactly_its_cards_actions_in_card_order` and `REF-03 FAIL ...only_the_actions_of_the_card_pass_and_are_listed`, exit 1 |
| INV-03 | `skeleton` output set to `agents.report` (not in its actions) | `card.rs` | FAIL `inv_03_every_card_names_its_output_and_question_...` |
| REF-01 | `card_of` falls back to the first card | `card.rs` | FAIL `ref_01_a_role_word_without_a_card_...` |
| REF-01 | `("coder", _) => "codeur"` alias | `card.rs` | FAIL `ref_01_...` |
| REF-02 | `card_accepted` becomes `stored.is_some()` | `card.rs` | FAIL `ref_02_a_launch_needs_the_current_digest_...`; `law verify`: `REF-02 FAIL rust:anvil::tests::agents_card::card_list_marks_a_card_accepted_only_for_its_current_digest_in_that_project`, exit 1 (the first failing check is reported) |
| REF-03 | `check_action` returns `Ok` whenever the card has actions | `card.rs` | FAIL `ref_03_an_action_outside_the_card_is_refused_...` |
| REF-03 | `card_allows` lets `no.such.action` through | `card.rs` | FAIL `ref_03_...` and `inv_02_...` |
| verifier | `verdicts` counts hits, not distinct keys | `crates/ctdd/src/verdict.rs` | FAIL `ten_hits_of_one_case_count_once_and_are_vacuous` (ctdd) and `verify_blocks_ten_hits_of_one_case` (law_tests) |

An aside: the first attempt of the REF-01 alias did not compile (wrong pattern); it was fixed and rerun, and the table shows the rerun.
