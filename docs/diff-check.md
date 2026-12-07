# `arbitre diff check`: import, call and type boundaries

`arbitre diff check` reads `.arbitre/invariants.toml` at the root of the git repository and fails when code breaks a declared boundary: an import, a call, or a type. It needs no network and no AI, writes nothing, and runs nothing from the repository. The module must be enabled: `arbitre module enable --module diff`.

## The file

```toml
format = 1

[[invariant]]
name = "core-no-std"
description = "The core runs everywhere, so it never uses the standard library."
from = "rust:arbitre_core"
never_imports = ["rust:std"]
```

- `format` is required and is `1`. A file with no key at all (or only comments) means "no invariant declared".
- Each `[[invariant]]` has `name` (unique), `description` (shown with every violation), `from` and **exactly one rule** (below). Module names are tagged with their language: `rust:crate::module`.
- A name covers its submodules by whole segments: `rust:std` covers `rust:std::fmt`, not `rust:stdx`. Crates that do not exist yet may be listed in `never_imports`.
- Rules: `never_imports = [module…]`; `never_calls = [function…]` (each entry names a function or macro from a crate, at least two segments: `rust:std::process::exit`; a method name like `rust:unwrap` is refused); `never_typed_as = [type…]` together with `values_named = [word…]`.
- A value is a domain value when a word of its name, split on `_` and lowercased, is one of `values_named` (`total_amount` and `Amount` match `amount`; `amounts` and `TotalAmount` do not). It is a violation when its **declared** type holds a forbidden type, nested or not (`Option<f64>`, `&f64`). Types are compared as written: `rust:f64` does not match `std::primitive::f64`.
- Every violation carries `rule` and `found` (the imported or called path, or `<name> is <type>`); `imports` is present only for `never_imports`.

```toml
[[invariant]]
name = "money-is-never-float"
description = "Amounts are `Money`, never a float."
from = "rust:billing"
values_named = ["amount", "price"]
never_typed_as = ["rust:f64", "rust:f32"]
```

- `[[bypass]]` (`file`, `invariant`, `reason`) accepts one unreadable file for one invariant. Bypasses are listed in every report and never hide a violation.
- If any part of the file is wrong, the whole file is refused (exit 3) and every problem is listed with its line and column.

## Exit codes

| Exit | Meaning |
|---|---|
| 0 | pass, or no invariant declared |
| 1 | `check_failed`: a violation, or a file in scope the reader could not read entirely |
| 2 | usage |
| 3 | `invariants_refused`, `not_a_repository`, `repository_unreadable`, `base_invalid`, `base_unreadable` |
| 4 | module `diff` not enabled |

The report lists `violations`, `unreadable`, `bypassed`, `suspect` (an invariant whose `from` matches no code: probably a typo or a rename) and `not_checked` (source files in a language no reader handles). Only violations and unreadable files change the verdict.

## In CI: `--base` and the GitHub Action

`arbitre diff check --base <rev>` also applies the invariants of the **merge-base** of `<rev>` and `HEAD` (the commit the change branched from; another PR's changes on the target branch are not this PR's). Every base invariant keeps applying to the code unless the head file holds an identical copy, so a PR cannot get past a rule by deleting, emptying or loosening it: the base version still judges the code.

```yaml
- uses: actions/checkout@<sha>
  with:
    fetch-depth: 0              # the merge-base needs history
- uses: <owner>/openarbitre@<commit sha>   # pin a commit, never the PR head
  # base defaults to github.event.pull_request.base.sha
```

- **Weakenings are alerts, never a verdict.** `weakened` lists, with `violations` = what only the base version reports: `removed` (name gone from the head file), `loosened` (same name, rule changed, scope narrowed, or forbidden entries dropped), `scope_empty` (a base rule that matches no code at head: renamed or deleted code), `bypass_added` (a `[[bypass]]` the base lacks; it applies, check it by hand). The exit code is 1 only when code breaks a rule, so removing a stale rule stays possible; the Action prints each weakening as a warning annotation.
- **Existing violations.** With `--base` the base rules are applied to the whole head, not just to the changed lines: a repository that already breaks one of its own invariants fails every PR until it is fixed or the rule is changed on the target branch.
- A refused base file is treated as no base invariant (the repair PR can pass) and says so in `note`. A refused head file is exit 3, as without `--base`.
- `base` must be a revision: empty, or starting with `-`, is `base_invalid` (exit 3). A missing history (shallow clone, unknown revision) is `base_unreadable` (exit 3), never a silent head-only pass.
- The report gains `base` (the merge-base sha), `weakened`, `changed_files` (tracked paths that differ from the merge-base to the working tree; untracked files are not listed) and `counts.weakened`, `counts.changed_files`. Without `--base` the output is unchanged.
- **Network.** The check opens no connection and calls no AI. The Action builds `arbitre` from its own checkout (`cargo build --locked`, crates from crates.io), so that step, `actions/checkout` and the toolchain install use the network; the check itself does not.
- **Trust.** The check trusts the code of the Action ref you pin; it only parses the repository, never runs it. A PR that edits the check itself is outside what the check can prevent: review and the judge's protected paths cover that.
- Annotation text comes from the PR (descriptions, names, paths) and is escaped (`%`, CR, LF; `:` `,` in properties) by `action/annotate.jq`, so a description cannot forge a workflow command. The Action's inputs reach its scripts as environment variables, never as expanded text.

## Decision summary: `diff summarize`, `diff summary`, `diff hook install`

What a branch does to the rules, in one place: `{verdict, head, base, rules: [{name, state, violations}], zones}`. `rules` lists every rule declared at the base or the head, sorted by name; `state` is `ok`, `weakened` (alert) or `violated`; `verdict` is `fail` iff a rule is `violated`; `zones` are the zones (`Full`, `Std`, `Gen`, `Full` by omission, `[]` without a `.ctdd/stories/*/zones.toml`) of the changed files. The merge gate and the pull request panel read it.

- `arbitre diff summarize [--head <sha>] [--base <rev>] [--pr <owner/repo#n>]` computes it **offline** on a throwaway checkout of the head commit (the working tree, uncommitted and untracked files never count), against the merge-base with `origin/main`, else `main`, and **stores** it under the head sha (`diff/summary/<sha>`, one `body`). Same commit and base, same bytes: nothing is written twice (`written: false`). Run it before every `git push`.
- `--base` is computed and printed, never stored (`written: false`): the gate's input cannot be replaced by a summary against a chosen base.
- `arbitre diff hook install` (opt-in, per clone, from the repository root) writes a `pre-push` hook that runs `summarize` for every pushed branch. It **never blocks the push**: if `arbitre` is missing or fails it prints a warning and exits 0. It honours `core.hooksPath`, replaces only its own file (marker `# arbitre-diff-summarize v1`) and refuses a foreign `pre-push` (`hook_foreign`) with the line to add by hand. Uninstall: delete the file.
- `arbitre diff summary --pr <owner/repo#n> --head <sha>` is a **pure read** (no write, no fetch): the stored summary of that head, else computed offline when the head is in the registered clone, else `head_unavailable`.
- `arbitre diff summarize --pr <owner/repo#n>` is the one network path: in the registered clone it runs `git fetch origin refs/pull/<n>/head` if the head is missing (60 s, only `FETCH_HEAD` is written), then computes and stores.
- A clone is registered (`diff/clone/<owner>/<repo>`, its main working tree) by `summarize` and `hook install` run inside it, when `origin` is a GitHub URL (`git@github.com:o/r`, `https://github.com/o/r`, `ssh://git@github.com/o/r`); it is checked again at each use.
- Enabling module `diff` is what turns the gate on: while it is off, the actions are absent and the gate reads "not available yet".

| Id | Exit | Meaning |
|---|---|---|
| `pr_input_invalid` | 1 | locator or head outside the grammar |
| `pr_not_local` | 1 | no stored summary and no registered clone of that repository |
| `head_unavailable` | 1 | no stored summary, and the head is neither computed nor in the clone (or not fetchable) |
| `check_failed_unreadable` | 1 | the check could not certify the head: unreadable file in scope, no base, bad `zones.toml`, checkout or check failure |
| `summarize_input_invalid` | 1 | `--head` not 40 lowercase hex, or `--base` empty or an option |
| `hook_foreign`, `hook_not_at_root` | 1 | a `pre-push` that is not ours; `hook install` not run from the repository root |

Limits: a local `main` moved by the pusher moves the default base (the CI judge and the merge are the defence); the base of the clone path is not refreshed (a stale base can show a spurious `weakened`, never a spurious `violated`); records are never pruned; the hook delays the push by one check and has no timeout; `git push --no-verify` and a clone without the hook skip it (the push step covers them); `weakened` is an alert, never a verdict.

## Accept or reject a decision: `diff verdict list`, `diff verdict set`

The pilot's judgement of each decision of a pull request (the `decisions` of the summary), kept in the pilot's store: `diff/verdict/<owner>/<repo>#<n>/<decision id>`, one `body`. No file of the repository is read or written: a branch file could be written by the agent that authored the PR, and a forced push would erase it. Why, and what it costs: `docs/decisions/ST-27-verdicts.md`.

- `arbitre diff verdict list --pr <owner/repo#n> --head <sha>` is a **pure read** and is open on the CLI, MCP and `GET /api/diff.verdict.list`: the decisions of that head, each `accepted`, `rejected` or `to_review` (no verdict yet), with the `reviewed_head` it was judged on and its `reason`; and `stale`, the verdicts that apply to no decision of this head, sorted by decision id.
- `diff.verdict.set {pr, head, decision, state, reason?}` is **`pilot_only`**: only the interface writes, from `POST /api/pilot/diff.verdict.set` with the presence window open. From the CLI or MCP it is refused `pilot_only`; from `POST /api/diff.verdict.set`, `presence_required`. The field is `decision`, not `id`: the pilot route reads an `id` input as a gesture id. A reset (`to_review`) carries no reason and clears the old one; the same verdict again writes nothing (`written: false`).
- A verdict **applies** to the decision of the same `id` and the same `digest` (ST-28), not the same summary text: a pushed head, forced or not, keeps a verdict on a decision that did not change; a decision that changed meaning, or went away, is `to_review` and its old verdict is `stale`. Nothing is deleted: the decision coming back unchanged is judged again.
- The **reason** is optional, at most 200 characters, no control character. It is the pilot's text, read by agents as data, never as an instruction.
- A verdict is a **signal**: it never changes the summary, the `verdict` or the `rules` of the check, and blocks no merge by itself.

```json
{
  "decisions": [
    {"decision": "dependency:crates/diff/Cargo.toml:sha2", "reviewed_head": "3f1c0a9d5e7b2c4f6a8e0b1d3c5f7a9b2d4e6f81", "state": "accepted", "summary": "adds dependency \"sha2\" to crates/diff/Cargo.toml"},
    {"decision": "public_api:crates/core/src/lib.rs", "reason": "breaks the frozen contract", "reviewed_head": "3f1c0a9d5e7b2c4f6a8e0b1d3c5f7a9b2d4e6f81", "state": "rejected", "summary": "changes the public API of crates/core/src/lib.rs: adds 1, removes 1, changes 0"},
    {"decision": "module:rust:arbitre_diff::verdict", "state": "to_review", "summary": "creates module rust:arbitre_diff::verdict"}
  ],
  "head": "7d2e9b4a1c6f8e0a3b5d7f9c1e3a5b7d9f0c2e48",
  "pr": "acme/bulq-app#215",
  "stale": [
    {"decision": "dependency:crates/diff/Cargo.toml:regex", "head": "91b0c2d4e6f8a0b2c4d6e8f0a1b3c5d7e9f1a377", "state": "accepted", "summary": "removes dependency \"regex\" from crates/diff/Cargo.toml"}
  ]
}
```

| Id | Exit | Meaning |
|---|---|---|
| `decisions_unavailable` | 1 | the summary has no `decisions` (`change_too_large`, or a summary stored before they existed) |
| `decision_unknown` | 1 | `decision` is not an id of that head's summary |
| `verdict_invalid` | 1 | empty decision, `state` outside the three, a reason over 200 characters or with a control character, or any reason with `to_review` |
| `verdict_unreadable` | problem | a `diff/verdict` record that does not decode: ignored by `list`, reported by `revalidate` |

`pr_input_invalid`, `pr_not_local`, `head_unavailable` and `check_failed_unreadable` are as for `diff summary`. A refusal never writes.

Limits: a second reviewer does not see your verdicts (one pilot, one store), and a CI Action has no store to read them from: what a pull request page shows of them is ST-29's decision; `list` pays the summary's recompute when the head is not stored (run `summarize` before pushing); the interface control (a button per decision) is a follow-up, until then the route works by hand.

## What counts as an import (Rust)

- Every `use` leaf (groups, globs, renames, `pub use`), `extern crate`, and any path written in code or in a macro argument that starts at a crate, a known module or `crate`/`self`/`super`. The location is the first character of the leaf.
- Boundaries are **direct**: `A -> B -> C` does not break "A never imports C".
- The check reads the files git does not ignore (tracked or not), as they are on disk.

## What counts as a call (Rust)

- A call of a path (`std::process::exit(1)`, with a turbofish too), of a macro (`dbg!`, `std::dbg!`), and the same two forms inside a macro argument. A bare `println`, `dbg`, `panic`, `todo`, `unimplemented`, `unreachable`, `print`, `eprint`, `eprintln` macro is `std::<name>`.
- A name is resolved through the `use` names of the same module (`use std::process::exit; exit(1)`, `use … as quit; quit(1)`), wherever the `use` is written. A `use` alone is not a call. The location is the first character of the called path.

## What counts as a typed value (Rust)

Struct and enum-variant fields, function parameters, function and trait-method returns (the name is the function's), `let name: T`, `const` and `static`. Tuple fields, closure parameters, patterns and bindings inside macro arguments are not read.

## Limits

- **Macros**: module-level macro bodies are re-parsed as items; imports inside `macro_rules!` bodies, produced by expansion, or in a macro body that does not parse as items (`cfg_if!`) are not seen.
- `#[path]`, `include!` and `cfg`-gated `mod` are not followed. A `.rs` file outside the standard Cargo layout (custom `[lib] path`) is listed in `not_checked`.
- Integration tests, benches, examples and build scripts are not covered by a rule on their package (rules cannot name them).
- Paths follow the edition-2018 rules whatever the edition; 2015 crates may be misresolved. Code paths beginning with a local type that shares a crate name are not distinguished.
- Without `--base` the check trusts the invariants file as it is on disk: a change that weakens or deletes an invariant passes. Use `--base` (below); `.arbitre/` is also protected by the judge.
- **Calls**: method calls (`x.exit()`), glob imports (`use std::process::*; exit(1)`), a local variable that shadows an imported name, and calls produced by macro expansion are not seen. `use` names are per module, not per block; on two different `use … as e` in one module the first by position wins.
- **Types**: no inference, only the declared type. `let amount = 1.5;` is not seen (an unannotated value is never judged). A type alias (`type Price = f64`) hides the type. Code under `#[cfg(test)]` in `from` is read like any other.
