# Labelling the extractor eval set

You write, for each pull request of the set, the decisions that pull request makes. They are the gold the extractor of ST-26 is measured against (ST-25). About 2 hours for about 40 cases, in two sittings of about 20; you may stop at 30. `status` shows where you are and resumes after any pause.

```
cargo run -q -p arbitre-diff --bin diff-eval -- status
```

It validates every case file, lists any refusal as `path:line:column: text`, and prints what is left and the next three cases with their links. Run it after every handful of cases. When it prints `to label: 0` and no refusal, you are done.

**Do not run or read any extractor output while labelling.** The labels must not be anchored on what the extractor says.

## The five categories

A decision has a `category` and the `files` (from the case's `changed` list) where it shows. `other` is only for your own bookkeeping: it is counted, never scored.

| `category` | The pull request... | Real example |
|---|---|---|
| `dependency` | adds, removes or changes a dependency | new workspace dependencies in `Cargo.toml` |
| `public_api` | adds, removes or renames something other code can call: an exported function, type, trait, command, error id | a new `pub type` in a library root |
| `migration` | changes the shape of stored data: an SQL migration, a record layout, a schema | a new file under `migrations/` |
| `module` | creates, moves, splits or deletes a module or a crate | deleting the `crates/web/` crate |
| `config` | changes how the thing is built, run or checked: CI, lints, tool settings, a zones file | a `.yml`, a `.toml` other than `Cargo.toml`, anything under `.github/` |
| `other` | decides something none of the five names (documentation, tests); not scored | a decision record under `docs/` |

## The rules

1. **One decision per intent, not per file.** A decision lists every file where its intent shows. A pull request with 40 changed files and 5 intents has 5 decisions.
2. A file may appear in two decisions (a `Cargo.toml` that adds a dependency and a workspace member: `dependency` and `module`).
3. Behaviour changes inside a function are not structural: no decision. A pull request that only does that decides nothing: `cosmetic = true` (the flag means "no structural decision", not only "formatting").
4. `Cargo.lock` alone is not a decision. With a `Cargo.toml` change it follows it; you do not list it. A `Cargo.toml` change that touches no dependency (a feature, a target setting, metadata, a version) is `config`.
5. Renaming an exported item is a `public_api` decision; renaming a private one decides nothing.
6. A pull request that only formats, fixes a typo, rewrites a comment or renames something private decides nothing: set `cosmetic = true` and write no decision. A case with a decision and `cosmetic = true` is refused.
7. Tests and documentation travel with the decision they accompany. Alone, they are `other` (or `cosmetic` when they only fix wording).

## What you edit in a case file

```toml
labelled = false        # set to true when the case is finished
cosmetic = false        # true when the pull request decides nothing

# ---- verifier violations (generated, do not edit) ----
# ---- end of verifier violations ----

# ---- Decisions: yours below this line ----
[[decision]]
category = "public_api"          # dependency | public_api | migration | module | config | other
files = ["crates/sqlite/src/lib.rs"]
summary = "one line, optional"
```

Everything else (`id`, `repo`, `pr`, `title`, `base`, `head`, `split`, `changed`, the violations region) is generated: leave it. `files` must come from `changed`; a typo is refused with its line. A `labelled = false` file may hold half-written decisions: it is checked but not scored.

## Procedure per case

1. Read `title` and `changed`. That is often enough.
2. Open the link only when the intent is unclear (about one case in two).
3. Write the decisions, or `cosmetic = true`; set `labelled = true`.
4. Never look at an extractor's output; do not change `split`.

## Three worked examples

These are real changes of this repository (`git show <hash>`).

**A dependency bump: `93f4f5c`, "A-7 dependencies for serve, docs".** Files: `Cargo.toml`, `CONTRIBUTING.md`, `docs/decisions/ST-01-dependencies.md`. The root `Cargo.toml` gains four workspace dependencies; the two documents record the decision.
```toml
[[decision]]
category = "dependency"
files = ["Cargo.toml"]

[[decision]]
category = "other"
files = ["CONTRIBUTING.md", "docs/decisions/ST-01-dependencies.md"]
```

**A change that removes a module: `a0cd952`, "remove the Leptos interface".** Files: the whole `crates/web/` crate deleted (sources, `Cargo.toml`, assets), the root `Cargo.toml` and `Cargo.lock`, a few lines in `crates/cli/src/serve/`, two decision records. Two intents: the crate goes away, and its dependencies go with it (list `Cargo.toml`, not `Cargo.lock`). The edits in `crates/cli/src/serve/` and the records follow the first intent.
```toml
[[decision]]
category = "module"
files = ["crates/web/src/lib.rs", "crates/web/src/main.rs", "crates/web/src/card.rs"]   # every deleted source, in practice

[[decision]]
category = "dependency"
files = ["Cargo.toml"]
```

**A refactor that decides almost nothing: `96caed3`, "split load_part ... name the facet row type".** Four files, 208 lines added, 182 removed, almost all of it splitting private functions in `crates/memory/src/part.rs` and `reconcile.rs`: behaviour inside functions, not structural. One line is: `crates/sqlite/src/lib.rs` gains `pub type FacetRow`, a public name. One decision, one file.
```toml
[[decision]]
category = "public_api"
files = ["crates/sqlite/src/lib.rs"]
summary = "names the facet row type"
```
The repository's history holds no pure typo or formatting pull request, so `cosmetic = true` has no worked example here: it is the whole answer for such a pull request, with no `[[decision]]`.
