# Devil's Advocate review: ST-24 plan, iteration 1

Adversarial pass on plan v1 against the code (`crates/diff/src/{lib,check,report,invariants,repo}.rs`, `wiring/diff.rs`), ST-23's specs and architecture, `scripts/lib/judge.py` (`PROTECTED`), `judge.yml` and `ci.yml`, and GitHub Actions' workflow-command and script-injection rules.

## Verdict: PASSES WITH RESERVATIONS
No finding breaks the design (union around the unchanged `run`). Every major finding is folded into specs and plan v2 (marked `[DA F-n]`). No iteration 2.

## Findings

### [MAJOR] F-1 : Deleting or emptying the invariants file ends the check before the union
**Axis**: correctness, the one hole this story exists to close. `check()` today returns "nothing declared" as soon as the head file is absent or empty (RG-ST22-3.1, `prepare` returns `None`). With a base, a PR that deletes `.arbitre/invariants.toml` would exit 0 even though the base rules apply.
**Fix (folded, RG-ST24-4 and 8, T-4)**: "nothing declared" means the union is empty; cases 4, 5, 6.

### [MAJOR] F-2 : A rename silently disarms a rule
**Axis**: evasion. Rename the crate `arbitre_core` to `arbitre_kernel`, leave the invariants text alone: both versions of every rule are now "suspect", which never changes the verdict.
**Fix (folded, RG-ST24-6.3, case 12)**: `scope_empty` alert for any base rule that matches no code at head. A warning, the first cut-line item (it can be noisy, R-5).

### [MAJOR] F-3 : Workflow-command injection through text of the PR
**Axis**: security. Descriptions, invariant names and paths come from the PR's files. `::error::` annotations built by shell `echo` let a description containing a newline and `::set-output` or `::add-mask` forge commands in the job.
**Fix (folded, RG-ST24-9, INV-ST24-6, case 25, T-5, T-7)**: all annotation text goes through one jq filter that escapes `%`, CR, LF (and `:` `,` in properties); the filter is a file so the self-test feeds it a hostile document.

### [MAJOR] F-4 : Script injection through the `base` input, option injection into git
**Axis**: security. `${{ inputs.base }}` expanded inside a `run:` body is code; a `base` starting with `-` is read by git as an option (`--output=...`).
**Fix (folded, D-1, D-3, T-1, T-5)**: inputs travel by environment variable; the shape check refuses empty and `-` prefixes before git; `--end-of-options`.

### [MAJOR] F-5 : Which "base"? Tip versus merge-base, and shallow clones
**Axis**: correctness. Comparing with the tip of the target branch counts another PR's invariant change as this PR's weakening (or hides this PR's if the branch moved). `actions/checkout` defaults to depth 1: the base sha is simply absent.
**Fix (folded, D-2, RG-ST24-2, AC-2.5, cases 17 and 23)**: merge-base of the revision and `HEAD`; a missing history is a loud tool error naming `fetch-depth: 0`, never a head-only pass.

### [MAJOR] F-6 : Two deadlocks: the PR that adds a legitimately unreadable file, the PR that fixes a broken base file
**Axis**: usability that breeds bypass of the whole tool. If head bypasses do not apply, a new file the reader cannot parse can never merge; if a refused base file is fatal, the PR that repairs it cannot pass.
**Fix (folded, A-3 and A-4, RG-ST24-3 and 6.4, cases 13 and 15)**: a head bypass applies and is reported as `bypass_added`; a refused base is treated as none with a note. Both reversible, both arbitrations for Quentin.

### [MAJOR] F-7 : Root `action.yml` is not a protected path
**Axis**: security of the gate. `PROTECTED = (".github/", "scripts/", ".cargo/", ".gitleaksignore")`: a PR can edit `action.yml` (the check external repositories run, and this repository's self-test) with no `ci-change` label and a green judge.
**Fix (folded, T-8, A-5)**: PR 2 adds `action.yml` as an exact protected path, with a judge test. PR 2 touches no `crates/` path, so the label rule holds.

### [MAJOR] F-8 : "No network egress" overclaims
**Axis**: honesty of the promise (plan completion criterion "aucune sortie réseau"). The binary opens no connection (proven by conformance, network cut); building it from source in the Action fetches crates, and checkout and toolchain setup use the network.
**Fix (folded, AC-2.3, T-6)**: the docs say exactly which step is offline; the proof stays on the binary (INV-ST24-5), not on the job.

### [MINOR] F-9 : `changed_files` excludes untracked files
**Fix**: documented limit (`git diff` base to working tree, tracked); irrelevant in CI (clean checkout). Case 21 states it.

### [MINOR] F-10 : ST-23 is not merged
`loosened` and the three-family violations depend on ST-23's `Rule` and report. **Fix (plan start condition, R-1)**: T-2 and T-3 wait; T-1 and T-5 may start.

### [MINOR] F-11 : Conformance input generation with an optional property
The generic suite builds inputs from the schema; an optional string must not be filled with a junk value that now means "base". **Fix (T-4)**: check how it generates, test, adjust the test support only if needed.

### [MINOR] F-12 : `suspect` ordering with two versions of one name
`suspect` sorts by invariant name only; a loosened rule can appear twice with different `from`. **Fix (T-3)**: sort key `(invariant, no_code_matches)`.

### [MINOR] F-13 : `HEAD` is the PR merge commit in CI
`pull_request` checks out `refs/pull/N/merge`; `merge-base <base sha> HEAD` is then the base tip. **Fix**: none needed; case 23 covers an advanced base; docs say "use the PR's base sha".

### [MINOR] F-14 : Outputs lost on failure
A composite step that exits non-zero before writing `$GITHUB_OUTPUT` loses `exit-code`, which the self-test reads. **Fix (T-5)**: write the output, then exit.

### [MINOR] F-15 : No CI test of the Action between the two PRs
The self-test lives in a protected path (PR 2). **Fix (T-5, R-2)**: local evidence of the filter and the three steps in PR 1's body; PR 2 opened immediately.

## Axes with no finding
Concurrency (none); frozen contract (no `arbitre-core` change; `diff.check` gains an optional property only; exit-code table untouched); dependencies (none added; `jq` is a runner tool, not a crate); zones (`repo.rs` stays Full: moving it to Std would lower a zone and turn the judge red); determinism (pure function of listed inputs).

## Recommendation
Proceed to phase 6 once ST-23 is merged. A-2 (a weakening alone does not fail) and A-3 (a head bypass applies) are the two defaults to read before the PRs are merged.
