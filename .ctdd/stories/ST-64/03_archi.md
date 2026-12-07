# Architecture: ST-64, decision summary of a pull request

## Traceability
- `01_story.md`, `02_specs.md` (RG-ST64-1 to 13, INV-ST64-1 to 7, cases 1 to 40, D-1 to D-8); code read: `crates/diff/src/{lib,check,repo}.rs`, `crates/cli/src/wiring/diff.rs`, `crates/cli/src/{call,modules,main}.rs`, `crates/core/src/{module,write,catalog}.rs`, `crates/sources/src/forge.rs`, `crates/cli/tests/support/conformance.rs`; designed against ST-24's merged specs and architecture (`check_against(cwd, base) -> Result<Value, ActionError>`, `repo::{read_invariants, read_invariants_at}`).
- **No foundation amendment**: `arbitre-core` untouched; no frozen type changed (`ActionDescriptor`, `Module`, `Context`, `ModuleStore` used as they are); new record layouts are in the module's own namespace (not in the frozen list); error ids are added, never removed; no new crate, no new dependency (`toml_edit` is already in `arbitre-diff`; the glob is 20 lines).

## Summary
Same pipeline as ST-24, with a store at the end:

```
summarize:  root → head sha → data-only checkout → check_against(base) → report
            → declared names + zones → summary::from_report → store_summary
summary:    stored_summary(head) ── hit ──────────────────────────────→ answer
                    └─ miss → clone entry → head present? → same pipeline in the clone → answer (no store, no fetch)
summarize --pr: clone entry → (fetch refs/pull/n/head if missing) → same pipeline in the clone → store
hook:       pre-push (sh) → arbitre diff summarize --head <sha>  (always exit 0)
```

## Decisions and why

### Where the pieces live
| Piece | File | Zone | Why there |
|---|---|---|---|
| `Summary`, `from_report`, encode/decode of the record body | `crates/diff/src/summary.rs` (new) | **Full** | It is the merge gate's input (verdict, rule states): a wrong value lets a PR through or blocks one. |
| `zones.toml` parse, glob, zone of a path | `crates/diff/src/zones.rs` (new) | Std | Pure convention reader, caught by tests with literal expectations; not a trust boundary on its own (its output only fills `zones`). |
| Data-only checkout, zone-file and invariants reads at a sha, origin parse | `crates/diff/src/checkout.rs` (new) | Std | I/O shell around `git`, same hardened helper as `repo.rs` (made `pub(crate)`, a one-word visibility change in a Full file, no behaviour change). |
| Hook text and install | `crates/diff/src/hook.rs` (new) | Std | Pure text + one file write; the invariant "exit 0" is tested by running the script. |
| Actions, store read/write, clone entries, the one `git fetch` (`summarize --pr` only) | `crates/cli/src/wiring/diff.rs` | Gen (as ST-24) | Wiring only; the logic it calls is in `arbitre-diff`, except the fetch (network belongs to the wiring, INV-ST64-4). |
| Locator grammar | `crates/sources/src/forge.rs`: `pub fn pr_locator` | unchanged zone | One grammar for two callers (ST-33 reads, ST-64): `argv` calls it (boy-scout). |

`arbitre-diff` stays a library with no store and no network: it never sees `ModuleStore`. The wiring owns `store_summary` / `stored_summary` (a few lines over `ModuleStore::{state, apply}`) because they speak the store; the **codec** (`to_body`, `from_body`) is in `summary.rs` and is what the tests hit.

### No `Repo` port, no `Clones` port (D-2 of ST-24 again)
Same reasoning as ST-24's D-6: a trait for one implementation. The seam for tests is real temporary git repositories (as `repo.rs` listing is tested) and a local bare repository as `origin`.

### The report does not list the declared rules
ST-24's report says `counts.invariants` but not the names; `ok` rules cannot be derived from violations and weaknesses. Options: (1) ask ST-24 to add an add-only key; (2) re-read the two invariants files with `prepare`. Chosen (2): ST-24 is unmerged and frozen by its own review, `prepare` is cheap (the same text parsed once more), and a refused base file gives no names exactly as ST-24 treats it. Follow-up F-a (add `declared` to the ST-24 report) removes the second parse.

### Module isolation vs declared projects (the reopening of Q-1)
`arbitre/project/<name>` belongs to the foundation namespace; a module sees only its own namespace (`ModuleStore` has private fields, a frozen type; conformance check 4 enforces it). Reading projects from `diff` needs either a foundation amendment (a new `ModuleStore` read) or a back door (a second store handle opened from the wiring). Neither is taken. Chosen: the module keeps its **own** registry of clones, `diff/clone/<owner>/<repo>`, fed by the two commands the pilot or an agent runs inside a clone (`summarize`, `hook install`) and re-verified at use (path exists, origin matches). Consequence: a PR of a repository where neither command ever ran has no clone entry, so the fallback answers `pr_not_local`: the fallback serves clones the pilot already works in, not any declared project. Q-3 asks whether to amend the foundation instead (option P), and the registry is the single replaceable function `clone_of(owner, repo)`.

### Why a data-only checkout
`check_against` reads the working tree (ST-24 RG-ST24-2: "head is the working tree"). A summary stored under a sha must not depend on uncommitted files (INV-ST64-1), and the hook runs on whatever state the pusher is in. Options: refuse on a dirty tree (blocks the push flow of anyone with a stray file), or check a throwaway checkout of the sha. Chosen: checkout; cost is one `git worktree add` (a checkout of the tracked files, seconds on a large tree). It is the judge's own technique (`CONTRIBUTING.md`: worktree of the head, hooks off, LFS smudge off). The checkout is registered in `.git/worktrees` for its lifetime: a killed process leaves an entry that the next run prunes (`git worktree prune` before `add`). `ponytail:` ceiling: tracked-file checkout per run; upgrade path = sparse checkout of the readers' extensions.

### The hook is shell, and always exits 0
Hooks run under `sh`; Windows git ships `sh`. The script is a fixed `const &str`, with no value interpolated except the sha read from stdin, which git guarantees to be 40 hex (the command validates it again: `summarize_input_invalid`). `hook install` writes only a file it owns (marker) or creates; it never edits or chains a foreign hook (D-7): chaining means parsing arbitrary shell. `exit 0` is the last line and every failure path is `||`-guarded; the test runs the real script under `sh` with a failing `arbitre` shim.

### One `body` field, the contract object
The record is the contract output encoded by the core's `encode`. A reader needs no schema migration while keys are add-only (the consumers ignore unknown keys; `from_body` accepts them). `decisions` (ST-26) is one more key later. A record is valid iff its `head` equals its id (INV-ST64-6): a copied or mis-keyed record is ignored, never answered.

### The read action is a pure read (D-5)
`diff.summary` writes nothing: no store write, no `git fetch` (it would write objects into a clone). Reason: the interface reads it through the GET route, and "no write by GET" is frozen (ST-35 INV-166). Alternatives: (a) as built, compute offline without storing when the head is in the clone, else `head_unavailable`; (b) declare it `mutating: true` (POST on the read route, breaks the agreed contract and ST-53's panel GET); (c) fill a cache on a miss (rejected: a GET would write). Chosen (a), decided by the orchestrator 2026-12-07 (Q-4). Cost named: an unsummarized PR whose head is in the clone is recomputed (one checkout and one check) on each call; the fetch for another contributor's PR moves to `summarize --pr`, run by the pilot or the agent.

## Existing patterns reused
- Functional core / imperative shell (`summary.rs`, `zones.rs` pure; `checkout.rs`, `hook.rs`, wiring do I/O).
- Hardened `git()` of `repo.rs` for every read; the plain machine `git` only for `hook install` (it must see `core.hooksPath`) and for `fetch` in `summarize --pr` (it must see the clone's credentials).
- `ActionError::refusal` / `tool_error` with stable ids and `with_data`, as ST-22.
- `ModuleStore::{state, apply}` with `Change::field`, as other modules write records; `Module::revalidate` for a damaged record, as other modules report theirs.
- The forge locator grammar of `arbitre_sources::forge`.

## Target changes
| File | Change | Zone |
|---|---|---|
| `crates/diff/src/summary.rs` (new) | `Summary`, `Rule`, `State`, `from_report`, `to_value`, `to_body`, `from_body`, `output_schema` | Full |
| `crates/diff/src/zones.rs` (new) | `Zones::parse(files)`, `zone_of`, `summarize(changed)`, glob | Std |
| `crates/diff/src/checkout.rs` (new) | `with_checkout(root, sha, f)`, `zone_files(root, sha)`, `default_base(root)`, `main_tree(root)`, `origin_repo(root) -> Option<(owner, repo)>`, `has_commit(root, sha)` | Std |
| `crates/diff/src/hook.rs` (new) | `HOOK`, `MARKER`, `install(dir) -> Result<Installed, HookError>` | Std |
| `crates/diff/src/repo.rs` | `git`, `run` become `pub(crate)` | Full (visibility only) |
| `crates/diff/src/lib.rs` | `pub mod` lines; `summarize(cwd, head, base) -> Result<Computed, ActionError>`: steps 1 to 6 of RG-ST64-5, no store | Full |
| `crates/cli/src/wiring/diff.rs` | descriptors for `diff.summarize`, `diff.summary`, `diff.hook.install`; `execute` by action name; store read/write; clone entries; the clone path (offline compute for `diff.summary`, `git fetch` and store for `summarize --pr`); `revalidate` | Gen |
| `crates/sources/src/forge.rs` | `pub fn pr_locator(&str) -> Option<(&str, &str, u64)>`; `argv` uses it | unchanged |
| `crates/web/ui/src/greyed.ts`, `greyed.test.ts` | text of `prs` | Gen |
| `AGENTS.md` | push-step bullet (RG-ST64-11), last task | doc |
| `docs/diff-check.md`, `CONTRIBUTING.md` glossary | "Decision summary", rows | doc |
| tests | `crates/diff/tests/{summary,zones,hook,checkout}.rs`, `crates/cli/tests/diff_summary.rs`, conformance run | tests |

## Output contract (what epic 4 reads)
`diff.summary` output, from RG-ST64-2: `{verdict, head, base, rules:[{name, state, violations}], zones:[...]}`. `diff.summarize` output: the same plus `written`. Errors of `diff.summary`: `pr_input_invalid` (refusal), `pr_not_local` (refusal), `head_unavailable` (refusal), `check_failed_unreadable` (tool error). `diff.summarize` adds `summarize_input_invalid` (usage-class refusal) and reuses `head_unavailable` and `check_failed_unreadable`; `diff.hook.install` adds `hook_foreign` (refusal). A consumer reads all four of the contract as "unreadable".

## Alternatives rejected
- A file watcher or daemon on the branch head (A-1 of the story).
- Storing next to the repository (`.git/arbitre/…`): invisible to the interface and the gate, and not synced.
- Keying by `pr` or `(pr, head)`: the same sha is the same code; the gate and the panel both hold the head.
- Making `diff.summary` compute every time (see D-5).
- Wrapping a foreign hook (D-7).
- Zones inside ST-24's report: ST-24's D-5 keeps `arbitre-diff`'s check repository-agnostic; `zones.rs` is the only place that knows the `.ctdd` convention and is separate from `check`.

## DDD zones
`summary.rs` Full (gate input); `zones.rs`, `checkout.rs`, `hook.rs` Std; `wiring/diff.rs` Gen. `zones.toml` of this story declares exactly this. `repo.rs` stays Full (visibility only).
