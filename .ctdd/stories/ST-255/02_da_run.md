# DA st-255, round 1 — devil's advocate on the sheet (rev st-255.sheet.2)

Role: devil-advocate, phase da. Read: the sheet; the sealed-run section of crates/cli/src/wiring/agents_chantier.rs (tests_at:2264, seal_skeleton:2294, seal_at:2313, code_violations:2349, package_manifest:2427, sealed_command:2442, Program:2473, program_of:2479, outcome_of:2557, run_sealed:2599, run_sealed_detail:2608, the code submit at 4073); crates/ctdd/src/lock.rs, lib.rs, Cargo.toml, tests/lock.rs; the four pure outcome tests and the six on-disk sealed_command tests of crates/cli/src/wiring/agents_delegation_tests.rs; .ctdd/stories/ST-255/zones.toml; .ctdd/stories/ST-252/01_sheet.md (RG-252-7); docs/decisions/test-programs.md; scripts/full-paths.toml; crates/cli/Cargo.toml; AGENTS.md "Agents and tokens".

## What holds (checked against the code, not only the sheet)

1. The sheet's restated rules match the code, with the nuances pinned in A2-A5: outcome_of's decision order (a matching line with a result other than ok/ignored answers Failed at once; then a matching ignored answers None; then a matching ok answers Passed; then a failed run without a "running " line answers NotCompiled; else None), program_of's branches (holding target: kind test answers Test(name), else lib answers Lib, else Bins; no holding target: a path starting with tests/ or containing /tests/ answers Test("all"), else an existing lib target answers Lib, else Bins; unreadable metadata leaves an empty target list and the same fallbacks), and sealed_command's exact argument vector test --all-features --target-dir target --manifest-path <manifest> <selector> -- <name>.
2. Zones match the file lists exactly: .ctdd/stories/ST-255/zones.toml lists the sheet's files (Full: crates/ctdd/src/run.rs, lib.rs, Cargo.toml, tests/run.rs, agents_chantier.rs — the last also always Full by scripts/full-paths.toml:12; Std: agents_delegation_tests.rs; Gen: zones.toml).
3. crates/cli already depends on anvil-ctdd (crates/cli/Cargo.toml:14, path); ctdd is no_std + alloc (lib.rs) with autotests = false and named [[test]] programs; tests/lock.rs is the pattern the sheet reuses (a // CTDD:-tagged file keeps its own program, there name = "lock").
4. docs/decisions/test-programs.md makes the [[test]] name = "run" declaration required, not optional: a file carrying a // CTDD: tag keeps its own program because "the machine seals a red test with cargo test --test <file>". The manifest gains no dependency.
5. No stale-lock risk from the move: each submit recomputes its lock from its own base tree (seal_skeleton at the skeleton submit, seal_at(copy, base, cited) at the code submit, agents_chantier.rs:4073), and tests_at builds symbols as {path}#{name} with several tags per test. Moving the four tests breaks no other story's lock retroactively.
6. Counts match the sheet: exactly four pure outcome_of tests (three tagged // CTDD: RG-252-7, one — outcome_of_reads_the_should_panic_line_and_one_failure_among_the_same_named — untagged) and six on-disk sealed_command tests, all in agents_delegation_tests.rs; the submit proofs of agents_delegation_tests.rs and agents_chantier_tests.rs stay.

## Amendments (correct, tighten, clarify — no rule removed, no file added)

A1 (RG-255-2 + Watch — tighten): say what happens to the tags of the moved tests. Three carry // CTDD: RG-252-7 today; the should-panic test carries none. "Re-tagged with the RG-255 ids" does not say whether RG-252-7 is kept. State it: the moved tests keep RG-252-7 beside RG-255-2 (tests_at collects several tags per test; seal keeps a test when any of its tags is cited), so a future story citing RG-252-7 seals the same set as today; and state explicitly that the should-panic test gains RG-255-2, entering this story's lock where today no lock seals it. Dropping RG-252-7 would change what future RG-252-7-citing stories seal — a change to the seal's coverage, which needs back-sheet, not an amendment.

A2 (RG-255-4/5 — tighten): the symbol is split twice, differently, today. sealed_command splits at the FIRST '#' (the file, and the name pushed as cargo's filter argument, agents_chantier.rs:2443); run_sealed_detail takes the name after the LAST '#' for outcome_of (agents_chantier.rs:2627-2631). For a symbol holding two '#' the two names differ. Pin both extractions verbatim in the wiring; the move must not unify them.

A3 (RG-255-2 — tighten): the should-panic stripping is path.split(" - ").next() (agents_chantier.rs:2568) — strip at the first " - " anywhere in the printed path, not a " - should panic" suffix. RG-255-2's wording must not be implemented as strip_suffix(" - should panic"); word the rule as the exact operation.

A4 (RG-255-3 + T-2 — tighten): the holding target is the FIRST whose resolved src_path equals the resolved file, in the order the wiring passes the targets (targets.iter().find, agents_chantier.rs:2528); say so. And T-2's branch list should name the empty-targets case explicitly (unreadable metadata, today the unwrap_or_default at agents_chantier.rs:2513): empty targets with a tests/ path answers Test("all"), without a tests path answers Bins — today only tested through real packages.

A5 (RG-255-4 + T-3 — clarify): the wiring keeps manifest.to_string_lossy() when handing the manifest path as text to the domain (agents_chantier.rs:2456); say so. And T-3's exact-argument tests must include Program::Test("all") (the grouped-package selector --test all), not only Test(name).

A6 (RG-255-1 — clarify): name the domain's public items exactly, for the smallest public surface: outcome_of, Program, Target, the pure program choice, the arguments builder; Ran is imported from lock.rs, not re-declared; nothing else leaves the module.

A7 (Watch + T-1 — tighten): at the skeleton submit, seal_skeleton runs every sealed test and check_red refuses anything but Ran::Failed — not_compiling, not_run and vacuous_red are refusals (lock.rs check_red; agents_chantier.rs:2294-2311). The four moved tests pass today, so the skeleton must move them against a compilable run.rs whose functions answer wrongly: each moved test must be seen red by assertion or panic, never by compile error. State this in the Watch so the skeleton phase does not hand over a non-compiling move and bounce its own submit.

## Limits of this review

Recursive search was denied by the approval callback in this session; callers of outcome_of were checked only in agents_chantier.rs, agents_delegation_tests.rs, agents_chantier_tests.rs and agents_delegation.rs. The risk is self-revealing: deleting the wiring's outcome_of breaks any other caller at compile time. The guard test every_test_file_has_exactly_one_program named by docs/decisions/test-programs.md was not located in this session; the decision doc's rule is clear and the sheet follows it.

## What can be undone

All of it: a pure move of rules and tests, no stored state, no record format, no refusal word, no dependency; git revert of the merge restores the wiring verbatim, tags included; the store's documents are append-only revisions. Nothing irreversible, no spend, no contradiction of the intention — no pilot question needed.

## Verdict

Validate with amendments A1-A7.
