# ST-113: project graph and the four queries

Light cycle, zone Std, epic E2-A, size M. Depends on ST-110 (and ST-112 for speed, not for correctness). Not on ST-111 (TypeScript, ordered last). Coder A4 (Sonnet), `05_devil.md`.

## Need

Design B bricks 2 and 3: turn per-file indexes into one resolved graph (`symbol_id` like `rust:arbitre_diff::zones::Zones::union`) and answer `map`, `slice`, `impact`, `symbol` without reading whole files.

## Verdict table

| Finding | Verdict | Evidence |
|---|---|---|
| "tout `crates/core` tient en ~900 tokens" | unverified | `crates/core` is large; measured in T-2 on this repo, recorded, not asserted |
| `code.slice` returns notes and `RG-*` rules | out of scope here | `Locator` has no symbol variant (`crates/memory/src/key.rs:13`: File, Session, Gesture); slice returns `notes: []`, `rules: []` until chantier 3 (`Locator::Symbol`) and 4 (ctdd rule ids). Only the `TestedBy` tags `RG-n` found in code are returned |
| callers / impact on `Calls` + `UsesType` | by design | reverse closure, cycle-safe |
| resolution of calls across crates | scope rule: no rustc bis (pilot) | see "Scope rule" below; ceiling marked with a `ponytail:` comment |

## Scope rule: no rustc bis

- 100% resolution only for: module structure, `signature_skeleton`, explicit types (`UsesType`), `use`/aliases and qualified calls (`a::reconcile()`, `Type::new()`). Such edges carry `resolution: "exact"`.
- Method calls on receivers (`x.len()`) use an honest heuristic: method name plus arity among the module's imports. Such edges carry `resolution: "heuristic"` (several candidates: `ambiguous`, listing them).
- Out of scope: type inference, trait resolution, generics resolution, deref chasing. Target: about 90% structural precision, not rustc.

## Acceptance criteria

- AC-1: `Project::build(files: Vec<(String, FileIndex)>)` gives stable ids; Rust ids start with the crate name from `Cargo.toml` (moved `cargo.rs`), TS ids `ts:<path>::<name>` (ST-111).
- AC-2: `map(prefix)` lists files and their `pub` skeletons only, sorted by path; `symbol(query)` ranks exact, prefix, substring (case-insensitive), at most 20.
- AC-3: `slice(targets, depth, read)` returns, in one struct: bodies of the targets, skeletons of used types and called functions (depth 1), direct callers, covering tests, `notes: []`, `rules: []`; a byte cap with `truncated: true`.
- AC-3b: every `Calls` edge has `resolution` `"exact"` or `"heuristic"` (Scope rule).
- AC-4: `impact(changed)` returns the reverse closure over Calls, UsesType, Implements: symbols, files, tests; sorted, deterministic, cycles terminate.

## Tasks
T-1 resolve; T-2 map and symbol; T-3 slice; T-4 impact.
