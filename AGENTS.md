# AGENTS.md

Rules for any agent (or human) working in this repository, whatever the tool. `CLAUDE.md` only imports this file.
Project rules (CI, zones, frozen contract) live in [`CONTRIBUTING.md`](CONTRIBUTING.md): read it too; this file does not repeat it. Open [`docs/glossary.md`](docs/glossary.md) only when a term is unclear.
Product direction, priorities, scope and the pilot's standing mandate: [`docs/product-direction.md`](docs/product-direction.md). An orchestration session reads it first; it replaces neither the signed contracts nor these rules.

## Before writing code

- **C-TDD first.** No feature logic without its cycle in `.ctdd/stories/ST-xx/`: story → specs → architecture → plan → devil's advocate → skeleton → implementation → review. A go on a plan covers scaffolding, not logic. Exception: during the MVP execution, the pilot's validation of a wave's plans is the go on logic for that wave's units (`.ctdd/cadre/mvp/execution.md` §2).
- **Light cycle for small stories** (`docs/decisions/light-cycle.md`): a story of size S or M, zone `Gen` or `Std`, that touches neither the frozen contract (`CONTRIBUTING.md`) nor authorization, presence or the executor, runs in one session: one sheet (`01_story.md`: need, acceptance criteria, tasks) → red tests → implementation by a fresh coder → review (`docs/decisions/tests-first-coder.md`). Tests still fail when the code is broken, and phase 8 is still a real review. Anything else runs the full cycle; in doubt, full.
- **Task status as you go.** During implementation, `state.json` holds a `tasks` map, one entry per plan task (`T-1`, …): `{"status": "todo|in_progress|done|blocked", "note": "<one line>", "at": "<ISO time>", "started": "<ISO time>"}` (`started` is written when the status first goes to `in_progress` and never overwritten: the forecast learns durations from it). The implementing agent updates it at the start and end of each task, so the pilot can follow and a cut session can resume. A task may carry an optional `pr` (whole number: the pull request it lands in, written by the planner). The planner may add a top-level `plan: {"effort": "...", "delivery": "...", "watch": "..."}` (free text, shown in the plan review of the progress screen). A phase waiting for the pilot is `to_validate` in `state.json`. A work item is named after its story id lowercased (`st-52` for `ST-52`): the progress screen finds a story's tasks by that name (ST-52). Work state lives in the store (S-A4 completes the migration from `state.json`).
- **Read before you write.** Trace the real flow end to end, then search the repo for an existing helper, type or pattern before adding one. Re-implementing what lives a few files away is the most common defect.
- **Climb the ladder, stop at the first rung that holds:** does it need to exist (YAGNI)? already in the repo? in the standard library? in a dependency already installed? one line? Only then, the minimum code that works. A new dependency is a foundation amendment (`CONTRIBUTING.md`).

## Design

- **KISS**: boring over clever. Fewest files, shortest working diff, once the problem is understood.
- **YAGNI**: no scaffolding "for later", no option for a value that never changes, no speculative generality.
- **DRY**: one source of truth per fact (rule, constant, schema). Duplicate twice before abstracting; three copies call for a shared helper.
- **SOLID, applied with restraint**: one responsibility per module and function; depend on ports where the specs require it (store, clock, AI, sources). No trait with a single implementation, no factory for a single product.
- **Modules depend on the foundation only, never on each other** (`CADRAGE.md`). All logic lives in the foundation library; interfaces (CLI, MCP, PWA) only wire it.
- A deliberate shortcut with a known ceiling carries a `ponytail:` comment naming the ceiling and the upgrade path.

## Comments and docs

- A comment says **what**, in one line, plus a pointer to the doc. The **why** (a measurement, a decision history, the reason for a value) goes in the story files, a decision record (`docs/decisions/`) or the PR body.
- Exception: a counter-intuitive behaviour keeps its technical reason in a short comment, in place.
- Docstrings only where needed (public API, non-obvious contract, side effect), and short.

## Tests must be able to fail

- A test is kept only if it fails when the code it covers is wrong. Before calling it done, break the code once (invert a condition, return a wrong value), watch the test fail, and say so in the PR ("wrong case tried").
- Mutation testing is a gate (`CONTRIBUTING.md`), **suspended during sprint v4.1** (CI and local); a catch-up session runs it at the sprint's end. Kill non-equivalent survivors with a test that asserts the exact value or the boundary. Several agents on one machine: `cargo mutants --copy-vcs=true --jobs 1` each.
- Rejected: asserting on source text instead of running the code; repeating the tested constant (`assert_eq!(CONST, 3)`); weak assertions alone (`is_some()`, `is_ok()`, `!is_empty()`) when a value is expected; mocking the unit under test (mock at the boundary only); no assertion; `#[ignore]` without a reason and a story id.
- Prefer literal expected values written in the test, at least one invalid or boundary case per behaviour, and a few real tests over many hollow ones.

## Boy-scout rule

The code leaves a PR cleaner than it was found: a hollow test, dead code or a misleading name met along the way is fixed or deleted in that PR, if it is small. Otherwise it gets its own follow-up PR, opened right away.

## Git and PRs

- `main` is protected: every change goes through a PR, `.ctdd/` and docs included.
- One working copy (worktree) per agent session; never two sessions in the same checkout. Scratch files (scripts, logs, fixtures) go in the session's own directory (`$CLAUDE_JOB_DIR/tmp` or the worktree), never under a fixed name in the shared `/tmp`: another session may run or overwrite them. A worktree is removed once its work is on the remote.
- Before pushing, run the fast local checks on what the change touches: `cargo fmt --check`, `cargo clippy -p <crate> --all-targets --all-features -- -D warnings` and the tests the verification policy below requires for each touched crate (`cargo install cargo-nextest --locked`; settings in `.config/nextest.toml`; it runs no doctests: add `cargo test --doc -p <crate>` for a library crate that has some, today `anvil-core`) (plus `npm test` for `crates/web/ui`; the built interface is not committed, build it with `scripts/build-ui.sh`). (`make <area>` runs them for an area; see `Makefile`. A change to a `Cargo.toml` also runs `make graph`, the crate dependency rules, while the workflows are off.) During the engine-first rebuild the GitHub workflows are off: a PR merges when these local checks pass and its body lists them (`docs/decisions/engine-first-refonte.md`). Otherwise the full `scripts/ci.sh` is the GitHub `ci` check, which gates the merge: merge only on green. Run `scripts/ci.sh` locally only for what GitHub cannot do (local measures, live runs), or alone on the machine. Group or squash commits first. Never `--no-verify`. Why: `docs/decisions/remote-ci-gate.md`.
- **Verification policy** (pilot, 2026-12-22). This Mac is the pilot's workstation, not a CI runner any one agent owns: reliability, elapsed time, machine resources, tokens and the pilot's attention are optimised together. Rigour is the relevance of a check, never the number of tests run.
  - **A. Tests proportionate to the blast radius** (it prevails over the size of the diff), Rust and interface alike. During development, run the tests of the touched behaviour and its direct consumers (`cargo nextest run -p <crate> --all-features -E '<filter>'`; `node --test` on the touched files); after a review fix, its regressions and the tests it can affect. Keep the build features the tests need (`--all-features` where required) even for a targeted run. A whole-crate run happens **once, on the merge candidate** (`main` merged in), and only when the change alters behaviour at a module boundary, a cross-cutting invariant, the foundation, authorization, presence or the frozen contract; a local change (one function, text, CSS, docs) merges on its targeted and regression tests.
  - **B. No repeated verification.** The PR body names the tree (`git rev-parse HEAD^{tree}`) its checks passed on; the same tree in an equivalent environment is sufficient for reuse, and a later change that cannot affect a check (docs, for instance) does not require rerunning it. A costly rerun answers an identified risk, never a habit.
  - **C. Conformance** (`crates/cli/tests/conformance.rs`) runs when a change can affect what it checks (module toggling, namespaces, network, parity across surfaces, e.g. a new or changed action) or at a planned integration validation, and then only the affected checks; a whole-crate run of `anvil` excludes the others (`-E 'not binary(conformance)'` or the affected `test(...)` names). A timeout under load is diagnosed, then that check alone is rerun; no relaunch loop.
  - **D. Machine resources.** One heavy suite on the machine at a time (check `pgrep -x cargo-nextest` first). Concurrent branches build in separate `CARGO_TARGET_DIR`s drawn from a bounded set reused across successive sessions: `target/` (main and the signed release binary), `target-a`, `target-b`, `target-c` (stream slots; `target-b/git245` stays); no new permanent directory per branch while a compatible slot is free. No agent starts an exhaustive validation another already has in hand.
  - **E. Evidence before optimisation** (pilot, 2026-12-22). No optimisation of time, memory or storage may degrade the validity of a check. A `CARGO_TARGET_DIR` belongs to one worktree. Until the slot lock of ST-228 lands, a slot last built from another worktree is reused only after `git ls-files 'crates/**' | xargs touch` in the worktree about to build: cargo judges local sources by file date, so another worktree's artefacts can otherwise be tested silently. A check that cannot run is reported as not run, never as passed.
  - **F. Measurement campaigns** (pilot, 2026-12-22). An automated measurement campaign excludes by default every mutating action its protocol does not explicitly plan. A trial of an action that writes outside the test sandbox (for example `diff.hook.install`) runs in a throwaway, independent git repository.
  - **F. Measurement campaigns** (pilot, 2026-12-22). A script that runs actions to time or compare them excludes every mutating action (`"mutating": true` in `anvil module list --json`) its protocol does not name one by one. A throwaway `ANVIL_STORE` isolates the store only: hooks, the checkout and the network are not. Why: `docs/decisions/store-isolation.md`, "Hooks".
  - Unchanged: red tests first, regression tests, the independent phase 8 review, the wrong case tried, and the stop when checks stay red after two fix rounds.
- **Suspended** (pilot, 2026-12-22): running `anvil diff summarize` before a push. It writes to the pilot's real store, and the shared pre-push hook is inactive. No agent runs it by hand against the real store to make up for the hook. Pre-computing reports belongs to Review's asynchronous analysis (ST-225). Reactivation after the store migration depends on its demonstrated remaining use.
- Open the PR as a draft, mark it ready when done. The body states the trade-offs made and where to find them in the code, for a targeted review. A PR too complex to review is split.
- No AI attribution trailer (`Co-Authored-By`) in commits; the AI policy is in `CONTRIBUTING.md`.
- A push refused by a guard is a stop: report it, never work around it.
- A local deployment on macOS follows the order in README.md "The local interface": `cargo build --release`, `scripts/sign.sh`, check with `codesign -dv` and `codesign -dr -`, then `scripts/build-ui.sh`. Never deploy an ad-hoc signed binary; ask the pilot before `sign.sh` creates the identity.

## Agents and tokens

- **Model per role.** General orchestrator: Opus. Autonomous stream leads: independent Claude Code sessions (`claude --bg --name`) on Opus. Substantial design and architectural arbitration: Opus. Implementation on an established mandate: Sonnet. Mechanical work: Haiku. Critical independent review: Opus. Stream leads delegate implementation once a precise enough mandate exists; their context stays for technical judgment, coordination and reception. No silent model substitution for a decision-making role. (pilot, 2026-12-22)
- **Tests first, then a fresh coder** (`docs/decisions/tests-first-coder.md`). The story's session writes the skeleton and its red tests; a fresh mechanical subagent makes them green without touching a test, and reports a test it finds wrong instead of changing it. The dispatching session checks `git diff --name-only <start>..HEAD` for test files on return. Judgment work stays in one session per story; delegate mechanical work where a closed brief exists.
- **Task brief.** The planner writes, under each task of `04_plan.md`, a short brief: rules covered (ids), files touched, existing helpers to reuse. The task's agent gets that brief and reads only what it points to, not the whole `.ctdd` story.
- **Quiet outputs.** `cargo nextest run --status-level fail` (or `cargo test -q`), the tail of failing logs only, no full CI logs in context.

## Language

Everything in the repository is written in English, `.ctdd/` included from ST-02 on (`CONTRIBUTING.md`, "Language").
