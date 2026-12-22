# CI, zones and mutation testing

The GitHub workflows are off during the engine-first rebuild ([decision](decisions/engine-first-refonte.md)) and mutation testing is suspended: local checks gate a merge ([AGENTS.md](../AGENTS.md)). This page describes the machinery for when it runs.

## Verification: `scripts/ci.sh`

- Single entry point, locally and in CI. It runs every `scripts/ci.d/*.sh`, sorted bytewise (`LC_COLLATE=C`). A failing check makes the verdict `red`.
- **Adding a check**: a file `scripts/ci.d/NN-stxx-<subject>.sh`, with `NN ≥ 60`. Its helper code goes in `scripts/lib/`, never in `ci.d/`. The `*-st01-*` files and `ci.sh` do not change.
- Such an addition goes through **a dedicated PR with the `ci-change` label** (accepted deviation from AC-6.6, see the judge).
- **Lint (`60-st02-lint.sh`)**: `cargo fmt --check`, `clippy -D warnings` on every target, and a cognitive-complexity gate (threshold in `clippy.toml`) on production code only. There is deliberately no function-length limit: a clean 80-line function beats three unreadable 20-line ones.
- **Interface build (`63-st46-web-build.sh`)**: when `crates/web/ui` changes, CI runs `npm ci --ignore-scripts`, the client tests and the build, and fails if any of them fails. `crates/web/dist` is not committed (ST-89): build it with `scripts/build-ui.sh`. Node's major version is pinned in `scripts/tools.env`.
- **Mutation** runs 3 mutants in parallel (`--jobs 3`, the CI runner has 4 cores).

## The judge (`judge.yml`)

- It runs on `pull_request_target`, from `main`'s code. It reads the PR as data (`git diff`, `git show`) and executes none of it. **`judge.yml` never checks out the PR head** into the working tree: otherwise PR code would run with the base's privileges.
- It returns `red` if the PR:
  - touches a path under `.github/`, `scripts/` or `.anvil/` (the import-boundary invariants), whether added, modified or deleted;
  - lowers the effective zone of an existing `.rs` file (see "Zones").
- One exception, data only: the judge builds `anvil` from `main`, adds a worktree of the head in `$RUNNER_TEMP/head` (hooks off, LFS smudge off) and runs `anvil diff check` there with a throwaway store. Nothing is built or run from the head; a boundary violation fails the job, label or not. The binary comes from `judge-binary.yml` (push on `main`, cache keyed by the base sha; on a miss the judge waits up to 30 min for that build, never builds itself). `labeled`/`unlabeled` events skip the build and the check.
- With the `ci-change` label, these lists are only displayed, but the PR must not touch any path under `crates/`.
- **The `ci-change` label is set by Quentin alone, never by an agent.**

## Zones: `.ctdd/stories/ST-xx/zones.toml`

```toml
Full = ["crates/core/src/hlc.rs"]   # mutation threshold 85%
Std  = ["crates/core/src/clock.rs"] # threshold 70%
Gen  = ["crates/cli/src/**"]        # not mutated in CI, no threshold
```

- Top-level keys: `Full`, `Std`, `Gen`, each a list of patterns. Any other key, another type or unreadable TOML ⇒ `red`.
- Patterns are relative to the root, with `PurePosixPath.full_match` semantics (Python ≥ 3.13): `*` stays within a segment, `**` covers zero or more segments.
- All declarations of all stories are read. A file's zone is the strictest that covers it (`Full > Std > Gen`); an uncovered file gets `Full`.
- A file of `crates/core/` or `crates/plan/` in `Gen` ⇒ `red`.
- `Gen` files are not mutated in CI: `50-st01-mutation.sh` excludes them (same resolution as the judge). Local run: `cargo mutants --all-features --copy-vcs=true -f 'crates/sqlite/src/**'`.

## Equivalent mutants: `.ctdd/stories/ST-xx/mutants_equivalents.toml`

```toml
[[equivalent]]
mutant = "crates/core/src/hlc.rs:42:9: replace < with <= in HybridClock::issue"
justification = "why no observable behaviour changes"
```

- `mutant` is the exact name given by cargo-mutants, copied from `mutants.out`. If the mutant moves to another line, the entry no longer matches and CI goes red: update it.
- Empty or missing justification, or unknown key ⇒ `red`.
- **This is the only exclusion channel**, besides the automatic exclusion of `Gen` files (see "Zones"). Forbidden, and making `50-st01-mutation.sh` red: the `mutants::skip` attribute in `crates/**/*.rs`, any `mutants.toml` file in the repository (hence `exclude_re` and `exclude_globs`), and `--exclude` outside the command line of `50-st01-mutation.sh`.

## Secret false positives: `.gitleaksignore`

Native gitleaks format, one fingerprint per line, **each preceded by a `# justification` line**. A fingerprint without justification ⇒ `red`.
