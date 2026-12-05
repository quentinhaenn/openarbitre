# `arbitre diff check`: import boundaries

`arbitre diff check` reads `.arbitre/invariants.toml` at the root of the git repository and fails when code breaks a declared import boundary. It needs no network and no AI, writes nothing, and runs nothing from the repository. The module must be enabled: `arbitre module enable --module diff`.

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
- Each `[[invariant]]` has `name` (unique), `description` (shown with every violation), `from` and `never_imports` (a non-empty list). Module names are tagged with their language: `rust:crate::module`.
- A name covers its submodules by whole segments: `rust:std` covers `rust:std::fmt`, not `rust:stdx`. Crates that do not exist yet may be listed in `never_imports`.
- `[[bypass]]` (`file`, `invariant`, `reason`) accepts one unreadable file for one invariant. Bypasses are listed in every report and never hide a violation.
- If any part of the file is wrong, the whole file is refused (exit 3) and every problem is listed with its line and column.

## Exit codes

| Exit | Meaning |
|---|---|
| 0 | pass, or no invariant declared |
| 1 | `check_failed`: a violation, or a file in scope the reader could not read entirely |
| 2 | usage |
| 3 | `invariants_refused`, `not_a_repository`, `repository_unreadable` |
| 4 | module `diff` not enabled |

The report lists `violations`, `unreadable`, `bypassed`, `suspect` (an invariant whose `from` matches no code: probably a typo or a rename) and `not_checked` (source files in a language no reader handles). Only violations and unreadable files change the verdict.

## What counts as an import (Rust)

- Every `use` leaf (groups, globs, renames, `pub use`), `extern crate`, and any path written in code or in a macro argument that starts at a crate, a known module or `crate`/`self`/`super`. The location is the first character of the leaf.
- Boundaries are **direct**: `A -> B -> C` does not break "A never imports C".
- The check reads the files git does not ignore (tracked or not), as they are on disk.

## Limits

- **Macros**: module-level macro bodies are re-parsed as items; imports inside `macro_rules!` bodies, produced by expansion, or in a macro body that does not parse as items (`cfg_if!`) are not seen.
- `#[path]`, `include!` and `cfg`-gated `mod` are not followed. A `.rs` file outside the standard Cargo layout (custom `[lib] path`) is listed in `not_checked`.
- Integration tests, benches, examples and build scripts are not covered by a rule on their package (rules cannot name them).
- Paths follow the edition-2018 rules whatever the edition; 2015 crates may be misresolved. Code paths beginning with a local type that shares a crate name are not distinguished.
- Until the judge compares base and head (ST-24), a PR that weakens or deletes an invariant passes the check; `.arbitre/` is protected by the judge once it runs the check.
