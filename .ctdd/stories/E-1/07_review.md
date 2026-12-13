# E-1 — Phase 8 review

## Verdict: APPROVED WITH FIXES

The verifier change is small and correct, and the six case tests pass the focus checks. Keys are built from the variables passed to production. Every case is asserted against a label that does not come from the function under test. The guard is a production result. Only minor findings, plus one spec item missing (R-1). No blocking or major finding.

Checks reviewed (not rerun): fmt, clippy clean; anvil-ctdd 111/111, anvil-agents 446/446, anvil 1570/1572 (2 known `alias` failures, unrelated); `law verify` exit 0 with 96/187/12/41/144/305 distinct cases; mutation demo 10 of 10 FAIL (06_skeleton.md).

## Acceptance criteria

| AC | Status | Notes |
|---|---|---|
| AC-1 | OK | `law verify` exit 0; `laws/agents.law` untouched; spec adds only `\checks` lines; six rules, min 10, Full kept |
| AC-2 | OK | distinct keys; one breaking change per law detected (INV-01 x2, INV-02, INV-03, REF-01 x2, REF-02, REF-03 x2) |
| AC-3 | OK | `verify_blocks_a_vacuous_rule_in_full` (0 of 10), `verify_blocks_nine_distinct_cases`, `verify_blocks_ten_hits_of_one_case`; 10 distinct passes (`fixture(10,10)`) |

## Findings

### R-1 [MINOR, spec item missing] No `ponytail:` ceiling note
- Where: `crates/ctdd/src/rt.rs` `when` (~line 62).
- Story D-4 and the spec require one `ponytail:` line there: a test can still invent distinct keys, the verifier counts identities only. `grep ponytail` finds nothing in `rt.rs` or the test file.
- Fix: add one line above `when`, e.g. `// ponytail: counts distinct keys, cannot prove a key names its case; see 01_story.md D-4.`

### R-2 [MINOR] `current-elsewhere` is, for production, the same input as `none`
- Where: `crates/cli/tests/agents_card_cases.rs`, REF-02 `kinds` (the `current-elsewhere` row).
- The record is stored under the other project, so `map.get(&scoped(project, role))` yields `None`: `gate.check` and `card_accepted` see exactly the `none` observation. It only tests `key::scoped`, a test-side helper. 24 of the 144 distinct keys are not distinct to production. The floor of 10 is met regardless.
- Fix: drop the kind (and the "7" in the story), or put a one-line comment that it guards `scoped`. Production's own lookup by project lives in `agents_card.rs`/`agents_session.rs` (already in `\checks`).

### R-3 [MINOR] Card-data faults in `actions` are covered only by the pre-existing test
- Where: INV-02 and REF-03 labels use `card.actions.contains(a)` (the card's own declaration).
- Adding an action to a card (e.g. `agents.card.accept` to `codeur`) leaves these new tests green. It is caught by `every_card_has_the_values_of_the_sheet_table` (`crates/agents/tests/card.rs:139`, in `\checks`), so `law verify` still fails. A data fault on `mode`, `output`, `question`, `refusal` is caught by the new literals (INV-01 `want`, INV-03 table, REF-03 refusal id/message).
- Fix: add to the PR body one card-data mutation of `actions` showing the FAIL (the demo has only function mutations); no code change.

### R-4 [MINOR] Stale "RED until T-4" comments
- `crates/ctdd/tests/verdict.rs` (3 places), `crates/ctdd/tests/rt.rs` (3), `crates/cli/src/wiring/law_tests.rs` (2: "RED until T-4", "Green already ... kept as the control").
- They are false once merged and a future agent rereads them at every read (AGENTS.md comment rule). Fix: keep `// E-1 RG-E1-x.` and drop "RED until ...".

### R-5 [MINOR] Guards that cannot be false
- INV-01: `when("INV-01", &key, word == want(...))` follows `assert_eq!(word, want(...))`, so it is always true (an invariant with no `\when`, so every case activates; the spec says so). Not synthetic: `word` is the production result. Acceptable; no action.
- INV-03: `named` is asserted from the literal row, then `when` takes the production-side expression. Fine.

### R-6 [INFO] `call.rs`
- `listed_for` is `card_allows` (card.rs:357). Filtering `all` through it then stable-sorting by position in `card.actions` keeps card order. A name listed but absent from `card.actions` sorts last and stays visible, so a leak shows up in INV-02 (`got == declared`) rather than being hidden. No hidden leak; `a_proven_session_lists_exactly_its_cards_actions_in_card_order` still guards order.

### Verifier code
- `rt.rs` validation and `verdict.rs` `BTreeSet` of keys match RG-E1-1..4. A hit with no key cannot be parsed (RG-E1-2). `Line::Hit` always carries `Some(case)`, so `filter_map` over `r.case` equals the distinct hit keys. The variable `hits` now holds a case count: rename to `cases` (cosmetic).
- Tests: literal expected values, exact verdict lines (`1 of 10`, `9 of 10`), panic cases for empty/TAB/LF/CR. "Wrong case tried" is documented (verifier mutation FAIL).

## Ponytail review (over-engineering only)

- `crates/cli/src/mcp/call.rs:L102-115`: shrink: `sort_by_key` with `position(...).unwrap_or(usize::MAX)` rebuilds an order the card already has. The old form `card.actions.iter().filter(|n| listed_for(card, n)).filter_map(|n| all.iter().copied().find(|a| a.name == *n))` is shorter but silently drops a listed name absent from `card.actions`; D-3 chose the sort deliberately to avoid that. Keep.
- `agents_card_cases.rs`: `session_of` plus the `ROLES` const duplicate `CARDS[i].role`: `CARDS.iter().map(|c| c.role)` would remove the 14-line const (keeping the `(role, orchestrates)` table).
- `agents_card_cases.rs` INV-02: the loop re-asserts `card_allows(card, a) == label` for every `a` while REF-03 asserts it again via `check_action`; the second assert can go (one line).
- `verdict.rs`: `mine.clone()` plus the intermediate `hits` binding; use `cases.len()` directly (cosmetic).
- Nothing else to cut: no new trait, helper or dependency beyond the `rt` dev-feature, which the story justified.

net: -17 lines possible.
