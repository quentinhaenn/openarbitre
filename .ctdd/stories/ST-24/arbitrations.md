# Arbitrations for Quentin: ST-24

Defaults below are taken (recorded in `state.json` as "default (pending Quentin)") and the work continues; a different answer is cheap to apply unless noted.

## A-1 : Base of the comparison
- **Question**: what is "the base" of a PR.
- **Options**: (a) merge-base of the given revision and `HEAD`; (b) the tip of the given revision.
- **Recommendation**: (a). Another PR's change on the target branch is not this PR's weakening; the judge uses the merge-base too.

## A-2 : Does a weakening alone fail the check?
- **Question**: a PR removes an invariant that nothing violates.
- **Options**: (a) alert only (exit 0, warning annotation, `weakened` in the report); (b) fail on any weakening; (c) alert by default, an Action input `fail-on-weakened` to make it fail.
- **Recommendation**: (a) now, (c) as a one-line follow-up if you want the strict mode. The specs (CONFLIT-12) ask for an explicit, distinct alert, and the completion criterion fails the PR only when the code violates the removed rule. Removal of a stale rule must stay possible without friction; the pilot sees the warning.

## A-3 : A bypass added by the PR
- **Question**: a PR adds a `[[bypass]]` for an unreadable file. Does it lift the failure?
- **Options**: (a) yes, and it is reported as `bypass_added` (warning); (b) no, only base bypasses apply (a legitimately unreadable new file can then never merge).
- **Recommendation**: (a). The risk is real (a bypass hides a file) but visible and reviewed; (b) deadlocks the legitimate case. Revisit with `fail-on-weakened` (A-2 c).

## A-4 : The base invariants file is itself refused
- **Question**: main's file is broken; a PR repairs it.
- **Options**: (a) base treated as none, with a note in the report; (b) fail closed (tool error), the repair PR can never pass.
- **Recommendation**: (a). The base is a state the repository already accepted; failing closed deadlocks the fix.

**Amended by the pilot, 2026-12-22 (ST-225)**: kept, on condition that the degraded check is visible in the verdict itself (`pass-without-base-rules`, and in the headline of a failure). It no longer applies when the head brings no valid rule: `invariants_refused`, with the base's problems. A base git cannot read is `base_unreadable`, never "none".

## A-5 : Protect `action.yml` in the judge
- **Question**: the root `action.yml` is the check external repositories run, but it is not a protected path: a PR can change it with a green judge and no `ci-change` label.
- **Options**: (a) add it to the judge's protected paths in PR 2 (exact path, `scripts/lib/judge.py` and `test_ci.py`, no `crates/`); (b) leave it, rely on review; (c) move the Action under `.github/` (not possible for a reusable root `action.yml`).
- **Recommendation**: (a). Needs your `ci-change` label on PR 2, which is needed anyway for the self-test workflow.

## A-6 : How the Action gets the `arbitre` binary
- **Question**: no release pipeline exists.
- **Options**: (a) build from the Action's own ref with `cargo build --release --locked` (minutes per run; network only to crates.io, at setup); (b) download a prebuilt binary (needs a release workflow, a signing and pinning story: a story of its own).
- **Recommendation**: (a) now, (b) as a named follow-up when a second repository uses the Action.

## A-7 : Make `diff-check` a required status on `main` (gesture, repository settings)
- **Question**: after PR 2 the workflow exists; it only gates merges if it is a required check.
- **Options**: (a) require it once it has been green on a few PRs; (b) require it at once; (c) leave it advisory.
- **Recommendation**: (a). A repository setting, yours only; no code. Remember the self-test runs the PR's own `action.yml` and code: it proves the Action works, it is not a tamper-proof gate on the PR's own edits to the checker (the judge and review cover those).
