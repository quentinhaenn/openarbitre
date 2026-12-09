# ST-111: red tests (2026-12-09)

Skeleton and tests written by the owner session; commit "ST-111: skeleton and red tests". All 25 new tests fail on the stubs; the older codegraph tests stay green.

## Skeleton (what exists)

- `Cargo.toml` of codegraph: `tree-sitter-typescript = "0.23.2"` (granted by the pilot).
- `model.rs`: `Kind::Interface`, `Kind::Component` added; a TS `type` alias reuses `Kind::Type`, an arrow `const` is `Kind::Const`. Matches updated: `cache.rs` `KINDS` (11), `crates/cli/src/wiring/code.rs` `kind_name` ("interface", "component").
- `lib.rs`: `lang_of(path) -> Option<&'static str>` and `extract(path, text) -> Option<FileIndex>` (stubs return `None`), `pub use ts::extract_ts`.
- `src/ts/{mod,symbols,edges}.rs`: stubs. `extract_ts(path, text, tsx) -> FileIndex` (`path` only tells `*.test.ts(x)`).

## Decisions pinned by the tests (beyond the plan)

- `lang_of`: `rs` -> `rust`, `ts` and `mts` -> `ts`, `tsx` -> `tsx`; `.d.ts` and any `node_modules` path -> `None`.
- Test file = path contains `.test.`. There, `test(...)`/`it(...)` calls (also inside `describe`) are `Fn` symbols named by their title, `is_test`, tags from `// CTDD: RG-n` above; `describe` is not a symbol. Edges: `(called, title, TestedBy)` and `(title, called, Calls)`. Outside a test file nothing special.
- Component: top-level `const` whose arrow body is JSX (direct, parenthesized, fragment, or a block returning JSX), `.tsx` only. A JSX-returning `function` stays `Fn`; a non-JSX arrow stays `Const`.
- Skeleton: head up to the body (`export function f(a: B): number`, `export const Card = (p: Props) =>`); interface, type and plain const keep their text without the trailing `;`.
- Only top-level declarations are symbols; classes are out (ponytail).
- Edges: `Imports` `("", "<module>::<name>")`, default `::default`, namespace `::*`; aliases resolve to the original name; `UsesType` skips TS primitives, keeps generic arguments and object-type members; `Calls` resolve through imports (`b()` -> `./m::a`, `N.go()` -> `./n::go`, exact), other method calls are `.name/arity` (heuristic, `this.d()` -> `.d/0`); no type inference.

## Tests (25)

`tests/ts_dispatch.rs` (4), `tests/ts_symbols.rs` (9), `tests/ts_edges.rs` (12), fixtures `tests/fixtures/ts/{reconcile.ts,Card.tsx}`. Each ends with a "Wrong case" comment. Seen failing: all 25 (stub `None` / empty index).

## Not covered (ponytail)

Classes and enums, `export default`, re-exports, `require`, `.d.mts`, cache and `index_tree` for TS (still `.rs` only), `Project` resolution of TS paths.
