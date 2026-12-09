# ST-111: plan

Red tests by the owner session per task, then one fresh coder (the epic's coder, after ST-110 is green).

## T-1 Dependency and dispatch
Brief: AC-1. Files: `crates/codegraph/Cargo.toml`, `src/lib.rs` (`extract(path, text) -> Option<FileIndex>`), `docs/decisions/ST-01-dependencies.md` (one line, amendment). Reuse: ST-110 `FileIndex`.
RED TESTS (`crates/codegraph/tests/dispatch.rs`): `extension_selects_the_language`: `a.rs`→Some lang `rust`, `a.ts`→`ts`, `a.tsx`→`tsx`, `a.d.ts`→None, `a.md`→None. `tsx_jsx_parses_only_with_tsx_grammar`: `const A = () => <div/>;` in `a.tsx` has no error; in `a.ts` has `error: Some`.

## T-2 Symbols
Brief: AC-2. File: `src/ts/symbols.rs`; tests `tests/ts_symbols.rs`.
RED TESTS: `exported_function`: `export function reconcile(a: Block): number { return a.id }` gives Fn `reconcile`, Pub, skeleton `export function reconcile(a: Block): number`. `interface_and_type`: `export interface Block { id: number }
type Id = string` gives `(Interface,"Block",Pub)`, `(TypeAlias,"Id",Priv)`. `component_kind`: in `.tsx`, `export const Card = (p: Props) => <div/>;` kind Component; `export const n = 1` in `.ts` is kind Const. `body_hash_ignores_comments`: `function f(){return 1}` equals `function f() {
// c
return 1 }`, differs from `return 2`.

## T-3 Edges
Brief: AC-3. File: `src/ts/edges.rs`; tests `tests/ts_edges.rs`.
RED TESTS: `named_alias_import`: `import { A as B } from './a';
function f(x: B) {}` has `("", "./a::A", Imports)` and `("f","./a::A",UsesType)`. `default_and_namespace_import`: `import D from './d'; import * as N from './n';` has `("", "./d::default", Imports)` and `("", "./n::*", Imports)`. `call_edge`: `function g(){ foo() }` has `("g","foo",Calls)`. `test_file_tested_by`: in `a.test.ts`, `import { add } from './a';
test('adds', () => { add() })` has `("./a::add","adds",TestedBy)`.
Wrong case: use the TS grammar for `.tsx`; `tsx_jsx_parses_only_with_tsx_grammar` must fail.

The coder receives: this plan, the stubs, the three TS test files, and the rule "no test touched; the dependency amendment is the one line in `ST-01-dependencies.md`".
