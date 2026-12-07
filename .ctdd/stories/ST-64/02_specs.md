# Specifications: ST-64, decision summary of a pull request

## Traceability
- Story `01_story.md` (contract with epic 4, A-1 offline first), `arbitrations.md` (Q-1, Q-2, A-1 decided; Q-3 to Q-6 new, defaulted).
- Predecessors: `.ctdd/stories/ST-24/02_specs.md` (report keys `verdict`, `base`, `violations[]`, `weakened[]`, `changed_files`, `unreadable[]`; code not merged yet), ST-22/ST-23 (rule families, `Invariants`), ST-53 `02_specs.md` RG-ST53-3.8 (the gate reads `diff.summary`), ST-49 (projects).
- Code read: `crates/diff/src/{lib,check,repo}.rs`, `crates/cli/src/wiring/diff.rs`, `crates/cli/src/{call,modules,main}.rs`, `crates/core/src/{module,write,catalog}.rs`, `crates/cli/tests/support/conformance.rs`, `crates/sources/src/forge.rs` (locator grammar), `crates/memory/src/ops.rs` (projects), `CONTRIBUTING.md` (zones, frozen contract), `AGENTS.md`.
- Ids: `RG-ST64-n` rules, `INV-ST64-n` invariants, `D-n` decisions within the specs' latitude. Everything of ST-24 is quoted, not restated.
- No screen: the only user-facing texts are CLI lines, written in the rules below. No `01b_ux.md`.

## Glossary
| Term | Meaning |
|---|---|
| summary | The object of the contract: `{verdict, head, base, rules[{name, state, violations}], zones}`. |
| head | Full 40-hex lowercase commit sha the summary describes. |
| default base | `origin/main` if that ref exists, else `main`; ST-24's `--base <rev>` then takes the merge-base with the head (RG-ST24-2). |
| record | The stored summary: store record `diff/summary/<head>` (RG-ST64-4). |
| clone entry | Store record `diff/clone/<owner>/<repo>` giving the path of a local clone (RG-ST64-8). |
| data-only checkout | A throwaway `git worktree` of one sha, hooks off, removed after use (RG-ST64-5). |

## Rules

### RG-ST64-1: input grammar of `diff.summary`
Input `{pr, head}`, both required strings. `pr` is `<owner>/<repo>#<n>`: `owner` and `repo` non-empty, characters `[A-Za-z0-9._-]`, never `.` or `..`; `n` decimal digits, non-empty, no leading zero (the grammar of `arbitre_sources::forge`, one function shared, T-9). `head` is exactly 40 characters of `[0-9a-f]`. Anything else: refusal `pr_input_invalid`, nothing read. Checked first (RG-ST64-6 order).

### RG-ST64-2: the summary, a pure function of the ST-24 report
`from_report(report, declared, zones) -> Result<Summary, Unreadable>` with `report` the ST-24 `Value` (`data` of `check_failed`, or the success value), `declared` the set of rule names of base ∪ head (RG-ST64-5 step 5), `zones` as RG-ST64-3.
1. `Unreadable` if the report lacks `base` (a report made without `--base`), or `unreadable[]` is non-empty. A file in the scope of a rule that the reader could not read means the check cannot certify the head: `check_failed_unreadable` (fail closed; a `[[bypass]]` lifts it, ST-22).
2. `names` = `declared` ∪ `invariant` of every `violations[]` entry ∪ `invariant` of every `weakened[]` entry.
3. For each name: `violations` = number of `violations[]` entries whose `invariant` is the name; `state = "violated"` if that count is above 0, else `"weakened"` if `weakened[]` has an entry for the name (whatever its `kind`, unknown kinds included), else `"ok"`. Weakened rules carry `violations: 0`. A removed rule the head code still breaks is `violated` (the union applies the base rule to the head code, RG-ST24-4).
4. `rules` sorted by `name` (UTF-8 byte order), one entry per name. `verdict = "fail"` iff some rule is `violated`, else `"pass"` (so a report whose `verdict` is `fail` for another reason than violations cannot reach here: reason 1).
5. `head` is the head sha given by the caller; `base` is the report's `base`; `zones` as RG-ST64-3.
Pure: no I/O, no clock.

### RG-ST64-3: zones of the changed files
`zones` = the distinct zones of `changed_files` (ST-24), in the order `Full`, `Std`, `Gen`.
- Source: every `.ctdd/stories/*/zones.toml` **in the tree of the head sha** (`git ls-tree -r --name-only -z`, then `git cat-file blob`), the convention of `CONTRIBUTING.md` "Zones". Top-level keys `Full`, `Std`, `Gen`, each a list of string patterns; another key, another type or unparsable TOML: the whole read fails → `Unreadable` (`check_failed_unreadable`, message names the file; the judge is red on the same input).
- Pattern: relative to the root, `*` and `?` stay within a segment, `**` covers zero or more segments (`PurePosixPath.full_match`); any other character is literal (bracket sets are not supported: a pattern with `[` is refused as a read failure, so the limit is loud).
- A path's zone is the strictest pattern covering it (`Full > Std > Gen`); uncovered: `Full`. No `zones.toml` file in the tree: `zones = []` whatever `changed_files` holds (AC-4). `changed_files = []` gives `[]`.

### RG-ST64-4: the record
- Namespace `diff`, category `summary`, id = the head sha (40 hex), one field `body` = `arbitre_core::encode` of the contract output (`verdict, head, base, rules, zones`; keys in the core's canonical order).
- **Write** (`store_summary`): if the record's `body` already equals the new bytes, **no write** (INV-ST64-2); otherwise one `apply` of the field (last write wins: a later computation for the same head replaces the earlier one, D-3). A record is never deleted by this story.
- **Read** (`stored_summary(head)`): `Some(summary)` iff the record exists, `body` decodes, has the contract shape, and its `head` equals the id. Anything else is `None` (a damaged record is recomputed, not trusted). `Module::revalidate` reports a record that fails this as problem `summary_unreadable`.
- Only `diff.summarize` writes (RG-ST64-5, 7); `diff.summary` is a pure read. Nothing else of the module's namespace changes.

### RG-ST64-5: `diff.summarize` (write)
Catalogue action `diff.summarize`, `mutating: true`, `logged_as: None`, offline (`requires_network` empty). CLI: `arbitre diff summarize [--head <sha>] [--base <rev>] [--pr <owner/repo#n>]`. Input: `head` optional (40 hex lowercase, default `HEAD`), `pr` optional (locator as RG-ST64-1; with `pr`, the root is the registered clone and the head is resolved by RG-ST64-7.2 when `head` is absent), `base` optional (ST-24's rule: non-empty, not starting with `-`). Output: the contract output plus `written` (bool: `false` when an identical record existed). Order:
1. Repository root of the working directory (`not_a_repository` as ST-22). Head = `git rev-parse --verify --end-of-options <head>^{commit}`; absent: refusal `head_unavailable`.
2. Base: the input `base`, else the default base; neither ref exists: `check_failed_unreadable` ("no base: origin/main and main are absent; pass --base").
3. Data-only checkout of the head sha (RG-ST64-9): the check never reads the working tree, so uncommitted or untracked files cannot change a summary stored under a sha (INV-ST64-1).
4. In the checkout, `arbitre_diff::check_against(path, Some(base))`: `Ok(v)` and `Err(check_failed)` with `data` give a report; any other error (`invariants_refused`, `base_unreadable`, `base_invalid`, `repository_unreadable`) is `check_failed_unreadable` with the underlying id and message in its message.
5. Declared names: head file read in the checkout (`read_invariants`), base blob (`read_invariants_at(root, base_sha)`, `base_sha` = report `base`), each through `prepare`; a refused or absent file contributes no names (ST-24 treats a refused base as empty; a refused head never reaches here). Names of both, union.
6. Zones (RG-ST64-3), `from_report` (RG-ST64-2). `Unreadable`: `check_failed_unreadable`, **nothing stored**.
7. **Store only the default base** (D-4, Q-6): the record is written only when no `base` input was given. With `--base` the summary is computed and printed, `written: false`, nothing stored: the gate's input cannot be replaced by a summary against a chosen base.
8. Register the clone (RG-ST64-8). A failure to register is ignored.
Human output (CLI, `render`): the value, as every action. Exit codes by category as everywhere: summary `fail` is **not** an error (exit 0): the verdict is data.

### RG-ST64-6: `diff.summary` (read)
Catalogue action `diff.summary`, `mutating: false`, `requires_network` empty. A **pure read**: no store write, no `git fetch`, no object written into the clone (frozen serve rule "no write by GET", ST-35 INV-166; D-5, Q-4). Input as RG-ST64-1. Output: the contract output, nothing added.
1. RG-ST64-1 (`pr_input_invalid`).
2. `stored_summary(head)`: found, answer it. `pr` plays no part in this lookup (the same sha is the same code, whichever PR carries it).
3. Not found: the clone path (RG-ST64-7) in read mode: compute offline, **do not store**. Its errors are the answer.
Postcondition: on success `output.head == input.head`.

### RG-ST64-7: the clone path
Used by `diff.summary` (read mode: no fetch, no store) and `diff.summarize --pr` (write mode: fetch and store). `(owner, repo, n)` come from the locator.
1. **Clone** (Q-1, as reopened by Q-3): the clone entry for `lower(owner)/lower(repo)` (RG-ST64-8), re-verified now: its path is an existing directory, a git repository, whose `origin` URL (`git config --get remote.origin.url`, the raw value: `insteadOf` rewrites apply to the fetch, not to the identity) parses as `github.com` + `owner/repo` (ssh `git@github.com:o/r(.git)`, `https://github.com/o/r(.git)`, `ssh://git@github.com/o/r(.git)`, case-insensitive). No entry, or any check failing: refusal `pr_not_local`.
2. **Head present?** `git cat-file -e <head>^{commit}` in the clone.
   - **Read mode**: absent gives refusal `head_unavailable` (not computed and not present locally). Never a fetch.
   - **Write mode (`summarize --pr`)**: absent triggers `git fetch --no-tags --quiet origin refs/pull/<n>/head` (Q-2), no destination ref (only `FETCH_HEAD` is written, no branch, no tag, no remote-tracking ref moves), deadline 60 s, `GIT_TERMINAL_PROMPT=0`, `core.fsmonitor=false`, no credential beyond what the clone already has. Without `--head`, the head is `FETCH_HEAD`'s commit; with `--head`, it must equal it. Then the head must exist as a commit; else refusal `head_unavailable` (network down, no such PR, or the PR's head moved on: the sha asked for is not the one fetched). The fetch runs in `crates/cli` wiring only; `arbitre-diff` opens no connection (INV-ST64-4).
3. Compute as RG-ST64-5 steps 2 to 6 in the clone (default base only). Read mode answers it and **stores nothing**; write mode stores it (RG-ST64-4) and answers it. The base is the clone's local `origin/main` or `main`, **not refreshed** (D-6, Q-4): `base` in the answer says which commit was used.
`summarize --pr` is the single network path of the story.

### RG-ST64-8: clone entries
Record `diff/clone/<lower(owner)>/<lower(repo)>`, field `path` = absolute path of the clone's **main working tree** (for a linked worktree, the directory that holds the shared `.git`; for a bare repository, the git directory), written by `diff.summarize` and `diff.hook.install` when `origin` parses as GitHub (RG-ST64-7.1) and the stored path differs. No entry is ever written from an unparsable origin. This replaces "the clone of a declared project" (Q-1) because a module cannot read another namespace (Q-3).

### RG-ST64-9: data-only checkout
`git -c core.hooksPath=<null device> -c core.fsmonitor=false worktree add --detach --force <tmp> <sha>` with `GIT_LFS_SKIP_SMUDGE=1`, in a fresh directory under the system temp dir (name from the process id and the clock), `GIT_*` of the environment removed (the `repo.rs` rule). Removed after the check with `git worktree remove --force`, also when the check fails; a `git worktree prune` runs before each add so the leftovers of a killed run do not accumulate. Nothing of the checkout is executed.

### RG-ST64-10: `diff.hook.install` (write)
Catalogue action `diff.hook.install` (CLI `arbitre diff hook install`), `mutating: true`, no input. Output `{path, state}` with `state` `installed` (file written), `unchanged` (our file already identical).
- Hooks directory: `git rev-parse --git-path hooks` with the machine's own git config (so `core.hooksPath` is honoured: unlike the check, this is exactly what the pilot configured). Created if missing. Hook path `<dir>/pre-push`, mode `0755` on Unix.
- **Content** (exact text, `HOOK`, in `hook.rs`): a POSIX `sh` script. Line 2 is the marker `# arbitre-diff-summarize v1`. For each line `<local ref> <local sha> <remote ref> <remote sha>` on stdin it skips a deleted ref (local sha all zeros) and refs outside `refs/heads/`, then runs `arbitre diff summarize --head <local sha>`, its standard output discarded and its standard error passed on. If `arbitre` is not on `PATH`: prints `arbitre: not found, decision summary skipped` to standard error. If the command fails: prints `arbitre: decision summary failed for <sha7> (the push goes on)`. **The script ends with `exit 0` on every path** (INV-ST64-3).
- **Existing file**: if it contains the marker, it is replaced by `HOOK` (state `unchanged` when the bytes already equal it). If it exists without the marker: refusal `hook_foreign`, message names the path and the line to add by hand (`arbitre diff summarize --head "$sha" || true` inside the hook's own loop); the file is not touched (D-7).
- Registers the clone (RG-ST64-8). Uninstall is deleting the file (docs); no action for it.

### RG-ST64-11: the agents' push step
`AGENTS.md`, section "Git and PRs", gains one bullet: before every `git push`, run `arbitre diff summarize` (it stores the decision summary of the pushed head; a failure is reported in the PR body and never a reason to skip the push; `arbitre diff hook install` makes git do it). Added in the last task, once the command is on `main` (T-8).

### RG-ST64-12: the greyed panel and the docs
`crates/web/ui/src/greyed.ts`: the `prs` entry's `story` field becomes `'ST-53 (merge), ST-24 and ST-64 (what it decides, rules that must hold)'`; `greyed.test.ts` asserts the text. `docs/diff-check.md` gains "Decision summary" (command, hook, record, `summarize --pr`, the limits of RG-ST64-13) and the exit/error table. Glossary rows in `CONTRIBUTING.md`: summary, record, clone entry, default base, data-only checkout.

### RG-ST64-13: stated limits (docs, not code comments)
Local main moved by the pusher moves the default base (the CI judge and the merge are the defence); the clone-path base is not refreshed; no pruning of records; the hook delays the push by the time of one check and has no timeout; `git push --no-verify` and a clone without the hook bypass it (the push step and the fallback cover them); `weakened` is an alert, never a verdict.

## Invariants
- INV-ST64-1: the summary stored under a sha is a function of that sha's tree, the base sha and the invariants and zones files in those two trees: uncommitted and untracked files never reach it.
- INV-ST64-2: recomputing for the same sha, base and code writes nothing (no new write in the log), and the answer is byte-identical.
- INV-ST64-3: `git push` never fails because of the hook: whatever `arbitre` does (missing, error, exit 3 or 4), the hook exits 0.
- INV-ST64-4: `arbitre-diff` opens no connection and runs no `git fetch`; the only network path is RG-ST64-7.2 in write mode (`summarize --pr`); `diff.summary` never reaches it.
- INV-ST64-7: `diff.summary` is a pure read: the store (every record, the log) and the clone's object database are byte-identical before and after any call, whatever the outcome.
- INV-ST64-5: `rules` lists every declared rule of base ∪ head exactly once, `ok` ones included, sorted; `verdict = fail` iff some rule is `violated`.
- INV-ST64-6: `diff.summary` never answers a summary whose `head` is not the input `head`.
- INV-ST64-7: `diff.summary` and `diff.summarize` write only in namespace `diff`; the `pr`'s repository is used only after RG-ST64-1 and only to find a registered clone.

## Case matrix (literal expectations)
Fixture G1: a temporary git repository with `.arbitre/invariants.toml` declaring `core-no-std` and `core-alone` (the R1 fixture of `crates/cli/tests/diff.rs`), `main` at commit A, a branch with commit B, and a `.ctdd/stories/ST-01/zones.toml` with `Full = ["core/**"]`, `Std = ["app/**"]`, `Gen = ["docs/**"]`.

| # | Case | Setup | Expected |
|---|---|---|---|
| 1 | Violation | B uses `std::fmt` in `core/src/money.rs` | `verdict` `fail`; `core-no-std` `violated`, `violations: 1`; `core-alone` `ok`, 0; `zones = ["Full"]` |
| 2 | Weakened only | B removes `core-no-std`, code clean | `pass`; `core-no-std` `weakened`, 0; `core-alone` `ok` |
| 3 | Removed and violated | B removes `core-no-std`, code uses `std::fmt` | `fail`; `core-no-std` `violated`, 1 |
| 4 | Clean | B edits a doc | `pass`; both `ok`; `zones = ["Gen"]` |
| 5 | Zone order and dedup | B touches `docs/a.md`, `app/x.rs`, `core/y.rs`, `core/z.rs` | `zones = ["Full","Std","Gen"]` |
| 6 | No zones file | G1 without the `zones.toml`, B touches a file | `zones = []` |
| 7 | Uncovered path | B touches `scripts/x.sh` with zones files present | `zones` contains `Full` |
| 8 | Strictest wins | two stories: `Gen=["core/**"]` and `Full=["core/money.rs"]`, B touches `core/money.rs` | `["Full"]` |
| 9 | Bad zones file | `zones.toml` with key `Fast` | `check_failed_unreadable`, message names the file, nothing stored |
| 10 | Unreadable code in scope | a file the reader cannot read, no bypass | `check_failed_unreadable`, nothing stored |
| 11 | Rules sorted, all present | three declared rules | names in byte order, one entry each |
| 12 | Stored by head | `summarize` on B, then `summary` with B's sha | answer equals the summarize output without `written`; no process but the store read |
| 13 | Offline | G1 with no remote, network observer cut | `summarize` and `summary` succeed, no connection attempt |
| 14 | Idempotent | `summarize` twice on B | second `written: false`; the log gains no write |
| 15 | New head, old kept | `summarize` on B, commit C, `summarize` on C | both sha answerable, each with its own `head` |
| 16 | Dirty tree | B summarized with an uncommitted edit adding a violation and an untracked file | stored summary is B's (case 4), working tree untouched, `git status` unchanged |
| 17 | `--head` other than HEAD | `summarize --head <B>` while HEAD is C | record for B |
| 18 | `--base` is computed, not stored | `summarize --base <A>` | `written: false`, `summary` for B still fails with `pr_not_local` |
| 19 | No base ref | repo without `main` or `origin/main`, no `--base` | `check_failed_unreadable`, "no base" |
| 20 | Head unknown | `summarize --head <40 hex absent>` | `head_unavailable` |
| 21 | Bad input | `summarize --head ABC`, `--base -x` | `summarize_input_invalid`, exit 2 class, nothing run |
| 22 | `pr_input_invalid` | `pr` = `a/b#0`, `a/b#01`, `a/../x#1`, `a b/c#1`, `a/b`, empty; head uppercase, 39 chars, 41 chars | `pr_input_invalid` each, before any read |
| 23 | `pr_not_local` | no record, no clone entry | `pr_not_local` |
| 24 | Entry points to a deleted path / origin mismatch | entry then clone removed or origin changed | `pr_not_local` |
| 25 | `summarize --pr` fetches | no record; clone entry; `remote.origin.url = https://github.com/o/r` with `url.<bare path>.insteadOf = https://github.com/o/r`, the local bare repository holding `refs/pull/7/head` = B; `summarize --pr o/r#7` | fetched, computed, stored, answered; then `summary` for B needs no fetch |
| 26 | Head present, no fetch | B already in the clone; `summarize --pr o/r#7`, and `summary` | no `git fetch` run by either (a fetch shim fails the test if called) |
| 27 | Head not fetchable | `refs/pull/7/head` absent, or points to another sha; `summarize --pr` | `head_unavailable`, nothing stored |
| 28 | Fetch writes no ref | after case 25 | `git for-each-ref` identical, `FETCH_HEAD` only new |
| 41 | `summary` is a pure read | no record; B present in the clone; then B absent from the clone (the bare remote holds it) | first: computed and answered, records, log and the clone's object listing unchanged, a second call identical; second: `head_unavailable`, no fetch (shim), store and objects unchanged |
| 29 | Damaged record | body not JSON, or `head` differs from id | treated as absent: computed offline by `summary` (not stored), recomputed and replaced by `summarize`, else `pr_not_local`; `revalidate` reports `summary_unreadable` |
| 30 | Mismatch refused | record stored under id X whose body says head Y | never answered for X (INV-ST64-6) |
| 31 | Hook install, fresh | clone without `pre-push` | file with the marker, mode 0755, `installed`; second run `unchanged` |
| 32 | Hook foreign | existing `pre-push` without marker | `hook_foreign`, file bytes unchanged |
| 33 | Hook honours `core.hooksPath` | `git config core.hooksPath .githooks` | file under `.githooks/` |
| 34 | Hook on a real push | clone with hook, bare remote, `git push origin branch` | push succeeds; record for the pushed sha exists |
| 35 | Hook never blocks | push with `arbitre` absent from `PATH`; with `ARBITRE_STORE` unwritable; with module `diff` disabled (exit 4) | push exit 0 each time, a warning line on stderr |
| 36 | Hook skips deletions and tags | `git push origin :branch`, `git push origin tag` | no `summarize` run |
| 37 | Linked worktree | `summarize` from `git worktree add` of the clone | clone entry holds the **main** working tree, not the linked one |
| 38 | Concurrency | two `summarize` for the same sha at once | both exit 0, one record |
| 39 | Greyed panel | `greyed.test.ts` | `prs.story` contains `ST-24` and `ST-64` |
| 40 | Conformance | the existing suite with `diff` enabled | checks 1 to 7 pass, `diff.summarize` wrote only namespace `diff` (check 4), the network observer saw nothing (cut mode) with minimal inputs |

## Decisions within the specs' latitude
- D-1: the contract output is stored as is (no wrapper, no version key): the record is what the gate reads; new keys are add-only on the contract and so on the record.
- D-2: the declared names are re-read (head file, base blob) instead of asked of ST-24, so ST-24's code is untouched. ST-24 could expose them later (follow-up F-a).
- D-3: last write wins on the same head; an overwrite happens only when bytes differ, and only for the default base (D-4).
- D-4: a summary computed against a chosen `--base` is never stored, so the pilot's gate input cannot be replaced from the command line or through MCP (residual: moving local `main` is not prevented, Q-6).
- D-5: `diff.summary` is a pure read (no store write, no fetch): the interface reads it through the GET route and "no write by GET" is frozen (ST-35 INV-166). Computed without storing, on every call while no record exists; the pilot stores through `summarize` (`--pr` for another contributor's PR). Q-4.
- D-6: `summarize --pr` does not fetch the base: Q-2 allows `refs/pull/<n>/head` only.
- D-7: a foreign `pre-push` is never edited or chained: refuse and say how.
- D-8: a rule that a weakening and a violation both touch is `violated`; `weakened` carries 0 violations.

## Open questions
`arbitrations.md`: Q-3 (clone lookup, reopens Q-1), Q-4 (decided: pure read; stale base documented), Q-5 (ST-53's gate must pass `head`), Q-6 (`--base` computes but does not store); Q-3, Q-5, Q-6 defaulted, pending Quentin.
