# Review st-255, round 2 — the sealed-run rules in the domain (head 1d98eed7, base e81aeb83)

Role: reviewer, phase review, round 2, read-only, nothing committed. Read: AGENTS.md "Agents and tokens"; sheet rev st-255.sheet.2; DA rev st-255.da.1 (amendments A1-A7); review rev st-255.review.1; the full diff e81aeb83..1d98eed7 (7 files); the round-2 delta 00489a80..1d98eed7 (tests/run.rs only); crates/ctdd/src/run.rs, crates/ctdd/tests/run.rs, lib.rs, Cargo.toml; the sealed-run section of crates/cli/src/wiring/agents_chantier.rs; the diff of agents_delegation_tests.rs; .ctdd/stories/ST-255/zones.toml; the skeleton commit 37bf4ce1.

## Round 2 delta (00489a80..1d98eed7, tests/run.rs only)

- Header reworded: no longer claims the tests are "red until the code phase writes them"; now states they pin the rules and the code phase made them green without touching a test. Addresses round 1 finding #2.
- Two test comments reworded to drop the "(red today: ...)" framing.
- program_of_answers_the_first_holding_target_by_its_kind re-tagged RG-255-3 -> RG-255-1, RG-255-3 (RG-255-1 re-cited).
- New assertion in the same test: a lib target beside the holding bin does not decide; the holding target answers Bins. Strengthens branch coverage of RG-255-3.
- The one_pure_module_holds_and_composes_the_three_rules repeat test dropped (11 -> 10 domain tests; full ctdd suite 176 -> 175). The individual rule tests already cover what it composed.

## Against the sheet (RG-255-1..5) and the challenge (A1-A7)

All hold as verified in round 1; the round 2 delta is test-only and changes no rule, no expected value, no tag coverage.

- RG-255-1 holds. One pure module crates/ctdd/src/run.rs, declared in lib.rs; imports only alloc and crate::lock::Ran; no cargo JSON, no process, no file; no dependency added (Cargo.toml gains only [[test]] name = "run"). Public surface: Target, Program, outcome_of, program_of, sealed_args (A6).
- RG-255-2 holds. outcome_of moved verbatim — old (git show e81aeb83) and new compared line by line; the only differences are format! -> alloc::format! (no_std) and pub(super) -> pub. The four pure tests moved with the same fixtures and expected values, none weakened, none lost; tags per A1: RG-252-7 kept beside RG-255-2 on the three tagged tests, the should-panic test gains RG-255-2.
- RG-255-3 holds. Domain choice over plain Target data keeps the first-holding-target order (targets.iter().find, run.rs:72; A4), kind test -> Test(name), else lib -> Lib, else Bins; no holding target: tests/ or /tests/ -> Test("all"), else an existing lib -> Lib, else Bins; empty targets (unreadable metadata) covered by pure tests both ways (A4). The round 2 assertion (holding bin beside a lib) pins that a non-holding lib does not override the holding target.
- RG-255-4 holds. sealed_args builds the exact vector; the wiring's sealed_command keeps its signature, the first-# split (A2 — run_sealed_detail keeps the last-# rsplit_once, unchanged in the diff), package_manifest, and to_string_lossy at the boundary (A5); pure tests assert the exact arguments for Lib, Bins, Test(name) and Test("all") (A5).
- RG-255-5 holds. The six on-disk sealed_command tests and every submit proof pass unchanged (23/23 on this tree); run_sealed and run_sealed_detail signatures unchanged; no refusal word, no seal item, no hand-over rule touched (lock.rs not in the diff). Ran import cleanly removed from the wiring (grep confirms no remaining use).
- A3: the should-panic stripping is path.split(" - ").next() verbatim (run.rs:47). A7: the skeleton stubs at 37bf4ce1 are todo!() for all three functions (confirmed by git show 37bf4ce1:crates/ctdd/src/run.rs) — red by panic, never by compile error.

## Verification run on this tree (head 1d98eed7)

- cargo nextest run -p anvil-ctdd --test run: 10/10 passed.
- cargo nextest run -p anvil-ctdd --all-features: 175/175 passed.
- cargo nextest run -p anvil --all-features --bin anvil -E 'test(~seal) or test(~sealed_command)': 23/23 passed — the six on-disk sealed_command tests, a_code_submit_runs_the_sealed_tests_and_refuses_a_red_one and the other sealed submit proofs, the_sealed_tests_of_the_hand_over_hold_the_lane (ST-254), and the mod lock tests.
- cargo fmt --check clean; cargo clippy -p anvil-ctdd and -p anvil --all-targets --all-features -D warnings clean; make graph clean (a Cargo.toml changed).
- Working tree left clean (git status --porcelain empty); nothing committed.

## Wrong case

My live mutation (inverting the ignored branch in outcome_of, run.rs:60-62) was denied by the session approval policy; per the session rule I did not retry it and report it here. Evidence that the tests fail when the code is wrong, without a live mutation: (a) the skeleton stubs at 37bf4ce1 are todo!() and every domain test calls them — red by panic at the skeleton submit; (b) every domain test asserts exact literal values with assert_eq!, no weak assertions, no mock of the unit — any wrong rule changes a returned value and fails an exact assertion; (c) the code phase commit 1d98eed7 records its own trial ("Wrong case tried: inverting the ignored branch in outcome_of fails two moved tests"); (d) the round 2 assertion (holding bin beside a lib answers Bins) directly pins a branch that would fail if the rule chose the non-holding lib instead.

## Findings (none blocking)

1. Round 1 finding #1 (known-limit class, unchanged): the holding-target comparison changed relation — old wiring compared PathBuf (component-wise Eq after canonicalize), new code compares lossy strings (run.rs:72, mapping at agents_chantier.rs). Identical for canonical UTF-8 paths, which is every real input. No realistic input changes the chosen Program.
2. Round 1 finding #2 (stale test header): fixed in round 2 — the header now describes the tests as pinning the rules, not as red.

## Denied calls this session (reported, not retried)

The edit to crates/ctdd/src/run.rs for the wrong-case mutation; a compound shell writing to /tmp for the outcome_of comparison; a git grep on the wiring file; an earlier git log with cd && prefix.

## What can be undone

All of it, as the sheet says: a pure move of rules and tests, no record format, no refusal word, no stored state, no dependency; git revert of the merge restores the wiring verbatim. Nothing irreversible, no spend, no contradiction of the intention.

## Verdict

Validate. The diff matches the sheet and all seven DA amendments; the round 2 test-only delta addresses the round 1 findings without weakening any test; behaviour is proven the same by the moved, pure and on-disk nets; all checks pass on this tree.
