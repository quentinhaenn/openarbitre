# E-1 — Make `law verify` meaningful: the agents laws are exercised by real, distinct cases (full cycle)

Full cycle: `crates/ctdd/` (the verifier) and `crates/agents/src/card.rs` (authorization) are Full zones. Everything is Full by omission: no `zones.toml`. Brief: `docs/experiments/2026-12-anvil-vs-engineer.md`, E-1 (bug, S). Baseline at `54cded29`: `anvil law verify` gives `INV-01 ... REF-03 VACUOUS 0 of 10`, exit 1, about 3.5 min.

## Pilot decisions (2026-12-13)

- D-1 Fix both the verifier and the tests. `rt::when` carries a **case key**; the verdict counts **distinct** keys per rule. A repeated observation or a constant synthetic hit counts once. No migration (no users yet).
- D-2 Full cycle; no `zones.toml`.
- D-3 (story session) `laws/agents.law` is untouched (six rules, minimum 10, Full). The `.spec` is regenerated only because the `\checks` lists grow (new tagged tests). No production authorization code changes; a real bug found on the way is an open question, not a fix.

## Need

A green `law verify` must prove the laws were exercised on many different real inputs, not that a counter was incremented ten times.

## Traced facts (verified)

- `rt::when(id, guard)` (`crates/ctdd/src/rt.rs`, feature `rt`) appends `call<TAB>id` and, if `guard`, `hit<TAB>id` to `$LAW_HITS_DIR/hits.tsv`. `verdict::verdicts` counts `Line::Hit` records against `min_activations` and requires every `\example` read.
- Nothing in the agents domain calls `rt::when`: 0 of 10. No crate has `anvil-ctdd` with `rt` as a dev-dependency except the temp crate of `law_tests.rs`. The fixture `GOOD` (`crates/cli/src/wiring/law_tests.rs`) passes with `for _ in 0..10 { when("REF-01", true) }`: a hit has no identity, so any loop passes.
- `law.verify` runs `cargo test -p <crate>` for each crate named in a `\checks` (here `anvil-agents` and `anvil`) and merges the hit files across crates.
- `scripts/lib/graph.py` allows `anvil-agents` to reach only `anvil-core` (any dependency kind, A-9), while `anvil` already allows `anvil-ctdd`. So the generated-case tests live in the **`anvil` crate** (`crates/cli/tests/`), calling the public `anvil_agents::card` API: no graph amendment, no `ci-change`.
- Real inputs available (`card.rs`): `CARDS: [RoleCard; 12]`; per card a `mode`, `actions` (4 to 25 each), `output`, `question`, `refusal` (`role_forbidden`, `setup_forbidden`, `triage_forbidden`); `has_card`, `card_of`, `card_allows`, `listed_for`, `card_accepted(card, stored)`, `check_action`, `CardGate::check(orchestrates, stored)`, `digest`; `launch_args(&LaunchSpec)` in `crates/agents/src/adapters/claude_code.rs`. All pure, all public. `has_card("my-agent")` is false (the card is reached through `orchestrator` + `my:agent`): a legitimate cardless word.
- The existing tagged tests keep running and stay in `\checks`; they just never recorded activations.

## Acceptance criteria

- AC-1 `anvil law verify` exits 0 on the candidate; six rules, minimum 10 each, tags, Full rigor unchanged.
- AC-2 Each law is exercised by generated cases on the real functions, with distinct case keys; one behaviour-breaking change per law is detected (recorded for the PR body, not committed).
- AC-3 An unexercised law reports blocking `VACUOUS`; a below-threshold control (9 distinct cases, or 10 hits of one case) blocks; 10 distinct cases pass.

## Specs

**Case key.** `rt::when(id: &str, case: &str, guard: bool) -> bool`. `case` is the identity of the generated case, rendered as text from the loop variables (`planner|agents.report`). Hit lines become `hit<TAB>id<TAB>case`; `call<TAB>id` and `example<TAB>id<TAB>index` are unchanged (an example is already identified by its index).

- **RG-E1-1** `when` writes `hit\t<id>\t<key>` when `guard` holds and `call\t<id>` always; `<key>` is `case` escaped injectively: `\` to `\\`, TAB to `\t`, LF to `\n`, CR to `\r` (one physical line, no two cases collide). An empty `case` panics (`when: empty case key`): a key must name its case. `when` still returns `guard`.
- **RG-E1-2** `records` parses `hit` as exactly three fields with a non-empty id and key (`Record.case: Option<String>`, `Some` for `Hit` only). A two-field `hit` (old format) or an empty key is `record_malformed`, never counted.
- **RG-E1-3** `verdicts` counts, per rule, the number of **distinct** `case` values among its `Hit` records and compares it with `min_activations`. `detail` keeps the shape `<n> of <min>` (n = distinct cases); on success `<n> cases`. Ten hits of one key give `1 of 10`.
- **RG-E1-4** (AC-3) Under `Full`: a rule whose tagged tests never call `when` is `VACUOUS` blocking `0 of 10`; 9 distinct cases is `VACUOUS` blocking `9 of 10`; 10 hits of one key is `VACUOUS` blocking `1 of 10`; 10 distinct cases is `PASS`. `law verify` exits non-zero for the first three.
- **RG-E1-5** (AC-1, AC-2) New tests `crates/cli/tests/agents_card_cases.rs`, one per rule, each tagged `// CTDD: <id>, RG-E1-5`, call the real function over generated cases and record `rt::when(id, key, guard)` with the key built from the loop variables. Per rule (counts computed from the table; U = every card action plus `agents.card.accept`, `agents.card.list`, `no.such.action`, so foreign and unknown actions exist):

  | Rule | Guard of `when` (activation) | Cases (key) | Distinct activations | Asserted when the guard holds |
  |---|---|---|---|---|
  | INV-01 | invariant, no `\when`: each card whose launch is built | card (`role`) | 12 | `launch_args(LaunchSpec{mode: card.mode, ..})` has `--permission-mode` followed by `auto` or `dontAsk` and no `default` |
  | INV-02 | `listed_for(card, action)` (the antecedent) | card x action (`role\|action`) | every (card, listed action) pair, over 100 | `card_allows(card, action)`; also for the unlisted pairs `listed_for == card_allows` (control, no activation) |
  | INV-03 | each card | card (`role`) | 12 | `output` and `question` are in `actions` |
  | REF-01 | `!has_card(word)` | role words: the 12 card names each mutated three ways (upper case, `-x` suffix, leading space) plus `coder`, `developer`, `x`, `my-agent`, `` (empty is a word here, key `<empty>`) | about 40 | `CardGate{word, project}.check("", Some(any digest))` is `Err(id role_has_no_card)` with message `no role card for <word>`; the card table digests and the stored value are unchanged afterwards |
  | REF-02 | `!card_accepted(card, stored)` | card x stored kind x project: `none`, `empty`, `other card's digest`, `stale (last hex digit changed)`, `upper-cased`; projects `unassigned`, `bulq`, `anvil`, from a small per-project acceptance map (accept in one project, launch in another gives `none`) | 12 x 5 x 3 = 180 | `check` is `Err(id permissions_not_accepted)` naming role and project; table and map unchanged. Control (no activation): the current digest accepted for that project returns `Ok(card)` |
  | REF-03 | `!card_allows(card, action)` | card x action in U not on the card (`role\|action`) | 12 x (\|U\| minus own), several hundred | `check_action` is `Err` with the card's own `refusal` id (`role_forbidden`, `setup_forbidden`, `triage_forbidden`) and the card's message; an allowed action is `Ok` (control) |

  No rule has fewer than 10 real distinct cases (INV-01 and INV-03 have exactly the 12 cards: fewer than 10 would stay VACUOUS, which is the intended behaviour). The suite needs no proptest: the real domain is enumerable.
- **RG-E1-6** The `\checks` of each rule gain the new tests (`rust:anvil::tests::agents_card_cases::<fn>`); the existing checks stay. `laws/agents.spec` is regenerated by `anvil law compile`; `laws/agents.law` is byte-identical.
- **RG-E1-7** (AC-2) Demonstration, not committed: in a scratch copy, one behaviour-breaking change per law, `cargo nextest run -p anvil --test agents_card_cases` fails on the matching test, and `anvil law verify` reports `FAIL` for the rule. Mutations (card.rs or claude_code.rs): INV-01 `Mode::Auto` printed as `default`; INV-02 `listed_for` always true; INV-03 one card's `output` set to an action outside its list; REF-01 `card_of` falls back to the first card; REF-02 `card_accepted` becomes `stored.is_some()`; REF-03 `check_action` returns `Ok` whenever the card has actions. Output pasted in the PR body.
- **RG-E1-8** Docs: `.ctdd/cadre/ctdd-lang/lang.md` 7.2 (`law::when(id, case, guard)` with the check example, the distinct-case rule and the key format), the files table (the hit-file row: `hits.tsv`, lines `call`, `hit` with case, `example`; it still says `target/law-hits/*.jsonl`), 9.2 (`VACUOUS`: distinct cases under the minimum), L-4 side note; decision recorded in the PR body.

Ceiling (`ponytail:` in `rt.rs`, one line): a test can still invent distinct keys (`format!("{i}")`); the verifier counts identities, it cannot prove the key is derived from the case. The phase-8 review reads the keys; RG-E1-5 builds them from the loop variables and the review checks that. Runtime: the new tests are pure and take well under a second; `law verify` stays dominated by the cargo builds.

## Architecture

- `crates/ctdd/src/rt.rs`: `when` takes the case and escapes it; `crates/ctdd/src/verdict.rs`: `Record.case`, `records` (three fields), `verdicts` (distinct count via a `BTreeSet`). Nothing else in `ctdd` reads hits.
- Only `crates/cli/src/wiring/law_tests.rs` (fixtures as source strings) and `crates/ctdd/tests/{rt,verdict}.rs` call these today.
- `crates/cli/Cargo.toml`: `anvil-ctdd = { path = "../ctdd", features = ["rt"] }` under `[dev-dependencies]` (features unify only for test builds; the shipped binary is unchanged). `Cargo.lock` unchanged.
- New file `crates/cli/tests/agents_card_cases.rs`; no helper outside it (a local `fn cases()` per rule).

## Plan

Tests first, then a fresh coder (`docs/decisions/tests-first-coder.md`). `SS` = story session, `C` = fresh coder (Haiku), never touching a test.

- **T-1 Skeleton (SS)**: `rt::when(id, case, guard)` with the old body (case ignored); `Record.case` field set to `None`; `verdicts` and `records` unchanged. Everything compiles. Rules RG-E1-1..3. Files: `crates/ctdd/src/{rt,verdict}.rs`.
- **T-2 Red tests, ctdd (SS)**: `crates/ctdd/tests/verdict.rs` (update `rec`/`hits` helpers: distinct keys; 10 distinct Pass; 9 distinct Vacuous `9 of 10`; 10 identical Vacuous `1 of 10`; old two-field and empty-key `hit` malformed; three-field parsed with key); `crates/ctdd/tests/rt.rs` (the hit line is `hit<TAB>id<TAB>key`; a key with TAB, LF, CR and `\` stays one line and two keys differing only by a tab and a space differ; empty key panics). Red now: the distinct count, the format, the malformed lines, the escape. RG-E1-1..3.
- **T-3 Red tests, verify (SS)**: `crates/cli/src/wiring/law_tests.rs` fixtures move to the key API: `GOOD` = 10 distinct keys (`REF-01` loop over ten discounts), new `REPEAT` (10 hits of one key), `NINE` (9 distinct), `NEVER` (tagged test never calls `when`); tests `verify_passes_ten_distinct_cases`, `verify_blocks_ten_hits_of_one_case`, `verify_blocks_nine_distinct_cases`, `verify_blocks_a_rule_never_exercised`, each asserting the verdict line and `law_verify_failed`. Red now: REPEAT and NINE (counted as 10 / 9 hits; REPEAT passes today). RG-E1-4. Reuse `rt_repo`, `verify`, `lines`.
- **T-4 Verifier (C)**: make T-2 and T-3 green: escape and write the key in `rt.rs`; parse three fields and count distinct keys in `verdict.rs`. RG-E1-1..4. Brief: touch only the two `src` files; existing helpers `alloc::collections::BTreeSet`.
- **T-5 Generated-case tests (SS)**: `crates/cli/tests/agents_card_cases.rs` (RG-E1-5 table, six tests) and the `rt` dev-dependency. They compile against T-1 and pass once T-4 lands (production code is correct); their power to fail is shown by T-7. Reuse `anvil_agents::card::{CARDS, card_of, has_card, card_allows, listed_for, card_accepted, check_action, CardGate, digest}`, `anvil_agents::adapters::claude_code::launch_args`, `anvil_agents::launcher::LaunchSpec`; the patterns of `crates/agents/tests/card.rs`.
- **T-6 Docs and spec (C)**: lang.md edits (RG-E1-8); run `anvil law compile` (new `\checks`), commit `laws/agents.spec`; `git diff laws/agents.law` empty. RG-E1-6, 8. Then run `anvil law verify`: expect six PASS, exit 0 (AC-1); paste the output.
- **T-7 Mutation demo (SS)**: a scratch `git worktree` outside the repository, one mutation at a time (RG-E1-7), tagged tests and `law verify` run each time, outputs kept for the PR body; worktree removed. Also once: break `verdicts` (count hits, not distinct keys) in the scratch copy and watch the T-2 and T-3 tests fail ("wrong case tried").
- **T-8 Local checks (SS)**: `cargo fmt --check`; `cargo clippy -p anvil-ctdd -p anvil --all-targets --all-features -- -D warnings`; `cargo nextest run -p anvil-ctdd --all-features`; `cargo nextest run -p anvil --all-features` (or the touched files); `cargo test --doc -p anvil-ctdd` if it has doctests; `anvil diff summarize` before the push.

Red at skeleton time: T-2 (distinct count, format, malformed, escape) and T-3 (REPEAT blocks, NINE blocks). Green at skeleton time: NEVER, the six T-5 tests (their guard is the production code, correct).

## Questions for the pilot

- Q-1 REF-01 and REF-02 "state unchanged" is asserted on the pure gate (tables and inputs unchanged) because `CardGate::check` has no store; the store-unchanged assertion on a real launch stays in the existing single-case wiring tests (`agents_session.rs` 1122 and 1145). Recommended: keep as is (a launch through `launch_of` per case is heavy and would slow `law verify`). Say if you want one real launch per case anyway.
- Q-2 A test can still forge distinct keys; the ceiling is documented and left to the phase-8 review. Recommended: accept (a stronger proof needs the verifier to run the guard itself, an out-of-scope redesign).
