# ST-131: plan

Full cycle (a submit gate). Owner writes skeleton and red tests per task; one fresh coder makes the epic green. Devil's advocate reviews this plan only.

## T-1 Trace pass
- Rules: RG-131-1, RG-131-2, RG-131-3, INV-131-1
- Files: `crates/ctdd/src/trace.rs`, `crates/ctdd/src/lib.rs`, `crates/ctdd/tests/trace.rs`
- Reuse: `Contract`, `Item`, `Task` from ST-130. Types: `Gap { rule: &'static str, line: usize, id: String }`, `pub fn trace(&Contract) -> Vec<Gap>`, `pub fn trace_attacks(&Contract) -> Vec<Gap>`.
- Red tests (`tests/trace.rs`, contracts built by `extract` from literal text, story `"9"`):
  - `a_fully_traced_story_has_no_gap`: RG-9-1 and INV-9-1 each in one task and one case gives `[]`.
  - `a_rule_in_no_task_is_a_gap_at_its_line`: RG-9-2 at line 5 uncovered gives `[("rule_not_planned",5,"RG-9-2")]`.
  - `an_invariant_in_no_task_is_a_gap`: INV-9-1 at line 4 gives `("invariant_not_planned",4,"INV-9-1")`.
  - `a_rule_without_a_case_is_a_gap`: gives `("rule_without_case",3,"RG-9-1")`; invariant twin gives `invariant_without_case`.
  - `a_task_covering_an_undefined_id_is_a_gap_at_the_task_line`: `- Covers: RG-9-7` on task at line 12 gives `("covers_unknown",12,"RG-9-7")`.
  - `a_case_covering_an_undefined_id_is_a_gap`: same on a CASE.
  - `gaps_are_sorted_by_line_then_rule`: an input giving gaps at lines 9, 3, 3 returns lines `[3,3,9]` with the two line-3 gaps in rule-name order.
  - `an_unresolved_attack_is_a_gap_only_in_trace_attacks`: DA-9-1 with no resolution: `trace` gives `[]`, `trace_attacks` gives `[("attack_unresolved",6,"DA-9-1")]`; an empty `- Resolution:` counts as unresolved.
  - `a_story_with_no_case_reports_every_rule`: two RG and no CASE gives two `rule_without_case`.

## T-2 Wire into the submit
- Rules: AC-2, AC-3
- Files: `crates/agents/src/precheck.rs` (`precheck_sheet`, new `precheck_da`), `crates/cli/src/wiring/agents_chantier.rs` (the da phase calls `precheck_da` where the sheet phase calls `precheck_sheet`, ~line 1144), `crates/cli/src/wiring/agents_chantier_tests.rs`
- Reuse: `Finding`, `found`, the existing refusal path `precheck_failed`.
- Red tests in `crates/agents/src/precheck.rs` tests:
  - `an_invariant_in_no_task_is_refused_at_its_line`: sheet with `**INV-76-1 x**` at line 7 and no task gives `("invariant_not_planned","01_story.md",7)`.
  - `a_rule_without_a_case_is_refused`: `("rule_without_case","01_story.md",1)` for RG-76-1 at line 1.
  - `precheck_da_refuses_an_unanswered_attack`: DA at line 4 gives `("attack_unresolved","05_devil.md",4)`.
  - `the_old_sheets_still_pass`: existing `GOOD` fixture extended with one CASE line passes with `[]` (the fixture gains the case; documented in the test).
  Red wiring test in `agents_chantier_tests.rs`: `a_da_submit_with_an_unresolved_attack_is_precheck_failed` asserts refusal id `precheck_failed` and the finding text containing `attack_unresolved`.

## T-3 Contract file
- Files: `docs/contract/ST-131.md` (new finding ids, add-only to the submit error), `docs/glossary.md` (one line: traceability gap).
- No test.

Closing line for epic E4.1 (ST-130..133): the coder receives the committed skeletons of `crates/ctdd` and agents precheck, all red tests of the four stories, the order ST-130, 131, 132, 133, and "make green, touch no test"; it reads the skeleton and tests only.

Wrong case to try: drop the `INV` loop in `trace`; `an_invariant_in_no_task_is_a_gap` must fail.
