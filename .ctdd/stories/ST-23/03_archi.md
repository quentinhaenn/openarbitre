# Architecture: ST-23, domain-type and forbidden-call rules

## Traceability
- `01_story.md`, `01b_ux.md`, `02_specs.md` (RG-ST23-1 to 6, D-1 to D-6); code read as listed in the specs. No foundation amendment: `arbitre-core` is not touched, no new dependency, no new crate, no frozen type changes (`CONTRIBUTING.md`, "Frozen contract").

## Summary
Same pipeline as ST-22: readers produce facts, `check::run` matches facts against invariants, `report` renders. The extension is three small additions, one per layer, all inside `crates/diff/src`:
1. **Facts** (`facts.rs`): `Extraction` gains `calls: Vec<Reference>` and `typed: Vec<Typed>`; one new struct `Typed { at: Location, from: QName, name: String, ty: QName }`. `Reference`, `QName`, `Location`, `Scope`, `Snapshot`, `Reader` untouched; `Extraction` already derives `Default`.
2. **Rule** (`invariants.rs`): `Invariant.never_imports: Vec<QName>` becomes `Invariant.rule: Rule` with `enum Rule { Imports(Vec<QName>), Calls(Vec<QName>), Typed { words: Vec<String>, types: Vec<QName> } }`. The parser keeps its shape (`string_field`, `module_name`, `entry_ok`); `never_imports` generalised to a list-of-modules helper used by two keys.
3. **Match and report** (`check.rs`, `report.rs`): `violations` loops over the three fact streams with one match arm per `Rule`; `Violation` gains `rule`, `found`, `imports` becomes `Option<String>`; schema updated add-only.

## Existing patterns reused
- Functional core / imperative shell: `check::run` stays pure; nothing in `repo.rs` or the wiring changes.
- Dedup and ordering through a `BTreeSet` keyed on the tuple (add `rule`, `found`): determinism for free (INV-ST22-17).
- `in_scope`, `suspect`, `unreadable_and_bypassed` read `inv.from` only: they work for every rule untouched (RG-ST23-6).
- Rust reader: tree-sitter walk in `rust/parse.rs` (`Walker::visit`, `segments`, `scan_tokens`), resolution in `rust/mod.rs::resolve`. Calls reuse `RawRef` and `resolve`; typed leaves reuse `segments`.

## Target changes

| File | Change | Zone |
|---|---|---|
| `crates/diff/src/facts.rs` | `Typed`, two `Extraction` fields | Full |
| `crates/diff/src/invariants.rs` | `Rule`, keys `never_calls` / `never_typed_as` / `values_named`, exclusivity, messages | Full |
| `crates/diff/src/check.rs` | merge new streams in `run`; `violations` per rule | Full |
| `crates/diff/src/report.rs` | `rule`, `found`, optional `imports`; schema | Full |
| `crates/diff/src/rust/parse.rs` | raw calls (3 forms), per-module `use` names with aliases, raw typed leaves | Std |
| `crates/diff/src/rust/mod.rs` | resolve calls with the alias table and prelude macros; build `Typed` | Std |
| `.arbitre/invariants.toml`, `docs/diff-check.md` | dogfood rule, new keys, limits | doc / config |
| tests | `crates/diff/tests/{rust_reader,rules}.rs`, `crates/cli/tests/diff.rs` | tests |

### Reader design
- `parse.rs` collects, per file: `refs` (as now), `calls: Vec<RawRef>` (same struct, `code: true`), `uses: Vec<(module: Vec<String>, name: String, segs: Vec<String>)>` (leaf name = `as` alias or last segment; `self` leaf = the module's name; globs skipped), `typed: Vec<RawTyped { at, module, name, segs }>`.
- `mod.rs::read_crate`: after `parse_file`, for each raw call: if `segs[0]` matches a `uses` entry of the same `module` then splice the entry's `segs` in front of the rest, resolve with `code = false`; else `resolve(…, code = true)`. Bare prelude macro: `segs = ["std", name]` when `name` is in the fixed list and no `use` shadows it. Unresolved → dropped. Typed leaves: `from` = `full(module)`; `ty` kept as written (no resolution).
- Token runs followed by `(` in `scan_tokens` add a `calls` entry besides the existing `refs` entry.

### Ceilings (all documented in `docs/diff-check.md`, a `ponytail:` comment where the code stops)
Use names are per module, not per block (a function-local `use` counts for the whole module); no glob, no method, no shadow resolution; types matched as written.

## Interfaces
Public API of `arbitre-diff` unchanged (`check`, `readers`, `facts::*`). New public items: `facts::Typed`, `invariants::Rule`. `wiring/diff.rs`: untouched. Output schema: add-only (`rule`, `found` required; `imports` becomes optional). The core's `conforms` accepts it (add-only, covered by the existing conformance run).

## Alternatives rejected
- Encode calls as `Reference`s of a new kind (adds a field to a ST-22 type; rule matching would need a kind filter everywhere).
- A `Rule` trait with one implementation per family: three closed families, an enum and one `match` is shorter and exhaustive (the compiler forces the next family to be handled).
- Resolve `use` names in `check.rs`: the check must stay language-agnostic.

## DDD zones
`facts.rs`, `invariants.rs`, `check.rs`, `report.rs`: Core / Full (verdict, as ST-22). `rust/**`: Supporting / Std (extractor, as ST-22). `zones.toml` of this story lists only the Std glob.

## Risks
- `parse.rs` is the densest file (≈ 380 lines): add by new methods, not by threading flags through `visit`.
- The ST-22 tests that assert the old message list or read `.never_imports` change (three places, listed in the plan).

## Mutation (suspended, sprint v4.1)
Catch-up file list: `crates/diff/src/{facts,invariants,check,report}.rs` (Full), `crates/diff/src/rust/{parse,mod}.rs` (Std).
