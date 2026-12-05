# Devil's Advocate Review — ST-22 plan, iteration 1

- Inputs: `04_plan.md` v1 (2026-12-05), `02_specs.md`, `01_story.md`, `01b_ux.md`, `03_archi.md` (with the 2026-12-05 amendment), `CONTRIBUTING.md`, `scripts/ci.d/50-st01-mutation.sh`, cargo-mutants 27.1.0 sources, `crates/cli/tests/conformance.rs`.
- Date: 2026-12-05.

## Overall verdict
**PASSE AVEC RÉSERVES.** The plan covers every RG, INV and PROP of the specs and found the real blocker (plan v4.1's `.cargo/mutants.toml` route reds CI; verified on the frozen script, line 11). Three major gaps are in the test plan, not in the architecture or the core: exit-code precedence across the core/shell split, the invariants file's read errors, and a dogfooding test that couples ST-22 to other lanes' files.

## Findings

### [MAJEUR] F-1: Exit-code precedence is never tested across the core/shell split
- **Axis**: Completeness / Consistency
- **Source**: SPEC-US-2 RG-ST22-2.6 "Precedence": `not_a_repository` → absent/empty invariants (0) → `invariants_refused` → `repository_unreadable` → verdict; INV-ST22-6.
- **Tasks**: T-3, T-8, T-9.
- **Description**: T-3 orders "absent → refused → read" inside `check_snapshot`; T-8 places root detection and listing in `repo.rs`. Nothing says the listing runs **after** the invariants are parsed (so a refused file wins over `repository_unreadable`), nor that a missing invariants file outside a repository still gives 3, not 0. No completion criterion asserts a pair of competing outcomes.
- **Proof**: with listing before parsing, a repository that cannot be listed and has a malformed file returns `repository_unreadable` instead of `invariants_refused`, violating RG-ST22-2.6, and no planned test would notice.

### [MAJEUR] F-2: The invariants file's read errors have no test
- **Axis**: Error cases
- **Source**: RG-ST22-1.1 error cases (directory, symbolic link, permission denied, not valid UTF-8, each with a fixed reason text); INV-ST22-1.
- **Tasks**: T-2 (takes text), T-8 (disk read).
- **Description**: T-8 mentions `symlink_metadata` and UTF-8, but its completion criteria test the symlinked `.rs` source only. The four `cannot read the file (<reason>)` problems of the invariants file are in no criterion.
- **Proof**: a symlinked `.arbitre/invariants.toml` followed silently would let a repository point its rules elsewhere; nothing planned fails.

### [MAJEUR] F-3: The dogfooding CLI test asserts the repository's exact file lists
- **Axis**: Regressions
- **Source**: T-10 ("the 4 `scripts/lib/*.py` not checked", 0 unreadable); A-9 "counts of files as on that tree"; `CONTRIBUTING.md` "helper code goes in `scripts/lib/`"; cadre v4.1 lanes F and U add CI helpers (CI-1, CI-35).
- **Tasks**: T-10.
- **Description**: the test runs on the live checkout. Any later PR of another lane that adds a `.py` helper, or an agent worktree holding an untracked scratch `.py` or a half-written `.rs` in `crates/core`, turns ST-22's test red for reasons unrelated to the change.
- **Proof**: the A-9 run reads "files git does not ignore" (story Q7 (a)), which includes untracked files; the expected `not_checked` list is fixed in the test.

### [MINEUR] F-4: Matrix US-1 row 15 (planned crate in `never_imports`, not suspect) is not mapped
- **Axis**: Edge cases · **Source**: matrix US-1 row 15, RG-ST22-1.5, 1.9 · **Tasks**: T-2 lists rows 1–13, 16, 17; T-3 cites A-7 only.

### [MINEUR] F-5: Store side of matrix US-2 row 14 not asserted
- **Axis**: Completeness · **Source**: RG-ST22-2.9, matrix US-2 row 14, archi C-3 · **Tasks**: T-8 asserts `git status` only; T-9 does not state "store writes identical before/after, with no pending signal".

### [MINEUR] F-6: Unbounded recursion on nested macro bodies
- **Axis**: Security · **Source**: T-6 "re-parsed in place, recursive"; RG-ST22-2.6 (every outcome has an exit code) · **Tasks**: T-6.
- **Description**: a crafted file with deeply nested item macros (or a deeply nested TOML in the invariants file) can overflow the stack: the process aborts with a code outside the ST-03 table. In the judge this fails closed; locally it is an unexplained crash.

### [MINEUR] F-7: `git` ownership check under the hardened config
- **Axis**: Error cases · **Source**: archi m-C (`GIT_CONFIG_GLOBAL=<null device>`); RG-ST22-2.2 `repository_unreadable` · **Tasks**: T-8.
- **Description**: git refuses a repository owned by another user ("dubious ownership") and the user's `safe.directory` lives in the global config that the hardening removes. The outcome (`repository_unreadable`, exit 3) is correct but its message is not planned to name the cause.

## Axes with no finding
- **Over/under-engineering**: none beyond the plan's own list; the reduced fact model and the absence of a `Repository` trait are right for one implementation.
- **Consistency with the codebase**: wiring follows `fake.rs`, zones resolve as stated (`modules.rs` Std, `wiring/**` Gen), `graph.py` already allows the edge.

## Recommendation
Fold F-1 to F-3 into the plan (test criteria only; no task, interface or ordering changes) and note F-4 to F-7. No new iteration needed: no reserve touches the core, the port or the delivery order. The plan then goes to Quentin with Q-P1.
