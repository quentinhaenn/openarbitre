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
| 3 | `invariants_refused`, `not_a_repository`, `repository_unreadable` |
| 4 | module `diff` not enabled |

The report lists `violations`, `unreadable`, `bypassed`, `suspect` (an invariant whose `from` matches no code: probably a typo or a rename) and `not_checked` (source files in a language no reader handles). Only violations and unreadable files change the verdict.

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
- Until the judge compares base and head (ST-24), a PR that weakens or deletes an invariant passes the check; `.arbitre/` is protected by the judge once it runs the check.
- **Calls**: method calls (`x.exit()`), glob imports (`use std::process::*; exit(1)`), a local variable that shadows an imported name, and calls produced by macro expansion are not seen. `use` names are per module, not per block; on two different `use … as e` in one module the first by position wins.
- **Types**: no inference, only the declared type. `let amount = 1.5;` is not seen (an unannotated value is never judged). A type alias (`type Price = f64`) hides the type. Code under `#[cfg(test)]` in `from` is read like any other.
