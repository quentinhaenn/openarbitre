# E-1 — Make `law verify` meaningful: the agents laws are exercised by real, distinct cases (full cycle)

Full cycle: `crates/ctdd/` (the verifier) and `crates/agents/src/card.rs` (authorization) are Full zones. Everything is Full by omission: no `zones.toml`. Brief: `docs/experiments/2026-12-anvil-vs-engineer.md`, E-1 (bug, S). Baseline at `54cded29`: `anvil law verify` gives `INV-01 ... REF-03 VACUOUS 0 of 10`, exit 1, about 3.5 min.

## Pilot decisions (2026-12-13)

- D-1 Fix both the verifier and the tests. `rt::when` carries a **case key**; the verdict counts **distinct** keys per rule. A repeated observation or a constant synthetic hit counts once. No migration (no users yet).
- D-2 Full cycle; no `zones.toml`.
- D-3 (pilot, after the devil's advocate) Production `tools/list` (`crates/cli/src/mcp/call.rs`, `list`) filters through `anvil_agents::card::listed_for(card, name)` instead of re-filtering `card.actions` by hand, keeping card order. Authorization code, Full zone, minimal diff. INV-02 cases then drive the real `tools/list` for all 12 cards.
- D-4 (pilot) No real launch per case (Q-1 accepted); hollow "unchanged" assertions on constant tables dropped; the forged-key ceiling is a `ponytail:` note: every key is built from the same variables passed to production and backed by an independent expected label (Q-2 accepted).
- D-5 (story session) `laws/agents.law` is untouched (six rules, minimum 10, Full). The `.spec` is regenerated only because the `\checks` lists grow. Apart from D-3, no production code changes; a real bug found on the way is an open question.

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

- **RG-E1-1** `when` writes `hit\t<id>\t<key>` when `guard` holds and `call\t<id>` always, and returns `guard`. An empty `case`, or one containing TAB, LF or CR, panics (`when: bad case key`): keys are built from identifiers, so no escaping (it can come if a real key ever needs those characters).
- **RG-E1-2** `records` parses `hit` as exactly three fields with a non-empty id and key (`Record.case: Option<String>`, `Some` for `Hit` only). A two-field `hit` (old format) or an empty key is `record_malformed`, never counted.
- **RG-E1-3** `verdicts` counts, per rule, the number of **distinct** `case` values among its `Hit` records and compares it with `min_activations`. `detail` keeps the shape `<n> of <min>` (n = distinct cases); on success `<n> cases`. Ten hits of one key give `1 of 10`.
- **RG-E1-4** (AC-3) Under `Full`: a rule whose tagged tests never call `when` is `VACUOUS` blocking `0 of 10`; 9 distinct cases is `VACUOUS` blocking `9 of 10`; 10 hits of one key is `VACUOUS` blocking `1 of 10`; 10 distinct cases is `PASS`. `law verify` exits non-zero for the first three.
- **RG-E1-5** New tests `crates/cli/tests/agents_card_cases.rs` (no `required-features`: verify runs `cargo test -p anvil` without `--all-features`; outcome ids `rust:anvil::tests::agents_card_cases::<fn>`), one per rule, tagged `// CTDD: <id>, RG-E1-5`. **Every generated case carries an expected label derived from how the generator built it, never from the function under test** (D-4). On EVERY case, activated or not, the test asserts production equals the label (result, refusal id and message), then calls `rt::when(id, key, production_guard)`: the activation comes from production, so a flipped guard fails the test instead of removing cases. The key is built from the same variables passed to production. U = every card action plus `agents.card.accept`, `agents.card.list`, `no.such.action`.

  | Rule | Case, label (generator) | Production called | Key | Activation (guard) | Distinct activations |
  |---|---|---|---|---|---|
  | INV-01 | card x max_budget_usd (`Some`/`None`) x prompt (`Some`/`None`) x model (`Some`/`None`), spec built as production does (`tools: card.tools`, `prompt: launch_prompt(card, p)`); label: the mode word from the sheet table literal per role (`auto` or `dontAsk`), `--permission-mode` present exactly once | `launch_args` | `role\|budget\|prompt\|model` | every case (invariant, no `\when`) | 12 x 8 = 96 |
  | INV-02 | card x action in U; label `card.actions.contains(a)` (the card's declaration) | the real `tools/list` of a proven session of each card (12 MCP sessions, helpers of `crates/cli/tests/agents_card.rs`: `session_as`, `client`, `listed`; every module enabled first, as agents_card.rs:93-95 does for two, since the listing holds only enabled modules; my-agent reached as `("orchestrator", "my:agent")`, plain orchestrator as `acme`), plus `card_allows` | `role\|tool` | the name appears in the real listing | over 100 (every listed pair); each non-listed name asserted absent |
  | INV-03 | card; label: literal `output`/`question` per role (as `every_card_has_the_values_of_the_sheet_table`) | `card.output`/`card.question` against `card.actions` | `role` | each card | 12 |
  | REF-01 | role word cardless by construction: the 12 names mutated (upper case, `-x` suffix, leading space) plus `coder`, `developer`, `x`, `my-agent`, empty (key `<empty>`); control: the plain card words except `my-agent` (`has_card("my-agent")` is false) | `CardGate{word, project}.check("", Some(d))`, `has_card` | `word` | `!has_card(word)` | about 40 |
  | REF-02 | card x kind: `none`, `empty`, `other` (another card's digest), `stale` (last hex digit changed), `upper` (upper-cased; the generator asserts `variant != digest(card)` first) are not accepted; `current` is accepted; acceptance map keyed by the real `anvil_agents::key::scoped(project, card.role)`, so `current in another project` is an explicit seventh kind, labelled refused (the only case that detects a `scoped` ignoring the project); projects `unassigned`, `bulq` | `CardGate::check`, `card_accepted` | `role\|kind\|project` | `!card_accepted(card, stored)` | 12 x 7 x 2 = 168 cases, 144 activations (`current` in its own project is accepted: no activation) |
  | REF-03 | card x action in U; label refused iff `!card.actions.contains(a)`; expected id `card.refusal` and message pattern per refusal id | `check_action`, `card_allows` | `role\|action` | `!card_allows(card, action)` | several hundred |

  Refusals are asserted as `Err(id, message)` equal to the label; labelled-accepted cases as `Ok`. No "table unchanged" assertion (constant data). No proptest: the domain is enumerable, and no rule has fewer than 10 real distinct cases.
- **RG-E1-6** The `\checks` of each rule gain the new tests (`rust:anvil::tests::agents_card_cases::<fn>`); the existing checks stay. `laws/agents.spec` is regenerated by `anvil law compile`; `laws/agents.law` is byte-identical.
- **RG-E1-7** (AC-2) Demonstration, not committed: in a scratch worktree, one change per law; the tagged test and `anvil law verify` are run each time and pasted in the PR body. Each is expected to be **FAIL** (a test fails on the label), never PASS or VACUOUS-with-green:

  | Rule | Mutation | Why FAIL |
  |---|---|---|
  | INV-01 | `launch_args`: `Mode::Auto` printed `default` (second run: `--permission-mode` dropped when `tools` is `Some`, the `dontAsk` cards setup and inbox-triager) | label `auto` differs on the Auto cases; the dropped flag fails "present exactly once" on the `dontAsk` cards |
  | INV-02 | `listed_for` always true | the real `tools/list` shows names the label says are not the card's (the filter uses `listed_for`, D-3) |
  | INV-03 | one card's `output` set outside its `actions` | the literal label differs |
  | REF-01 | `card_of` falls back to the first card (second run: `"coder" => "codeur"`) | cardless words get a card or another id: result differs from the label on every affected word |
  | REF-02 | `card_accepted` becomes `stored.is_some()` | `empty`, `other`, `stale`, `upper`, `current in another project` are labelled refused, production accepts |
  | REF-03 | `check_action` returns `Ok` whenever the card has actions (second run: `card_allows` lets one extra action through) | the label says refused on the foreign actions |

  Also once in the scratch copy: `verdicts` counts hits instead of distinct keys; the T-2 and T-3 tests fail.
- **RG-E1-8** Docs: `.ctdd/cadre/ctdd-lang/lang.md` 7.2 (`law::when(id, case, guard)` with the check example, the distinct-case rule and the key format), the files table (the hit-file row: `hits.tsv`, lines `call`, `hit` with case, `example`; it still says `target/law-hits/*.jsonl`), line 248 (`target/law-hits/`), line 252 (a backend's `when(id, case, guard)` writes the same lines, not JSON), 9.2 (`VACUOUS`: distinct cases under the minimum), L-4 side note; decision recorded in the PR body.

Ceiling (`ponytail:` in `rt.rs`, one line): a test can still invent distinct keys (`format!("{i}")`); the verifier counts identities, it cannot prove the key names the case. Mitigation (D-4): each key is built from the variables passed to production and every case is asserted against an independent label; the phase-8 review checks both. Runtime: the new tests are pure and take well under a second; `law verify` stays dominated by the cargo builds.

## Architecture

- `crates/cli/src/mcp/call.rs` `list`: for a card, `all.iter().filter(|a| listed_for(card, &a.name))` ordered by position in `card.actions` (card order kept); nothing else changes.
- `crates/ctdd/src/rt.rs`: `when` takes the case and validates it; `crates/ctdd/src/verdict.rs`: `Record.case`, `records` (three fields), `verdicts` (distinct count via a `BTreeSet`). Nothing else in `ctdd` reads hits.
- Callers today: `crates/cli/src/wiring/law_tests.rs` (fixtures as source strings) and `crates/ctdd/tests/{rt,rt_off,verdict}.rs`.
- `crates/cli/Cargo.toml`: `anvil-ctdd = { path = "../ctdd", features = ["rt"] }` under `[dev-dependencies]` (features unify only for test builds; the shipped binary is unchanged). `Cargo.lock` unchanged.
- New file `crates/cli/tests/agents_card_cases.rs`; no helper outside it (a local `fn cases()` per rule).

## Plan

Tests first, then a fresh coder (`docs/decisions/tests-first-coder.md`). `SS` = story session, `C` = fresh coder (Haiku), never touching a test.

- **T-1 Skeleton (SS)**: `rt::when(id, case, guard)` with the old body (case ignored); `Record.case` field set to `None`; `records`, `verdicts` unchanged; `rt_off.rs` call updated. Compiles. RG-E1-1..3. Files: `crates/ctdd/src/{rt,verdict}.rs`.
- **T-2 Red tests, ctdd (SS)**: `crates/ctdd/tests/verdict.rs` (helpers `rec`/`hits` with distinct keys; 10 distinct Pass; 9 distinct Vacuous `9 of 10`; 10 identical Vacuous `1 of 10`; two-field and empty-key `hit` malformed; three-field parsed); `crates/ctdd/tests/rt.rs` (line is `hit<TAB>id<TAB>key`; empty key and a key with TAB, LF or CR panic). Red now: distinct count, format, malformed, panics. RG-E1-1..3.
- **T-3 Red tests, verify (SS)**: `crates/cli/src/wiring/law_tests.rs`: `GOOD` = 10 distinct keys; `IDLE` ported to the new signature (kept as the unexercised/guard-false control, `0 of 10`); new `REPEAT` (10 hits of one key) and `NINE` (9 distinct), each asserting the verdict line and `law_verify_failed`. Red now: `REPEAT` (passes today). RG-E1-4. Reuse `rt_repo`, `verify`, `lines`.
- **T-4 Verifier (C)**: make T-2 and T-3 green in `rt.rs` and `verdict.rs` (`BTreeSet` of keys). RG-E1-1..4.
- **T-4b `tools/list` through `listed_for` (C)**: `call.rs` `list` as in Architecture (D-3): `let mut v: Vec<_> = all.iter().copied().filter(|a| listed_for(card, &a.name)).collect(); v.sort_by_key(|a| card.actions.iter().position(|n| *n == a.name).unwrap_or(usize::MAX));` (stable sort, unknown names last; never iterate `card.actions` and never drop names with no position: both hide a leak). The existing `a_proven_session_lists_exactly_its_cards_actions_in_card_order` (`crates/cli/tests/agents_card.rs`) stays green and guards the order; the leak is covered by T-5 INV-02. RG-E1-5 (INV-02). Brief: file `crates/cli/src/mcp/call.rs`; helper `anvil_agents::card::listed_for`.
- **T-5 Generated-case tests (SS)**: `crates/cli/tests/agents_card_cases.rs` (RG-E1-5 table, six tests) and the `rt` dev-dependency in `crates/cli/Cargo.toml`. Reuse `anvil_agents::card::*`, `anvil_agents::key::scoped`, `launch_args`, `LaunchSpec`, `launch_prompt`, and for INV-02 the helpers of `crates/cli/tests/agents_card.rs` (`mod support`). Green once T-4 and T-4b land; their power to fail is shown by T-7.
- **T-6 Docs and spec (C)**: lang.md edits (RG-E1-8); `anvil law compile`, commit `laws/agents.spec`; `git diff laws/agents.law` empty; `anvil law verify` expects six PASS, exit 0 (AC-1), output pasted. RG-E1-6, 8.
- **T-7 Mutation demo (SS)**: RG-E1-7 table in a scratch `git worktree` outside the repository, one mutation at a time, outputs kept for the PR body, worktree removed; plus the verifier break once ("wrong case tried").
- **T-8 Local checks (SS)**: `cargo fmt --check`; `cargo clippy -p anvil-ctdd -p anvil --all-targets --all-features -- -D warnings`; `cargo nextest run -p anvil-ctdd --all-features`; `cargo nextest run -p anvil --all-features`; `anvil diff summarize` before the push.

Red at skeleton time: T-2 (distinct count, format, malformed, panics) and T-3 (`REPEAT`). Green at skeleton time: `IDLE`, `NINE` (9 hits, still under 10), the six T-5 tests (production is correct).

## Questions for the pilot

None open: Q-1 and Q-2 are settled (D-4).
