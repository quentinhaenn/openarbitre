# AGENTS.md

Rules for any agent (or human) working in this repository. `CLAUDE.md` only imports this file.

## Before writing code

- **Read before you write.** Trace the real flow end to end, then search the repo for an existing helper, type or pattern before adding one. Re-implementing what lives a few files away is the most common defect.
- **Climb the ladder, stop at the first rung that holds:** does it need to exist (YAGNI)? already in the repo? in the standard library? in a dependency already installed? one line? Only then, the minimum code that works. A new dependency needs a reason in the PR body.

## Design

- **KISS**: boring over clever. Fewest files, shortest working diff, once the problem is understood.
- **YAGNI**: no scaffolding "for later", no option for a value that never changes, no speculative generality.
- **DRY**: one source of truth per fact (rule, constant, schema). Duplicate twice before abstracting; three copies call for a shared helper.
- **SOLID, applied with restraint**: one responsibility per module and function; depend on ports at the boundaries (store, clock, AI, sources). No trait with a single implementation, no factory for a single product.
- **Modules depend on the foundation library only, never on each other.** All logic lives in the foundation library; interfaces (CLI, MCP, web) only wire it.
- A deliberate shortcut with a known ceiling carries a `ponytail:` comment naming the ceiling and the upgrade path.

## Comments and docs

- A comment says **what**, in one line. The **why** (a measurement, a decision, the reason for a value) goes in the PR body or a decision record (`docs/decisions/`).
- Exception: a counter-intuitive behaviour keeps its technical reason in a short comment, in place.
- Docstrings only where needed (public API, non-obvious contract, side effect), and short.

## Tests must be able to fail

- A test is kept only if it fails when the code it covers is wrong. Before calling it done, break the code once (invert a condition, return a wrong value), watch the test fail, and say so in the PR.
- Rejected: asserting on source text instead of running the code; repeating the tested constant; weak assertions alone (`is_some()`, `is_ok()`, `!is_empty()`) when a value is expected; mocking the unit under test (mock at the boundary only); no assertion; `#[ignore]` without a reason.
- Prefer literal expected values, at least one invalid or boundary case per behaviour, and a few real tests over many hollow ones.

## Boy-scout rule

The code leaves a PR cleaner than it was found: a hollow test, dead code or a misleading name met along the way is fixed or deleted in that PR, if it is small. Otherwise it gets its own follow-up PR.

## Git and PRs

- `main` is protected: every change goes through a PR.
- Before pushing, run the fast local checks on what the change touches: `cargo fmt --check`, `cargo clippy -p <crate> --all-targets --all-features -- -D warnings` and `cargo nextest run -p <crate> --all-features` for each touched crate (add `cargo test --doc -p anvil-core` if it is touched; `npm test` for `crates/web/ui`). The PR body lists them.
- Open the PR as a draft, mark it ready when done. The body states the trade-offs made and where to find them in the code, for a targeted review. A PR too complex to review is split.
- No AI attribution trailer (`Co-Authored-By`) in commits.
- Quiet outputs: `cargo nextest run --status-level fail`, the tail of failing logs only.

## Language

Everything in the repository is written in English.
