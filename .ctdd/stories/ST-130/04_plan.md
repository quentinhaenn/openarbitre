# ST-130: plan

Light cycle. Owner session writes the skeleton (stubs, short docstrings) and the red tests below in one commit; ONE fresh coder then makes them green without touching a test (`docs/decisions/tests-first-coder.md`).

## T-1 Skeleton and types
- Rules: RG-130-1, RG-130-2, INV-130-1
- Files: `crates/ctdd/Cargo.toml`, `crates/ctdd/src/lib.rs`, `crates/ctdd/src/extract.rs`, `Makefile` (add `ctdd:` target)
- Reuse: `crates/agents/src/sheet.rs` (`digits`, `list`) is the starting point, moved not copied.
- Types: `Contract { rules, invariants, cases, attacks: Vec<Item>, tasks: Vec<Task> }`, `Item { id: String, line: usize, covers: Vec<String>, resolution: Option<String> }`, `Task { id, line, covers: Option<Vec<String>>, files: Option<Vec<String>>, symbols: Vec<String>, nature: Nature, reuse: bool, pr: Option<u32> }`, `Nature { Mechanical, Design }`, `ExtractError { Duplicate { id, first, second }, Nature { line, text } }`.
- Red tests: none (stubs `todo!()`); the crate must compile and every test below must fail.

## T-2 Extraction
- Rules: RG-130-1, RG-130-2, RG-130-3
- Files: `crates/ctdd/src/extract.rs`, `crates/ctdd/tests/extract.rs`
- Reuse: T-1 types.
- Red tests (`crates/ctdd/tests/extract.rs`, fixture `FIX` is a 12-line text with RG-9-1 at line 3, INV-9-1 at 4, CASE-9-1 at 5, DA-9-1 at 6, task T-2 at 8):
  - `finds_the_four_item_kinds_with_their_lines`: ids and lines equal `[("RG-9-1",3)]`, `[("INV-9-1",4)]`, `[("CASE-9-1",5)]`, `[("DA-9-1",6)]`.
  - `a_task_reads_every_bullet`: `**T-2 Two** (PR 3)` with `- Covers: RG-9-1, INV-9-1`, `- Files: a.rs, b.rs`, `- Symbols: foo`, `- Nature: mechanical`, `- Reuse: x` gives `pr=Some(3)`, `covers=Some(["RG-9-1","INV-9-1"])`, `files=Some(["a.rs","b.rs"])`, `symbols=["foo"]`, `nature=Mechanical`, `reuse=true`.
  - `rules_is_an_alias_of_covers`: `- Rules: RG-9-1` gives `covers=Some(["RG-9-1"])`.
  - `missing_bullets_are_none_not_empty`: a task with no bullets has `covers=None`, `files=None`, `reuse=false`, `nature=Design`, `pr=None`.
  - `an_id_of_another_story_is_ignored`: `**RG-8-1 x**` with story `"9"` gives `rules == []`.
  - `an_indented_or_quoted_id_is_not_a_definition`: `  **RG-9-2 x**` and `> **RG-9-3 x**` give `rules == []`.
  - `a_duplicate_id_is_refused_with_both_lines`: RG-9-1 at lines 3 and 7 gives `Err(Duplicate{id:"RG-9-1",first:3,second:7})`.
  - `an_unknown_nature_is_refused_at_its_line`: `- Nature: weird` at line 10 gives `Err(Nature{line:10,text:"weird"})`.
  - `a_case_and_an_attack_read_their_bullets`: `**CASE-9-1 c**` followed by `- Covers: RG-9-1, INV-9-1` gives `covers=["RG-9-1","INV-9-1"]`; `**DA-9-1 d**` followed by `- Resolution: pinned in T-2` gives `resolution=Some("pinned in T-2")`; a DA with no bullet gives `None`.
  - `empty_text_gives_an_empty_contract`: `extract("", "9")` equals `Contract::default()`.

## T-3 agents on the crate
- Rules: AC-2
- Files: `crates/agents/Cargo.toml` (dependency `arbitre-ctdd`), `crates/agents/src/precheck.rs`, delete `crates/agents/src/sheet.rs`, `crates/agents/src/lib.rs`, `crates/cli/src/wiring/agents_chantier.rs` (callers of `parse_sheet`, found by grep)
- Reuse: existing `precheck` tests are the net; they must pass unchanged. Red test added: `precheck_sheet_names_the_orphan_rule_line_through_the_crate`, same literal as `a_rule_in_no_task_is_refused_at_its_line` (`[("rule_not_planned","01_story.md",7)]`), written against the new import path so it fails to compile until the move.

Order T-1, T-2, T-3. Checks before pushing: `cargo fmt --check`, `make crate C=arbitre-ctdd`, `make agents`, `make cli`. Mutation suspended (sprint v4.1 note in AGENTS.md; CI off in the refonte).

Wrong case to try after green: make `extract` accept an id of another story; `an_id_of_another_story_is_ignored` must fail.

Coder receives: the committed skeleton, `crates/ctdd/tests/extract.rs`, the one agents precheck test, and the line "make these green, touch no test". It reads those files and `sheet.rs` only.
