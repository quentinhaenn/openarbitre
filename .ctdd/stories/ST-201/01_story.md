# ST-201 (K0.3) - F-ATLAS: the generated "Atlas" repository

Light cycle, stream A, wave 0. Sheet for the plan review (DA folded in, see the last section). Documents only at this stage.

## Qualification

Light: size M (one PR, five small tasks); every file is new and `Gen` (`zones.toml`); no frozen contract, authorization, presence or executor touched; no `Cargo.toml`, `scripts/` or `.github/` change; no `scripts/full-paths.toml` path. The generated repository is a data fixture, not Anvil code. If a task finds it must touch a Full file or the contract: stop, switch to the full cycle.

## Need

S1, S2 and S4 rehearse on a repository that does not exist yet. A (S-A1, S-A5 PR 1), B (B.1) and C need the same heads and the same SHAs, so they get them from one generator, deterministic, with expected outputs fixed before the code.

## Scope hand-off (S1's verdict)

F-ATLAS ships law, spec and tests only. It does **not** carry the S1 verdict "pass, 14 distinct cases, minimum 10": the activation count needs `anvil_ctdd::rt` (or a shim) in the tests, and Atlas takes no dependency and vendors no shim. **S-A5 PR 1 produces the count** (it may adapt the tests it copies from Atlas). S1's expected outcome is unchanged. Pilot-visible note in the PR body.

## Acceptance criteria

1. `generate(dest)` builds the repository twice into two fresh dirs with identical SHAs for every head (literal SHAs pinned in `expected.json`; the test also compares the two runs).
2. Hermetic: sha1 object format, `-b main`, no template, `commit.gpgsign=false`, `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_SYSTEM=/dev/null` (plus `GIT_CONFIG_NOSYSTEM=1`), `TZ=UTC`, fixed author, committer and dates, `GIT_MERGE_AUTOEDIT=no`, only temp dirs, no network. Same SHAs in a child process whose `HOME` and `GIT_CONFIG_GLOBAL` point to a hostile config.
3. Base `B0` (`main`): `Cargo.toml` (crate `atlas`, no dependency), `src/lib.rs`, `src/share.rs`, `laws/sharing.law` (REF-01) with its `.spec`, `tests/expiry.rs` with exactly `next_page_refused_after_noon`, `first_open_refused`, `refusal_names_link_expired`. `src/share.rs` defines every item that REF-01 v1 and v2 resolve to: `Link {ends_at, status}`, `Request {at, opened_at}`, `items`, `can_share` (`fn` on line 41, `lock` on 42, `is_admin` on 43, a second line with text identical to 42 on line 46), `may_share` (authorization check on line 51), and the refusal fn `\resolve` points to. `grace_ends` appears nowhere.
4. `anvil law compile --check` passes on `B0`: the law compiles and `sharing.spec` is in sync (no drift). The instrumented verdict (`anvil law verify`, `pass`, the 14 distinct cases) is **not** F-ATLAS's: it belongs to S-A5 PR 1 (D-1), which records its provenance (execution revision, law and spec hashes, the command and its output) in its own PR body and `law.status` records; the S1 verdict keeps that provenance. `law.check` is not used (wave 1). F-ATLAS provides the deterministic draft `proposed/sharing.v2.law` and, in `expected.json`, the position of `link.grace_ends`: line 12, start and end columns covering exactly its 15 characters (convention D-3: 1-based, inclusive, end = start + 14; a literal test reads the span out of the draft text and asserts it equals `link.grace_ends`). S-A5 PR 1 demonstrates the real diagnostic on that range.
5. S1 heads: `s1.h1` (branch `atlas/at-12-grace`, child of `B0`: `Link.grace_ends`, grace logic, tests for 12:00 and 12:15) and `s1.h2` (merge, parents `[s1.h1, main_head]`, no conflict, no line of the PR touched). `main_head` (child of `B0`, branch `main`) adds `src/api.rs` with a new caller of `can_share`.
6. PR #33 "Share access: admin check relaxed" in two shapes, each on its own branch from `B0`: **one hunk** (lines 42-43; S2, S4-V14) and **two hunks** (l.42 lock in `can_share`, l.51 authorization in `may_share`; S4). `git diff B0..<head> -- src/share.rs` shows 1 hunk, respectively 2 hunks, with default context.
7. One-hunk heads: `h1` = S2 `H1` (`lock`->`read`, `is_admin`->`is_authenticated`); `h2` restores `is_admin` (hunk shrinks to line 42); `h3` removes the change (S4-V1: no change left in `src/share.rs`, PR kept alive by one unrelated doc file); `h2_moved` = S2 `H2'` (S2-V7, AB-04): the `read()` change sits on the identical line 46 instead of 42, `is_admin` restored.
8. Two-hunk heads: `h1` = both changes; `h2` rewrites only the l.51 change (S4 step 7); `h3` removes the l.51 change (S4-V1), l.42 kept.
9. Head parentage (fixed): in each PR, `h2` is a child of `h1`, `h3` a child of `h2` (successive pushes on one branch, tip = `h3`); `h2_moved` is a child of `h1` (sibling of `h2`). Every head also has the ref `refs/atlas/<pr>/<head>`. All PR chains fork from `B0`.
10. PR #37 "Fix typo in README": a branch outside the `at-` naming, base `main_head`, one commit; no work item.
11. `expected.json` per head: SHA, parent SHAs, branch, changed files, hunk count and changed line numbers of `src/share.rs`; plus `prs`, `lines`, `proposed_law.span`. Structure and literal line/hunk values written in T-1; SHAs are `null` until pinned in T-3 (D-2).
12. Each task has a wrong case tried (listed in T-x), seen red then restored.

## Design

Files (all new, `Gen`; module name `atlas`):

| Path | Content |
|---|---|
| `crates/agents/tests/common/atlas.rs` | generator, head edit table and API, std-only; included by consumers with `#[path = "common/atlas.rs"] mod atlas;` (path relative to the consumer's file) |
| `fixtures/mvp/atlas/tree/base/**` | static B0 tree: `Cargo.toml`, `src/lib.rs`, `src/share.rs`, `laws/sharing.law`, `laws/sharing.spec`, `tests/expiry.rs` |
| `fixtures/mvp/atlas/tree/added/**` | files a head only adds: `src/api.rs.txt` (written as `src/api.rs`), README for #37, doc file for `h3`, `s1.h1` grace tests (`tests/grace.rs.txt`, written as `tests/grace.rs`) |
| `fixtures/mvp/atlas/proposed/sharing.v2.law` | REF-01 v2 text, not committed in the repository, given by path |
| `fixtures/mvp/atlas/expected.json` | the expected outputs (criterion 11) |
| `crates/agents/tests/fixture_atlas.rs` | the fixture's own tests (A's crate; auto-discovered, no `Cargo.toml` edit) |

Heads are an **edit table** over the one base, not full copies: rows `(head, parent, file, find, replace)` in `atlas.rs`; the generator applies each by exact string replacement and fails unless `find` matches exactly once, then adds files from `tree/added/`. Head files are never copied whole, so the base is the single source of lines 41-51.

Asset paths: static trees are located by a path **parameter** (`generate(dest)` resolves `tree/`, `proposed/` relative to the `atlas.rs` directory via `include_str!`-relative or `file!()`-relative resolution from the including test), never `CARGO_MANIFEST_DIR`. Static trees, not generated strings: the `.spec` carries `\law_hash` and `\hash` lines that only `anvil law` can compute (no sha256 in std).

Git helper: `crates/diff/tests/eval_support/mod.rs::git` is `unwrap`-based and not hermetic (reads global config); reusing it would pull `diff-eval` (`CARGO_BIN_EXE_diff-eval`, does not compile in `anvil-agents`). So a short `git()` in `atlas.rs` applying the criterion 2 recipe (`init --object-format=sha1 -b main --template=`).

Determinism: commit order fixed; each commit dated `2026-01-01T00:00:00Z + n minutes` (n = commit index); `git merge --no-ff -m <fixed>` for `s1.h2`; fixed file modes; no tags.

API:

```rust
pub struct Atlas {
    pub dir: PathBuf,              // the repository (worktree on main_head)
    pub b0: String, pub main_head: String,
    pub s1: S1,                    // { branch, h1, h2 }
    pub pr33_one: Pr, pub pr33_two: Pr, pub pr37: Pr,
    pub proposed_law: PathBuf,     // REF-01 v2 text
}
pub struct Pr { pub number: u32, pub title: String, pub branch: String, pub base: String, pub heads: Vec<String> } // pr33_one.heads = [h1, h2, h3, h2_moved]
pub fn generate(dest: &Path) -> Atlas;   // dest must not exist; temp dirs are the caller's
```

Scenario head names: S1's `H1`, `H2` are `s1.h1`, `s1.h2`; S2's `H1`, `H2`, `H2'` are `pr33_one.heads[0]`, `[1]`, `[3]` (D-4); S4's `H1`-`H3` are `pr33_two.heads` (`pr33_one` for V14).

`expected.json` layout: `{"b0":{"sha":..,"share_rs":{"can_share_fn":41,"lock":42,"is_admin":43,"dup_of_lock":46,"may_share_auth":51}},"main_head":{..},"s1":{"h1":{..},"h2":{"parents":[h1,main_head]}},"prs":{"33_one":{"number":33,"heads":[{"sha":..,"hunks":1,"changed_lines":[42,43]},..,{"name":"h2_moved","hunks":1,"changed_lines":[46]}]},"33_two":{"heads":[{"hunks":2,"changed_lines":[42,51]},..]},"37":{..}},"proposed_law":{"line":12,"cols":[55,69],"text":"link.grace_ends"}}`. Every head entry carries `sha`, `branch`, `parents`, `files`.

## Tasks

Order: the law base first (the riskiest, the only task needing the real `anvil` binary), then the generator.

**T-1 expected.json and red tests** (criteria 1, 2, 11; tests first).
Brief: `expected.json` with structure and literal line/hunk values (SHAs `null`); `fixture_atlas.rs` with failing tests `shas_are_stable_across_two_runs`, `generation_ignores_hostile_global_config` (spawns the test binary as a child process with a hostile `HOME`/`GIT_CONFIG_GLOBAL`, compares SHAs; no `set_var`), `expected_file_matches_generated_structure`; `atlas.rs` a `todo!` stub. Files: `expected.json`, `fixture_atlas.rs`, `common/atlas.rs`. Reuse: `serde_json` (already in `anvil-agents`), the `common::` temp-dir helper if present (else `std::env::temp_dir()` + pid). Wrong case: base with one extra blank line in `share.rs`, line asserts go red.

**T-2 law base, compiles and in sync** (criteria 3, 4; gates the rest).
Brief: author `tree/base/` with lines 41/42/43/46/51 exact; `sharing.law` and `.spec` produced once by `anvil law` on a temp copy (binary built from this branch; hashes pasted as static text; command recorded in the PR body); `proposed/sharing.v2.law` with `link.grace_ends` on line 12 at the pinned columns; run `anvil law compile --check` on the base (compiles, spec in sync); a literal test asserts that the pinned span of the v2 draft covers exactly `link.grace_ends` (no `law.check`). Files: `tree/base/**`, `proposed/**`. Reuse: `laws/agents.law` and `.spec` as syntax model. Stop (D-1/D-3) if `compile --check` cannot pass on the base or the span disagrees with the text. Wrong case: shift the `may_share` check one line; line-51 assert red.

**T-3 generator, edit table, SHA pin** (criteria 1, 2, 5, 9).
Brief: `git()`, edit table, `generate()`; commit order B0, main advance, s1 branch, s1 merge, each PR chain, `h2_moved`, #37; run twice, paste SHAs into `expected.json` in a separate commit, rerun. Files: `common/atlas.rs`, `tree/added/**`, `expected.json`. Wrong case: a perturbed variable (author name read from env) -> the comparison against the **pinned SHAs** goes red (deterministic, no clock dependency).

**T-4 PR shapes and heads** (criteria 5-10).
Brief: tests `pr33_one_is_one_hunk`, `pr33_two_is_two_independent_hunks` (hunk headers parsed from `git diff B0..head -- src/share.rs`), `h2_shrinks_to_line_42`, `h2_moved_keeps_text_changes_line` (changed line 46, hunk 1), `h3_removes_the_change` (both shapes), `head_parentage` (criterion 9), `s1_h2_is_a_merge_of_main_without_touching_pr_lines` (parents, `git diff h1..h2 --name-only` = `src/api.rs`, `src/lib.rs`), `main_adds_a_caller_of_can_share`, `s1_h1_has_grace_tests`, `pr37_has_no_at_branch_and_base_main_head`, `proposed_law_has_one_unresolved_symbol` (span line 12 cols 55-69 = `link.grace_ends`). Files: `fixture_atlas.rs`. Wrong case: move the l.51 change to l.46 so the two hunks merge; the two-hunk test goes red.

**T-5 ignored consumer check, secrets scan** (criterion 12).
Brief: one `#[ignore = "ST-201: runs cargo test in a generated head, slow"]` test: copy `base` and `s1.h1` worktrees into a temp dir with `[workspace]` added to the copy's `Cargo.toml` (so the repo's workspace does not capture it), run `cargo test --offline` there with `CARGO_TARGET_DIR` set (base: 3 pass; `s1.h1`: grace tests pass). Then run `gitleaks` locally once on the diff. Files: `fixture_atlas.rs`. Wrong case: break `first_open_refused` in the copy, the ignored test goes red when run by hand (said in the PR body).

## Consumers

| Consumer | Needs | How |
|---|---|---|
| S-A1 (anchors, `line_map`, patch identity) | `b0`, `pr33_one.heads[0..4]` (incl. `h2_moved`, AB-04), `s1.h1`->`s1.h2` (S1-V8), `pr33_two.heads` | `atlas::generate(&tmp)`; repository at `a.dir`, refs present, `git diff <base>..<head>` works |
| B.1 (`diff.excerpt`, hunks, impact) | hunk counts 1 vs 2 at the same base, line 43 old/new inside `can_share`, callers of `can_share` (`src/api.rs` on `main_head` and `s1.h2`) | same struct; base of both PRs is `a.b0` |
| S-A5 PR 1 (`law.check`, `law.status`) | `laws/sharing.law`/`.spec` at `b0`, the 3 tests, `a.proposed_law` (unresolved `link.grace_ends`); produces the 14-case count and confirms the column convention | `std::fs::read_to_string(a.proposed_law)` |
| S-A6, C fixtures | #37 (`pr37`, no work item), `pr33_*` metadata | `Pr` fields; no forge is simulated |

Three `#[path]` includes, no binary, no CLI. B and C may copy `expected.json` shapes but never the SHAs by hand.

## Risks

- `#[path]` include with `../` crosses crate directories: fine without publish; `cargo fmt` and clippy lint the included file, keep it warning-free (`#![allow(dead_code)]` in the including test, as `eval_support` does).
- SHAs depend on git's object format and the fixed merge message, not on the git version, for plain commits; checked by two runs and the pinned SHAs (dev machine).
- Static `.spec` hashes go stale when `anvil law` hashing changes; regenerate by the T-2 command and repin (a "fixture changed" line in the PR body).

## Mandatory stops and pilot decisions

- **D-1 (proposal, pending the validation batch; pilot agrees in principle)**: the "14 distinct cases" count and the instrumented verdict move to S-A5 PR 1, with their provenance recorded there. Stop condition for T-2: `anvil law compile --check` cannot pass on the base. Do not weaken or alter the law.
- **D-2**: `expected.json` before the code cannot hold SHAs. Structure first (T-1), SHAs pinned in T-3 in a separate commit, never changed afterwards without a "fixture changed" line in the PR body.
- **D-3 (proposal, pending the validation batch; pilot agrees in principle)**: scenario S1 says columns 55-71 (17 wide) for `link.grace_ends` (15 characters). Convention fixed here: 1-based, inclusive; S-A5 PR 1 confirms. If the scenario number is approximate, correct the scenario, not the fixture.
- **D-4**: head naming (S1 `H1`/`H2`, S2 `H1`/`H2`/`H2'`, S4 `H1`-`H3` collide). Recommendation: the struct names above; `H2'` is `pr33_one.heads[3]` (`h2_moved`).
- **D-5**: T-5's ignored test runs cargo in a copy of a head; kept ignored, never in CI.
- **D-6**: `fixtures/mvp/atlas/` is a new top-level directory; `scripts/lib/graph.py` reads only `crates/*/src`. Recommendation: accept.

## Out (YAGNI)

No simulated forge or `gh`; no S4-V2 (split successors) or S4-V3 (300+ files) heads, added when S-A6 asks; no `F-STORE`, `F-476`, `F-AB04`, `F-ANVIL`; no `cargo` dependency, no vendored `rt` shim, no workspace member; no generator CLI or binary; no sha256 in the crate; the verdict values (`pass`, `stale`, the 14 cases) belong to `law verify` runs, not to the fixture.

## Devil's advocate: accepted / rejected

Review: `05_da_review.md`. Rejected: none. All 15 accepted.

1. Atlas cannot reach "14 cases" without a dependency: accepted, hand-off to S-A5 PR 1, no shim.
2. `H2'` dropped: accepted, `h2_moved` head, criterion 7, test in T-4.
3. Base under-specified for S1 step 3: accepted, criterion 3 lists the items, one-unresolved test; D-3 column convention fixed.
4. Asset paths via `CARGO_MANIFEST_DIR`: accepted, path parameter / relative resolution.
5. Hostile-config test with `set_var`: accepted, child process.
6. Git not fully hermetic: accepted, full recipe in criterion 2.
7. Head parentage undefined: accepted, criterion 9.
8. Full copies per head: accepted, edit table over one base.
9. Missing criteria: accepted, criteria 4, 5, 7, 9, 10 added or split.
10. Vacuous test and criterion 10: accepted, dropped.
11. Ignored cargo test captured by the workspace: accepted, copy with `[workspace]`.
12. Criterion 9 vs D-2: accepted, structure first, SHAs pinned in T-3, said in criterion 11.
13. Secrets scan: accepted, `gitleaks` once locally in T-5.
14. Task order: accepted, law base (`law compile --check`) before the generator.
15. Weak T-3 wrong case: accepted, pinned-SHA comparison.

Note: Rust code lives under crates/agents/tests/common because the repo's dogfooding check forbids Rust files outside a Cargo package; data stays in fixtures/mvp/atlas.
