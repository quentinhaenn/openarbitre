# ST-113: project graph and the four queries

Light cycle, zone Std, epic E2-A, size M. Depends on ST-110 (and ST-112 for speed, not for correctness). Not on ST-111 (TypeScript, pending pilot decision, ordered last). Coder A4 (Sonnet), `05_devil.md`.

## Need

Design B bricks 2 and 3: turn per-file indexes into one resolved graph (`symbol_id` like `rust:arbitre_diff::zones::Zones::union`) and answer `map`, `slice`, `impact`, `symbol` without reading whole files.

## Verdict table

| Finding | Verdict | Evidence |
|---|---|---|
| "tout `crates/core` tient en ~900 tokens" | unverified | `crates/core` is large; measured in T-2 on this repo, recorded, not asserted |
| `code.slice` returns notes and `RG-*` rules | out of scope here | `Locator` has no symbol variant (`crates/memory/src/key.rs:13`: File, Session, Gesture); slice returns `notes: []`, `rules: []` until chantier 3 (`Locator::Symbol`) and 4 (ctdd rule ids). Only the `TestedBy` tags `RG-n` found in code are returned |
| callers / impact on `Calls` + `UsesType` | by design | reverse closure, cycle-safe |
| resolution of calls across crates | known ceiling | name-based resolution through `use` paths; method calls resolved by name when unambiguous, else listed as `ambiguous`. No type inference (`ponytail:` comment). |

## Acceptance criteria

- AC-1: `Project::build(files: Vec<(String, FileIndex)>)` gives stable ids; Rust ids start with the crate name from `Cargo.toml` (moved `cargo.rs`), TS ids `ts:<path>::<name>` (only if ST-111 is kept).
- AC-2: `map(prefix)` lists files and their `pub` skeletons only, sorted by path; `symbol(query)` ranks exact, prefix, substring (case-insensitive), at most 20.
- AC-3: `slice(targets, depth, read)` returns, in one struct: bodies of the targets, skeletons of used types and called functions (depth 1), direct callers, covering tests, `notes: []`, `rules: []`; a byte cap with `truncated: true`.
- AC-4: `impact(changed)` returns the reverse closure over Calls, UsesType, Implements: symbols, files, tests; sorted, deterministic, cycles terminate.

## Tasks
T-1 resolve; T-2 map and symbol; T-3 slice; T-4 impact.
