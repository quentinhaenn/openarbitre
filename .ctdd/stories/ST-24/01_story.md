# Requirements: ST-24, PR check in CI

Sources: `.ctdd/cadre/history/04_plan_v3.md` § ST-24 (US-15 AC-15.1 in CI, RG-15.1, RG-15.3, CONFLIT-12, CONFLIT-17, D-2, F-23); `.ctdd/cadre/02_specs.md` CONFLIT-12 (arbitrated: union of base and head, distinct alert), CONFLIT-17 (whole resulting state); `.ctdd/cadre/04_plan.md` v4.3 epic 3, order 3 (full cycle, M, about 2.5 h) and order 4 (the decision summary, a light read over this story's output); `.ctdd/stories/ST-22/` (check, report, exit codes), `.ctdd/stories/ST-23/` (rules and report shape this story reads; implemented on `st-23/code`).

Names follow the `CONTRIBUTING.md` glossary. New terms: **base** (the target-branch side of a PR: the merge-base of a revision and the checked-out code), **head** (the checked-out code, the PR's side), **union** (base invariants together with head invariants, all applied to the head code), **weakened** (an alert: an invariant the PR removed or loosened, a scope that lost all its code, a bypass the PR added), **changed files** (paths that differ between base and head).

## Context

ST-22 and ST-23 check the code against `.arbitre/invariants.toml` as it is on disk. In CI that is not enough: an agent (or a hurried human) can delete the invariant it violates in the same PR, and the check passes. ST-24 closes that hole and puts the check in CI: `diff.check` gets an optional `base`; with it, the verdict applies the union of base and head invariants to the head code, and the report names every weakening in a distinct list. A GitHub Action (`action.yml`) runs it on a pull request and turns the report into annotations. Zone Core / Full for the union and the weakening detection, Gen for the Action. Size M.

The output is also the single source of the next story, the decision summary of a PR (epic 3, order 4; ST-53 and the zone factor of BL-1 read it): verdict, rules broken or weakened, files touched. It is designed as a pure read (`03_archi.md`, "Output contract").

## User Stories

### US-1: A PR cannot dodge an invariant by removing it
**As** a maintainer, **I want** the CI check to apply the invariants of the target branch as well as the PR's own, **so that** a PR that deletes or loosens the invariant it violates still fails, and the removal is loudly reported (CONFLIT-12).
- [ ] AC-1.1: `arbitre diff check --base <rev>` reads the invariants file at the merge-base of `<rev>` and the checked-out code, and the file on disk; both sets apply to the code on disk (union).
- [ ] AC-1.2 (completion): a PR that removes an invariant it violates exits 1 (`check_failed`), the violation is reported, and `weakened` lists the invariant as `removed`, with the number of violations only the base version reports.
- [ ] AC-1.3: Deleting the whole invariants file, or emptying it, in the PR is the same case: every base invariant is `removed` and still applies. "No invariant declared" holds only when the union is empty.
- [ ] AC-1.4: A same-name invariant whose `from` is narrowed, whose forbidden list is shortened, or whose rule family changed is `loosened`. A stronger, added or re-worded invariant raises no alert.
- [ ] AC-1.5: A weakening alone (nothing violated) exits 0 with the alert in the report; the Action shows it as a warning, distinct from violation errors (default, A-2).
- [ ] AC-1.6: A bypass added by the PR is listed as `bypass_added`; an invariant that exists at base and matches no code at head is listed as `scope_empty` (a renamed crate silently disarms a rule). Both are alerts, never failures.

### US-2: The check runs in CI with a readable result
**As** a maintainer, **I want** a GitHub Action that runs the check on each PR, **so that** a violation shows on the exact line and the job's status says what happened.
- [ ] AC-2.1: `action.yml` at the repository root; inputs `base` (default the PR's base sha) and `working-directory`; output `exit-code`. It enables the `diff` module in a throwaway store (D-2), runs `arbitre diff check --base … --json`, and exits with arbitre's own code (ST-03 table: 0 pass, 1 check failed, 2 usage, 3 tool error, 4 module off; a bad `base` is a tool error, 3).
- [ ] AC-2.2: Each violation becomes one error annotation at its file, line and column, titled with the invariant name; each weakening one warning annotation. Text from the invariants file is data: it is escaped, never able to forge a workflow command.
- [ ] AC-2.3: The check makes no network connection and calls no AI provider (RG-15.1): proven by the generic conformance test, network cut. The Action's setup (building the binary) uses the network; the Action's docs say so exactly.
- [ ] AC-2.4: With no base (a push event), the Action runs head only and says so in a notice: weakening is not detected there.
- [ ] AC-2.5: A missing history (shallow clone) gives a tool error (exit 3, `base_unreadable`) naming the fix (`fetch-depth: 0`), never a silent head-only pass.

### US-3: The existing-violations effect is stated (CONFLIT-17, F-23)
**As** a maintainer adopting the Action on a repository that already has violations, **I want** to be told up front that every PR will fail until they are fixed, **so that** I am not surprised.
- [ ] AC-3.1: `docs/diff-check.md` ("In CI") says: the verdict covers the whole resulting state (ST-22 reconfirmation of CONFLIT-17); a repository with existing violations fails every PR until they are fixed or the invariant is removed; there is no baseline mode (a named follow-up).

### US-4: The output feeds the decision summary
**As** the next story, **I want** one stable report with verdict, violations, weakenings and changed files, **so that** the summary of a PR is a read, not a recomputation.
- [ ] AC-4.1: With `--base` the report value gains `base`, `weakened`, `changed_files` and counts for both; without `--base` it is byte-identical to ST-23's (INV-ST24-1).
- [ ] AC-4.2: The same value is in `data` on success and on `check_failed`, so a reader needs no branch on the verdict.

## Global business rules
- No AI, no network, no execution of the repository (RG-15.1). Same code and same refs give the same bytes (RG-15.2).
- The head code and head invariants file are untrusted data (a PR's); the base is a state the repository already accepted. The union never lets a head edit remove a base rule.
- Exit codes: ST-03 table unchanged (frozen). New error ids are add-only.

## Out of scope (named follow-ups)
1. Decision summary of a PR (epic 3, order 4): reads this output. 2. A baseline for repositories with existing violations (CONFLIT-17 alternative). 3. A prebuilt `arbitre` binary for the Action instead of a build from source (A-6). 4. Posting a PR comment (ST-29). 5. A `fail-on-weakened` input (A-2). 6. Any language other than Rust (ST-23 follow-up).

## Hypotheses
- H-1: `actions/checkout` with `fetch-depth: 0` is acceptable for adopters (the judge and `ci.yml` do the same).
- H-2: GitHub's `pull_request` event (no secrets for forks, read-only token) is the right trigger: the check reads the PR as data and executes none of it.

## Arbitrations
`arbitrations.md` (A-1 to A-7). Defaults taken, pending Quentin.
