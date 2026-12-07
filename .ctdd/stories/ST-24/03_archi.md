# Architecture: ST-24, PR check in CI

## Traceability
- `01_story.md`, `01b_ux.md`, `02_specs.md` (RG-ST24-1 to 9, D-1 to D-6); code read: `crates/diff/src/{lib,check,report,invariants,repo,facts}.rs`, `crates/core/src/ports.rs` (`Repo`), `crates/cli/src/wiring/diff.rs`; designed against ST-23's merged specs and architecture (`Rule`, `rule`/`found` in `Violation`, additive `Extraction`). No foundation amendment: `arbitre-core` untouched, no new dependency, no new crate, no frozen type changed (`ActionDescriptor` gets one more optional `Property`, which is data).

## Summary
Same pipeline. The new work sits **around** `check::run`, not in it:
1. `repo.rs` (shell) learns three reads at a revision: the merge-base, the invariants blob, the changed paths.
2. A new pure module `compare.rs` builds the union and classifies weakenings.
3. `check.rs`/`report.rs` take the union where they took the invariants, and the report gains three optional keys.
4. `lib.rs::check` gets a sibling `check_against(cwd, base)`; the wiring passes the optional input.
5. `action.yml` + `action/annotate.jq` run it in CI.

## Decision: no `Repo` port, no new port (D-6; plan v3 said "port `Dépôt`")
`arbitre_core::Repo` is async, addressed by repository name, and exposes heads, fingerprints and worktrees; it cannot read a blob or a diff at a revision. Reusing it would need two new methods on a frozen shared port (foundation amendment, and a simulator update in `SimRepo`) for one consumer that runs synchronously through one `git` shell already hardened in `repo.rs`. ST-22's architecture rejected a `Repository` trait for the same reason; nothing has changed: still one implementation. The seam for tests is the pure `compare` module and the existing `Snapshot.read` function; revision reads are tested on real temporary git repositories like `repo.rs` listing is. If ST-53 (pull requests for me) needs revision reads through `Repo`, it extends the port then, with this module as the first caller.

## Existing patterns reused
- Functional core / imperative shell (`check::run` pure; `repo.rs` is the only git/disk code).
- Hardened `git()` of `repo.rs` (no machine config, no `GIT_*`, no fsmonitor); the same helper reads the base.
- Dedup and ordering by `BTreeSet`/sorted vectors (determinism for free); `Invariant` already derives `PartialEq`, so "identical copy" is `==`.
- `Report::to_value` / `output_schema` add-only extension, as ST-23 did.
- `ActionError::tool_error` with stable ids, `with_data`, as `refused`.

## Target changes

| File | Change | Zone |
|---|---|---|
| `crates/diff/src/compare.rs` (new) | `union(&Invariants, &Invariants) -> Invariants`; `weakened(base, head, v_base, v_head, suspect, bypasses) -> Vec<Weakened>`; `loosened(base_inv, head_inv) -> bool` | Full |
| `crates/diff/src/check.rs` | `run_union(base, head, snapshot, readers) -> Report`: one extraction, `violations` over union, over base alone and head alone (counts only); suspect dedupe key `(invariant, no_code_matches)` | Full |
| `crates/diff/src/report.rs` | `Weakened` struct; `Report { base, weakened, changed_files }` (all `Option`/empty, emitted only with a base); counts; headline part; schema optional keys; `base_unreadable`, `base_invalid` constructors | Full |
| `crates/diff/src/repo.rs` | `merge_base(root, rev)`, `read_invariants_at(root, sha)`, `changed(root, sha)` | Full (default; shell but verdict-relevant) |
| `crates/diff/src/lib.rs` | `check_against(cwd, base: Option<&str>)`; `check(cwd)` = `check_against(cwd, None)` | Full |
| `crates/cli/src/wiring/diff.rs` | optional `base` property, pass-through, summary text | Gen |
| `action.yml`, `action/annotate.jq` (new, repo root) | the Action | none (not Rust); not under `.github/` or `scripts/` |
| `docs/diff-check.md` | "In CI" section, CONFLIT-17 paragraph, limits, key reference | doc |
| tests | `crates/diff/tests/{compare,base}.rs`, `crates/cli/tests/diff_base.rs`, dogfood | tests |
| `.github/workflows/diff-check.yml` (PR 2), `scripts/lib/judge.py` + `test_ci.py` (PR 2, A-5) | self-test; protect `action.yml` | CI (needs `ci-change`) |

### Union and the verdict
`check::run` already takes an `&Invariants`. `run_union` builds `u = compare::union(base, head)` and calls the unchanged `run(&u, …)` for the report, so unreadable/bypass/suspect/not-checked logic is reused untouched. It additionally calls `violations()` on `base` alone and `head` alone over the same extraction (two cheap passes over facts already in memory) to fill `weakened[].violations`. A reader runs once.

### Weakening classification (pure)
`loosened(b, h)` = family differs, or `!h.from.covers(&b.from)`, or an entry of `b`'s list covered by no entry of `h`'s (`QName::covers`, whole segments), or for the type rule a missing word / uncovered type. Everything is existing `QName` and list logic; no new matching engine.

### Output contract (what the decision summary reads)
One `Value` (the existing report), in `data` on `check_failed` and as the result on success, with `--base`:

```
verdict:       "pass" | "fail"
base:          "<40-hex merge-base sha>"
violations[]:  { at "file:line:col", invariant, description, from, rule, found, imports? }   # ST-23 shape
weakened[]:    { invariant, kind: removed|loosened|scope_empty|bypass_added, detail, violations: n }
changed_files: [ "<path>", … ]                    # sorted, base to head, tracked files
counts:        { violations, weakened, changed_files, unreadable, suspect, bypassed, invariants, checked_files, not_checked }
unreadable[], bypassed[], suspect[], not_checked[], note?   # as ST-22
```
The summary of a PR is: `verdict`, the `violations` and `weakened` lists, and `changed_files` mapped to zones by the summary story (`zones.toml`, a repository convention that `arbitre-diff` stays ignorant of). Producing it from the JSON document needs no branch on success vs failure (`data` in both). Stability rules: keys are add-only; `kind` values are add-only; the summary must treat an unknown `kind` as an alert.

### The Action
Composite, three steps (build, enable, run); the annotation filter is a file (`action/annotate.jq`) so the self-test can run it on hostile input. `jq` is on every GitHub-hosted runner. Everything that depends on the PR (`base`, descriptions, paths) is data: passed by env, escaped by the filter. The binary is built from the action's own ref (A-6); adopters pin that ref by commit.

Trust model, stated in the docs: the check trusts the code of the Action's pinned ref; it does not execute the repository under test (parse only); a PR that edits the check itself is outside what the check can prevent (review and the judge's protected paths cover it; A-5 extends that to `action.yml`).

## Alternatives rejected
- A new action `diff.pr` beside `diff.check`: duplicates schema, wiring and docs for one optional input.
- Comparing base and head reports (two full runs): doubles reader work and cannot see a base rule applied to head code, which is the point.
- Reading the base by checking it out: touches the working tree (INV-ST22-16) and is slower than `cat-file`.
- Failing on any weakening: see A-2.
- Zones inside `arbitre-diff`: ties a generic tool to this repository's CI convention.

## DDD zones
`compare.rs`, `check.rs`, `report.rs`, `repo.rs`, `lib.rs` Full (verdict, union, trust boundary); `crates/cli/src/wiring/diff.rs` Gen (ST-01); `rust/**` Std (ST-23, untouched). `zones.toml` of this story only restates this: moving `repo.rs` to Std would lower an existing file's zone (judge red), so it stays Full.
