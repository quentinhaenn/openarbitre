# Specifications: ST-23, domain-type and forbidden-call rules

## Traceability
- Story `01_story.md`, UX `01b_ux.md`; cadre `02_specs.md` RG-14.2, RG-14.6, RG-15.3, INV-63, AMB-14; predecessor `.ctdd/stories/ST-22/02_specs.md` (RG-ST22-x: unchanged unless restated here).
- Code read: `crates/diff/src/{facts,check,invariants,report}.rs`, `rust/{mod,parse}.rs`, `.arbitre/invariants.toml`, `docs/diff-check.md`.
- Ids: `RG-ST23-n` rules, `INV-ST23-n` invariants, `D-n` decisions within the specs' latitude.

## Rules

### RG-ST23-1: one rule per invariant
An `[[invariant]]` has `name`, `description`, `from` (as ST-22) and **exactly one** rule:
- `never_imports = [module…]` (ST-22, unchanged);
- `never_calls = [function…]`: non-empty list of `rust:`-tagged paths, **at least two segments** (D-1), first segment a crate; same language as `from`; an entry may not cover `from` (as ST-22 `entry_ok`);
- `never_typed_as = [type…]` **and** `values_named = [word…]`: both required, both non-empty. Types are `rust:` paths (`rust:f64`, `rust:rust_decimal::Decimal`); a word is ASCII letters and digits, non-empty, no `_`, compared lowercase (D-2).

Refused, whole file, with position (RG-ST22-1.6): zero rules; two rules (naming both keys); `never_typed_as` without `values_named` and the reverse; an empty list; a one-segment `never_calls` entry; a bad word; an unknown key (message lists the three rules). Positions follow ST-22: the value for value problems, the table header for a missing key.

### RG-ST23-2: forbidden call
A **call fact** is `Reference { at, from, target }`: `at` is the first character of the called path as written, `from` the module holding the call, `target` the resolved path. A violation exists iff `inv.from.covers(call.from)` and some entry of `never_calls` covers `call.target` (whole segments, as ST-22).

### RG-ST23-3: what the Rust reader sees as a call (D-3)
1. A `call_expression` whose function is a path (`a::b(…)`, `f(…)`, `a::b::<T>(…)`).
2. A `macro_invocation` whose macro is a path (`dbg!`, `std::dbg!`). A bare macro of this fixed list resolves to `std::<name>`: `print println eprint eprintln dbg panic todo unimplemented unreachable` (D-4; `core::panic` is another path).
3. In a macro or attribute argument (tokens): a run `a::b` immediately followed by `(`.
Resolution: the call path's first segment is looked up in the `use` names of the **same module of the same file** (a leaf's last segment, or its `as` alias; globs excluded): if found, replaced by the leaf's full path; then resolved as a `use` path (RG-ST22-4.x). Else resolved as a code path (starts at a crate, `crate`/`self`/`super`, or a known module). Anything else (a local function, a method, a closure) is **not a call fact**. A `use` may come after the call: resolution happens after the whole file is read.
A `use` leaf is **not** a call: `use std::process::exit;` alone is no violation (AC-1.3).

### RG-ST23-4: domain value and its type (AMB-14, D-2, D-5)
A **typed fact** is `Typed { at, from, name, ty }`: one per type leaf of a binding's declared type; `name` is the binding's identifier, `ty` the leaf's path as written, `at` the leaf's first character, `from` the module.
Bindings read: struct and enum-variant fields (`name: T`), function parameters (`name: T`), function return (`name` = the function's name, `T` = return type), `let name: T`, `const`/`static name: T`. Tuple fields, closures' parameters, patterns other than a plain identifier, and bindings inside macro arguments are not read.
Type leaves: every `type_identifier`, `primitive_type`, or scoped type path inside the written type, generics, references, slices and tuples included (`Option<f64>` has `Option` and `f64`).
A violation exists iff `inv.from.covers(typed.from)`, some word of `values_named` equals (lowercase) a word of `typed.name` split on `_` (a `CamelCase` name is one word, lowercased: `Amount` yes, `TotalAmount` no, D-5), and some entry of `never_typed_as` **covers** `typed.ty` (whole segments, written path, no resolution: `rust:f64` does not match `std::primitive::f64`).

### RG-ST23-5: report
Each violation gains `rule` (`never_imports | never_calls | never_typed_as`) and `found`: the target path for imports and calls, `<name> is <type>` for types. `imports` stays and is present only for `never_imports` (schema: optional). Entries are deduplicated on (location, invariant, rule, found) and sorted as ST-22 (RG-ST22-2.8). `counts`, verdict, headline, exit codes: unchanged.

### RG-ST23-6: everything else is the same
Suspect (`from` matches no module), unreadable files and bypass (by `from` scope), not-checked, no-invariant note, determinism under permutation of file order: as RG-ST22 for every rule. A file in scope of a `never_calls` or `never_typed_as` invariant that cannot be parsed fully is `unreadable` like for imports.

## Invariants
- INV-ST23-1: the verdict is a pure function of (snapshot, invariants text); no clock, no network, no execution.
- INV-ST23-2: an ST-22 invariants file gives the same report as before, plus the `rule` and `found` fields, byte for byte otherwise.
- INV-ST23-3: a refused file applies no invariant of any family.
- INV-ST23-4: a call or typed fact is reported at most once per (location, invariant, rule, found).
- INV-ST23-5: permuting the order of files or of facts changes nothing in the report.

## Case matrix (literal expectations; file `crates/billing/src/lib.rs` unless stated)

| # | Case | Input | Expected |
|---|------|-------|----------|
| 1 | Full path call | `fn f(){ std::process::exit(1); }` L3, `never_calls=[rust:std::process::exit]` | violation at `…:3:5` rule never_calls, found `rust:std::process::exit` |
| 2 | Call through `use` of the function | `use std::process::exit;` L1, `exit(1)` L3 | one violation at the call `3:5`, none at L1 |
| 3 | Call through `use` of the module | `use std::process;` `process::exit(1)` | violation at the `process` token |
| 4 | Alias | `use std::process::exit as quit; quit(1)` | violation at `quit` |
| 5 | `use` after the call | call L2, `use` L9 | same violation (RG-ST23-3) |
| 6 | Imported, never called | only `use std::process::exit;` | none |
| 7 | Macro | `dbg!(x)` L4; `std::dbg!(x)` | violation each; `dbg!` bare resolves to `std::dbg` |
| 8 | Call in macro argument | `println!("{}", std::process::exit(1))` | violation at the path start |
| 9 | Other function / outside `from` | `std::process::abort()`; call in module outside `from` | none |
| 10 | Entry covers a module | `never_calls=[rust:std::process]`, `std::process::exit(1)` | violation |
| 11 | Method call | `x.exit()` | none (limit, documented) |
| 12 | Glob | `use std::process::*; exit(1)` | none (limit, A-5) |
| 13 | Local function of the same name | `fn exit(){}` and `exit()` with no `use` | none |
| 14 | Field typed f64 | `struct I { amount: f64 }` L2, rule amount/f64 | violation `…:2:21`, found `amount is rust:f64` |
| 15 | Word split | `total_amount: f64`, `Amount: f64` | violation; `amounts: f64`, `TotalAmount: f64` none |
| 16 | Nested type | `amount: Option<f64>`, `Vec<f64>`, `&f64` | violation at the `f64` leaf |
| 17 | Money / integer | `amount: Money`, `amount: u64` | none |
| 18 | Parameter, return, let, const | `fn pay(amount: f64)`, `fn amount() -> f64`, `let amount: f64 = 1.0;`, `const AMOUNT: f64` | four violations, each at its `f64` |
| 19 | No written type | `let amount = 1.5;` | none (AMB-14, documented) |
| 20 | Two leaves | `amount: HashMap<f64, f64>` | two violations at distinct columns |
| 21 | Bad file: two rules | `never_imports` and `never_calls` | refused, both keys named, position of the table |
| 22 | Bad file: half pair, empty list, `rust:unwrap`, word `total_amount`, wrong language | one each | refused with the UX texts, line:column |
| 23 | Old file | ST-22 invariants + code | same violations, plus `rule: never_imports`, `found` = `imports` |
| 24 | Suspect | `from = rust:nothing` with `never_calls` | suspect entry, verdict unchanged |
| 25 | Unparsable file in scope | broken syntax under `from`, rule `never_calls` | `unreadable` entry, fail; with `[[bypass]]` accepted and listed |
| 26 | Permutation | any of the above, file order shuffled | identical report |
| 27 | Dogfood | OpenArbitre with the new rule | exit 0, `counts.invariants: 3` |
| 28 | Bare call in a macro argument, with `use` | `use std::process::exit;` `println!("{}", exit(1))` | violation at `exit` |
| 29 | Same, no `use` | `println!("{}", exit(1))`, local `fn exit` | none |
| 30 | Turbofish | `std::mem::take::<u8>(&mut x)` with `never_calls=[rust:std::mem::take]` | violation at `std` |
| 31 | Trait signature | `trait T { fn amount(&self) -> f64; }` | violation at `f64` |
| 32 | Two `use … as e` in one module | different targets | first by byte offset wins, no refusal |
| 33 | Two entries cover one call | `[rust:std::process, rust:std::process::exit]` | one violation |

## Decisions within the specs' latitude
- D-1: at least two segments for `never_calls`, so a method name (`unwrap`) cannot become a rule that never fires.
- D-2: negative form only (`never_typed_as`); the positive "must be Money" is a follow-up (A-4).
- D-3: path calls, macros and token runs only; methods, globs, shadowing are limits (A-5).
- D-4: the fixed prelude-macro list; extending it is one line.
- D-5: words by `_` split and case-insensitive; no stemming (`amounts` is not `amount`).
- D-6: new facts are additive fields of `Extraction`: `calls: Vec<Reference>` (same type as ST-22 references) and `typed: Vec<Typed>` (A-2).

## Open questions
`arbitrations.md`: A-1 to A-6, all defaulted.
