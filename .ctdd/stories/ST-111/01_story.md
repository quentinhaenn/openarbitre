# ST-111: TypeScript extractor

**PENDING PILOT DECISION: defer to chantier 6 (YAGNI, drops the `tree-sitter-typescript` dependency) or keep.** Ordered LAST in E2-A: nothing depends on it (ST-112 and ST-113 work on Rust alone, `lang` is a key, not a dependency). If kept, coder A-TS is Sonnet after ST-114; if deferred, this directory moves to chantier 6 unchanged. `05_devil.md`.

Light cycle, zone Std, epic E2-A, size M. Depends on ST-110 (model). Adds a dependency: `tree-sitter-typescript` (foundation amendment, `CONTRIBUTING.md` "Dependencies": the pilot grants it; revocable per the thawed contract).

## Need

Design B asks for Rust and TypeScript (`crates/web/ui`). Nothing parses TS in the repo (`grep tree-sitter-typescript` finds only the audit).

## Verdict table

| Finding | Verdict | Evidence |
|---|---|---|
| Design B: TS supported by the same parser family | confirmed feasible | `tree-sitter 0.27` already in the workspace; the grammar crate is the only addition |
| TS nodes `interface/type/function/component/const` | missing | no TS reader at all |

## Acceptance criteria

- AC-1: `.ts`, `.tsx`, `.mts` handled; `.d.ts` and `node_modules` ignored; the TSX grammar for `.tsx`.
- AC-2: symbols `interface`, `type`, `function`, `component` (an exported or top-level `const` whose arrow body returns JSX, in a `.tsx`), `const`; `vis` `pub` = `export`, else `priv`; `skeleton` without body; `body_hash` as in ST-110.
- AC-3: edges `Imports` (named and `as` alias, default, namespace), `Calls`, `UsesType` (type annotations), `TestedBy` (call inside `test(...)`/`it(...)` of a `*.test.ts(x)` file, tag `// CTDD: RG-n` read as in Rust).
- AC-4: a file with a syntax error still yields what parsed.

## Tasks

T-1 dependency and dispatch by extension; T-2 symbols; T-3 edges.
