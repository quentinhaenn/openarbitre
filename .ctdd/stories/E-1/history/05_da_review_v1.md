# E-1 — Devil's advocate (phase 5, iteration 1)

**Verdict: BLOCKED.** The verifier half (RG-E1-1..4, T-1..T-4) holds. The generated-case half (RG-E1-5, T-5, T-7) does not yet prove AC-2: for three refusals the activation guard is the function under test, with no independent expected value. A fault that flips the guard removes cases without failing anything, and the sheet's own REF-02 mutation would pass. F-1 to F-4 change only the sheet (T-5, RG-E1-5, RG-E1-7). Re-review after that should be short.

## Findings

**F-1 (blocking). A guard taken from the function under test, with no expected value, hides the faults it should catch.**
Evidence: RG-E1-5 table. REF-01 guard `!has_card(word)`, REF-02 `!card_accepted(..)`, REF-03 `!card_allows(..)`. The assertion runs only when the guard holds (card.rs:302, 357, 347).
- REF-02 with the sheet's mutation `card_accepted = stored.is_some()`: the `none` kind still activates for 12 cards x 3 projects, which is 36 distinct cases. The test passes and the verdict is PASS. **Not detected.**
- REF-01 with `card_of` falling back to the first card: zero activations, so the test passes and the verdict is VACUOUS, not the FAIL the sheet claims. With a targeted alias (`"coder" => "codeur"`), the other ~39 words still activate and the verdict is PASS. **Not detected.**
- REF-03 with `card_allows` letting one extra action through: that pair stops activating, `check_action` agrees with it, and the verdict is PASS.

Fix: every generated case carries an **expected label from how it was built**, never recomputed with the production function:
- REF-01: the word is cardless by construction.
- REF-02: `none`, `empty`, `other`, `stale` and `upper` are not accepted; `current` is accepted.
- REF-03 and INV-02: `card.actions.contains(&a)`, which is the card's declaration (RG-192-13).

On **every** case, activated or not, assert that the production result equals the label. Then call `when(id, key, production_guard)`. The activation still comes from production, and a flipped guard now fails the test.

**F-2 (major). INV-02 exercises a function that production never calls.**
Evidence: `listed_for` (card.rs:352) has no caller outside tests. The real `tools/list` filter is `mcp/call.rs:96-104`, which walks `card.actions` directly.
- A real listing leak goes unseen. Example: the `Stale`/`NoCard` path showing everything, or a filter change.
- A fault placed in `listed_for` changes no real behaviour.

Fix: the INV-02 generated test drives the real `tools/list` for all 12 cards, through the existing helpers of `crates/cli/tests/agents_card.rs` (`session_as`, `client`, `listed`, `mod support`). The guard is "this name appears in the real listing", the key is `role|tool`, and the test asserts `card_allows` and the declared label. This costs 12 MCP spawns, a few seconds.

Open question Q-3 for the pilot: the law resolves `listed_for` to dead code. Option (a): `call.rs` filters with `listed_for`, a one-line change that is outside D-3. Option (b): keep the code as is and note the gap.

**F-3 (major). INV-01 gives 12 keys but only 2 distinct inputs.**
Evidence: `LaunchSpec { mode: card.mode, .. }` differs only by mode (claude_code.rs:91-128). That repeats the same observation, which the brief rules out. It also misses a fault that depends on other spec fields, for example `--permission-mode` dropped when `tools` is `Some`.

Fix: build the spec the way production does (agents_session.rs:1205-1221): `tools: card.tools`, `prompt: launch_prompt(card, p)`. Vary `sandbox`, prompt `Some`/`None` and `model` `Some`/`None`. The key is `role|sandbox|prompt|model`. Assert that `--permission-mode` appears exactly once and that its value is the card's mode word (`Auto` gives `auto`, `DontAsk` gives `dontAsk`), not just "not `default`".

**F-4 (major). The project axis of REF-02 runs through the test's own map.**
Evidence: `card_accepted(card, stored)` takes no project (card.rs:357). Production scopes acceptance with `key::scoped(project, role)` (agents_session.rs:1006-1011). Tripling the cases with a test-local map adds keys but no new production input.

Fix: key the acceptance map by the real `anvil_agents::key::scoped(project, card.role)`. Label "accepted in another project" as refused (F-1). A key that ignores the project then fails. The other option is to drop the axis: 12 x 5 = 60 real cases is enough.

**F-5 (minor). Some "unchanged" assertions are hollow.**
In REF-01 and REF-02, "table digests and stored value unchanged" compares the constant `CARDS` and a local `&str`. Neither can change, and AGENTS.md rejects such tests. Drop them (see Q-1).

**F-6 (minor). The plan misses two callers and doc lines.**
- `crates/ctdd/tests/rt_off.rs:7-8` calls `when(id, guard)` and will not compile.
- lang.md:248 (`target/law-hits/`) and lang.md:252 (a backend's `when(id, guard)` "writes the same JSON lines") need the RG-E1-8 update as well.

Add all three to T-2 and T-6.

**F-7 (minor, ponytail). Panic instead of escaping keys.**
Keys are built by tests from identifiers. Replace the escaping (RG-E1-1) with a panic on an empty key **or** one containing TAB, LF or CR. This needs no escape code, no injectivity test, and nothing in `records`. Escaping can come later, if a real key ever needs one of those characters.

**F-8 (minor, ponytail). `NEVER` duplicates `IDLE`.**
The existing `IDLE` and `verify_blocks_a_vacuous_rule_in_full` (law_tests.rs:93, 140) already give `0 of 10`. Port `IDLE` to the new signature, or drop its `when` call, and keep it as the AC-3 "unexercised" control. Add only `REPEAT` and `NINE`, which means two nested `pricing` builds, a few seconds.

**F-9 (minor). The `upper` kind can equal the current digest.**
For REF-02, an all-digit digest upper-cases to itself, which would mislabel the case. The generator asserts `variant != digest(card)` for each non-current kind before using it.

**F-10 (minor). Write down two test-file details.**
- `agents_card_cases.rs` must have no `[[test]] required-features`: verify runs `cargo test -p anvil` without `--all-features` (law.rs:633).
- Its outcome id is `rust:anvil::tests::agents_card_cases::<fn>` (law.rs:574-577), which is correct.

**F-11 (minor). RG-E1-7 claims the wrong outcomes.**
Without F-1, the REF-01 and REF-03 "allow all" mutations give VACUOUS with the test passing, not FAIL. With F-1 they are FAIL. For each mutation, record the expected verdict (FAIL or VACUOUS) and the test that fails.

## Data faults versus function faults

The generated tests read `CARDS`, so a fault in the data only shows where the law constrains data: INV-03 catches an `output` outside the card's `actions`. A mode cannot be `Default`, since the type has no such variant, so the only live surface for INV-01 is `launch_args` (F-3). For INV-02 and REF-03, adding an action to a card redefines the card and does not break a law. Drift in the table is caught by the existing literal test `every_card_has_the_values_of_the_sheet_table` (crates/agents/tests/card.rs:139).

## Points that hold

- The `anvil` crate placement and the `rt` dev-dependency hold under graph.py A-9.
- Verify merges the hit files of all crates, so the new tests feed it.
- The UI and stored-verdict consumers treat `detail` as free text (laws.test.ts uses `3 hits` only as a fixture).
- The verifier mutation in T-7 is present.
- Runtime: the pure loops take milliseconds and F-2 adds about 12 spawns. Verify stays dominated by cargo builds.

## Pilot questions

- **Q-1: keep as is, but drop the hollow assertions (F-5)**, without one launch per case. "Store unchanged" belongs to the real launch tests (`agents_session.rs`), which are already tagged.
- **Q-2: accept the ceiling.** After F-1, every key names an input whose production result is asserted against a label from the generator. A forged key would still have to pass that assertion. The phase-8 review checks that each key is built from the same variables passed to the production call.
