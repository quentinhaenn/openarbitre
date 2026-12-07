# Specifications: ST-24, PR check in CI

## Traceability
- Story `01_story.md`, UX `01b_ux.md`; cadre `02_specs.md` RG-15.1 to 15.3, CONFLIT-12, CONFLIT-17, D-2; predecessors `.ctdd/stories/ST-22/02_specs.md` (RG-ST22-x) and `.ctdd/stories/ST-23/02_specs.md` (RG-ST23-x, report shape `rule`, `found`, optional `imports`): unchanged unless restated here.
- Code read: `crates/diff/src/{lib,check,report,invariants,repo,facts}.rs`, `crates/cli/src/wiring/diff.rs`, `crates/cli/tests/diff.rs`, `.github/workflows/{ci,judge}.yml`, `scripts/lib/judge.py`.
- Ids: `RG-ST24-n` rules, `INV-ST24-n` invariants, `D-n` decisions within the specs' latitude.

## Rules

### RG-ST24-1: the `base` input
`diff.check` gains one optional string input `base` (`--base <rev>`). Absent: ST-22/ST-23 behaviour, byte for byte (INV-ST24-1). Present: RG-ST24-2 to 8 apply. A value that is empty or starts with `-` is refused: tool error `base_invalid`, exit 3, nothing is run (D-1: an argument can never be read by git as an option).

### RG-ST24-2: the base, resolved once
`base_sha = git merge-base <rev> HEAD`, resolved with the hardened `git` of `repo.rs`, the revision passed after `--end-of-options` as `<rev>^{commit}`. If `<rev>` does not exist, is not a commit, or shares no history with `HEAD` (shallow clone, unrelated histories): tool error `base_unreadable`, exit 3, message as in UX. There is no fallback to head only (AC-2.5). `base_sha` is reported (`base`, full 40-hex).
"Head" is the working tree, as ST-22 (files git does not ignore, as on disk); `HEAD` is used only to find the merge-base.

### RG-ST24-3: the invariants at base
Read `.arbitre/invariants.toml` as a blob of `base_sha` (`git ls-tree -z <sha> -- <path>`, then `git cat-file blob <sha>:<path>`; no worktree checkout).
- No entry: base set is empty (the PR may be the one that adds the file).
- Entry that is a symbolic link (mode 120000), a directory or not valid UTF-8: same refusal reasons as the head file (RG-ST22-1.1), reported as problems of the base file.
- Parsed with the same readers and rules as head (ST-22/ST-23). If the base file is **refused**, the base set is empty and `note` says `base invariants file refused (N problems): treated as none` (A-4); the check goes on.

### RG-ST24-4: union
`union(base, head)` is the head's invariants followed by every base invariant not equal (all fields) to a head invariant of the same name; bypasses likewise (head's, then base's not already present). Order inside the union is irrelevant to the report (INV-ST24-3). Both sets are applied to the head code with the unchanged ST-22/ST-23 matching.
- A base invariant is therefore always applied unless the head holds an identical copy (then it is the same rule).
- `counts.invariants` is the number of distinct names in the union.
- **Nothing declared** (RG-ST22-3.1) now means the union is empty. A head file that is absent, empty or comments-only does not end the check while the base set is not empty (AC-1.3).
- The head file is read first and is refused as in ST-22 (exit 3 `invariants_refused`) before anything of the union is judged (INV-ST22-6 order kept, RG-ST24-8).

### RG-ST24-5: violations of the union
A violation is as ST-23 (every rule family). The dedup key is `(at, invariant, rule, found)`: the description printed is the head version's when both fire, else the one that fires. `violations` stays sorted as ST-22 (RG-ST22-2.8).
For each removed or loosened invariant, `weakened[].violations` is the number of violations reported **only** by the base version (computed as the violations of the base set alone, minus those of the head set alone, for that invariant name).

### RG-ST24-6: weakenings (`weakened`)
One entry `{invariant, kind, detail, violations}`; list sorted by `(invariant, kind)`, `kind` order `bypass_added < loosened < removed < scope_empty`; only with `--base`.
1. `removed`: a base invariant whose name is not in the head set (a rename is a removal plus an addition).
2. `loosened`: same name in both, and the head version is **weaker**: the rule family differs; or the head `from` no longer covers the base `from` (`!head.from.covers(base.from)`); or, for `never_imports` and `never_calls`, some base entry is covered by no head entry; or, for `never_typed_as`, some base word is absent from the head words or some base type is covered by no head type.
   A head version that is equal, stronger (superset of entries, broader `from`), or differs only by description raises nothing.
3. `scope_empty`: an invariant of the **base** set that is not `removed` and matches no code at head (it is in `suspect`, RG-ST22-1.5). `violations` is 0.
4. `bypass_added`: a head bypass `(file, invariant)` equal to no base bypass; `invariant` is the bypass's, `detail` names the file; `violations` is 0.
Weakenings are alerts: they never change the verdict by themselves (A-2). `suspect` still lists the suspect invariants as ST-22 does; `scope_empty` is the PR-level reading of the same fact for rules that already existed at base.

### RG-ST24-7: report with `--base`
Add-only keys, present only with `--base`: `base` (string), `weakened` (list), `changed_files` (sorted, deduplicated paths from `git diff --name-only --no-renames -z <base_sha>`, i.e. base to the working tree, tracked files; untracked files are not listed, a limit noted in the docs), `counts.weakened`, `counts.changed_files`. Verdict unchanged: `fail` iff violations or unreadable (RG-ST22-2.3). Headline on failure: parts for violations, unreadable files and `N invariant(s) weakened` when `weakened` is non-empty, joined by `, `. The same value is `data` on `check_failed` and the value on success (AC-4.2). `output_schema` gains these as optional properties.

### RG-ST24-8: precedence (extends RG-ST22-2.6)
1. `not_a_repository` (root). 2. `base_invalid` (shape). 3. head file read and parsed: absent/empty is not final when a base is given; refused → `invariants_refused`. 4. `base_unreadable` (merge-base), then the base blob (RG-ST24-3). 5. union empty → "nothing declared" pass with the note. 6. list files (`repository_unreadable`), readers, verdict.

### RG-ST24-9: the Action (`action.yml`, composite, Gen)
- Inputs: `base` (default `${{ github.event.pull_request.base.sha }}`), `working-directory` (default `.`). Output `exit-code`.
- Steps: (1) build `arbitre` from the action's own checkout (`cargo build --release --locked -p arbitre --manifest-path "$GITHUB_ACTION_PATH/Cargo.toml"`, target dir under `$RUNNER_TEMP`) (A-6); (2) `ARBITRE_STORE=$RUNNER_TEMP/arbitre-store arbitre module enable --module diff`; (3) in `working-directory`, `arbitre diff check --json` plus `--base "$BASE"` when `BASE` is non-empty; capture stdout and the exit code, print annotations (the jq filter `action/annotate.jq`), print arbitre's own output, set output `exit-code`, exit with it.
- Every input reaches a script through an environment variable, never interpolated in a `run:` body (D-3).
- `BASE` empty: run without `--base` and print `::notice::no base revision: weakened invariants are not detected`.
- Annotations as UX. Escaping: `%` → `%25`, CR → `%0D`, LF → `%0A` in messages; also `:` → `%3A`, `,` → `%2C` in properties. The filter tolerates the three document shapes: success (`data` only), `check_failed` (`error` and `data`), tool error (`error`, no `data`).
- The Action reads only the repository and the base ref; it calls no network service and no AI provider; it needs `contents: read`.

## Invariants
- INV-ST24-1: without `--base` the output of `diff.check` is byte-identical to ST-23's.
- INV-ST24-2: for any head edit of the invariants file, every base invariant still applies to the head code unless the head holds an identical one (a head edit cannot reduce the union below the base set).
- INV-ST24-3: the report is a pure function of (head files, head invariants text, base sha, base blob, `git diff` names); permuting file order, facts order or union order changes nothing.
- INV-ST24-4: a weakening alone never changes the exit code; a removed or loosened invariant that the code violates always does (via its base version).
- INV-ST24-5: the check writes neither the repository nor the store and opens no connection (RG-15.1, INV-ST22-16).
- INV-ST24-6: no text of the repository reaches a workflow command unescaped.

## Case matrix (literal expectations)
Fixture R1 of `crates/cli/tests/diff.rs` (invariants `core-alone`, `core-no-std`; `core/src/money.rs` has `use std::fmt;` at line 1), made a two-commit history: commit A (base) then commit B (PR).

| # | Case | Base (A) | Head (B) | Expected |
|---|------|----------|----------|----------|
| 1 | No `--base` | I1 | `core-no-std` removed, money.rs uses `std::fmt` | exit 0 (ST-22/23 unchanged) |
| 2 | Removed and violated | I1, money.rs clean | `core-no-std` removed, money.rs uses `std::fmt` | with `--base A`: exit 1, 1 violation `core/src/money.rs:1:5`, `weakened = [{core-no-std, removed, …, violations: 1}]`, headline `diff check failed: 1 violation, 1 invariant weakened` |
| 3 | Removed, code clean | I1 | `core-no-std` removed, clean code | exit 0, `weakened` has the `removed` entry with `violations: 0` |
| 4 | File deleted | I1 | file deleted, code violates | exit 1; both invariants `removed` |
| 5 | File emptied (comments only) | I1 | comments only, code violates | as 4 |
| 6 | File deleted, code clean | I1 | file deleted | exit 0, two `removed`, not "no invariant declared" |
| 7 | Loosened: entry dropped | `never_imports=[store, app]` | `[store]`, code imports `demo_app` | exit 1; `loosened`, `violations: 1` |
| 8 | Loosened: scope narrowed | `from = rust:demo_core` | `from = rust:demo_core::money`, violation in `demo_core::other` | exit 1; `loosened` |
| 9 | Loosened: family changed | `never_imports=[std]` | same name, `never_calls=[rust:std::process::exit]` | `loosened` |
| 10 | Stronger / re-worded / added | I1 | extra entry; new description; a third invariant | no alert, `weakened = []` |
| 11 | Broadened entry | `rust:std::fmt` | `rust:std` (covers it) | no alert |
| 12 | Scope lost | `from = rust:demo_core` | crate dir renamed to `demo_kernel`, invariant text unchanged | exit 0, `scope_empty` for both invariants, `suspect` lists them too |
| 13 | Bypass added | I1 + unreadable file under scope, no bypass | bypass added for it | `bypass_added`; the unreadable entry is lifted (A-3); exit 0 |
| 14 | Base file absent | no file | file added, code violates | exit 1, `weakened = []`, `base` present |
| 15 | Base file refused | broken file | valid file, clean code | exit 0, `note` = `base invariants file refused (1 problem): treated as none` |
| 16 | Head file refused | I1 | broken file | exit 3 `invariants_refused` (head wins, precedence 3) |
| 17 | Missing history | any | `--base 0000…` or a shallow clone | exit 3 `base_unreadable` |
| 18 | `--base -x`, `--base ""` | any | any | exit 3 `base_invalid`, nothing run |
| 19 | Base is HEAD | any | any | `weakened = []`, `changed_files = []`, report equals no-base report plus the three keys |
| 20 | Same description both versions differ | base text "A", head text "B", both fire | | one violation, description "B" |
| 21 | Changed files | commit B touches `core/src/money.rs` and deletes `.arbitre/invariants.toml` | | `changed_files = [".arbitre/invariants.toml", "core/src/money.rs"]` |
| 22 | Determinism | cases 2, 4, 7 | file order shuffled; run twice | byte-identical, human and JSON |
| 23 | Merge-base | base branch advanced after the PR branched, with an unrelated invariant change | | the advance is neither a weakening nor in `changed_files` |
| 24 | Dogfood | this repository, `--base origin/main` | | exit 0, `weakened = []` |
| 25 | Action filter, hostile text | description `x%\n::error::forged` | | one `::error` line, text escaped to `x%25%0A::error::forged`, no second command |
| 26 | Action exit codes | cases 2 / 3 / 17 through the Action | | `exit-code` 1 / 0 / 3, job status red / green / red |
| 27 | Conformance, network cut | `diff.check` without and with a `base` | | exit in the allowed set, no connection (INV-ST24-5) |

## Decisions within the specs' latitude
- D-1: a `base` starting with `-` is refused before git sees it (`--end-of-options` as well).
- D-2: base and head are compared by the merge-base, not by the tip of `<rev>`: another PR's change on the target branch is not this PR's weakening (the judge does the same).
- D-3: action inputs travel as environment variables, never as expanded text in a script (workflow injection).
- D-4: kinds `scope_empty` and `bypass_added` ship as alerts; they are the first cut if the budget runs out (plan cut line).
- D-5: `changed_files` is the only new file-level fact; zone resolution (`zones.toml`) is the summary story's, not this one's (`diff` stays language- and repository-agnostic).
- D-6: no `Repo` port reuse and no new port: see `03_archi.md`.

## Open questions
`arbitrations.md`: A-1 to A-7, all defaulted.
