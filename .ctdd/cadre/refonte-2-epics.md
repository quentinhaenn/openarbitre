# Refonte chantier 2: codegraph and diff hardening

Source: `.ctdd/cadre/audit-2026-12-09.md` chapter 2 (findings 2.1 to 2.3 only exist; the audit has no 2.4 to 2.6), Design B, Chantier 2. Rules: `docs/decisions/engine-first-refonte.md` (everything revocable, contract thawed), `docs/decisions/tests-first-coder.md` (owner writes red tests per task, one fresh coder makes the epic green). Story ids ST-110 to ST-118 (ST-119 free). Planning only.

## Verdicts

| Finding | Verdict | Story |
|---|---|---|
| 2.1 extract/coverage/verdict not wired in `diff.summary`, `decisions` never returned | confirmed (`lib.rs:127-179`, `wiring/diff.rs:237,263`, `Prs.tsx:269-271`); `verdict` also has no action writing a `Review` | ST-118 |
| 2.2.1 index recomputed per diff, dropped | confirmed (`rust/mod.rs:98`) | ST-110, ST-112 |
| 2.2.2 no `code.*` tool | confirmed; names differ from Design B (`outline/callers/callees` vs `map/slice/impact/symbol`), Design B kept | ST-113, ST-114 |
| 2.2.3 `Locator::Symbol` missing | confirmed (`memory/src/key.rs:13`), belongs to chantier 3 | none here |
| 2.3 `Zones::union` lets a PR lower a zone | confirmed (`zones.rs:35-40`, `:82`) | ST-115 |
| `macro_rules!` bodies skipped | confirmed (`rust/parse.rs:231`) | ST-110, ST-116 |
| `#[cfg(test)]` by substring | confirmed (`rust/structure.rs:174`) | ST-110, ST-116 |
| glob is O(P x S) | false: backtracking, exponential worst case (`zones.rs:112-130`) | ST-115 |
| `full-paths` native in diff | confirmed gap (only agents read it) | ST-115 |
| `verify_task_bounds` | absent | ST-117 |
| timing claims (0.3 ms, 80 ms, 900 tokens) | unverified, measured and recorded, not thresholds | ST-112, ST-113 |
| 2.4 to 2.6 | not in the audit file | none |

## Epic E2-A: codegraph (Design B)

Deliverable: `arbitre-codegraph`, Rust and TS index, `blob_sha` cache, `code.map/slice/impact/symbol`.

- ST-110 crate, Rust symbols and edges (full, L). T-1 move + boundary, T-2 symbols, T-3 edges.
- ST-111 TypeScript (light, M). T-1 dependency, T-2 symbols, T-3 edges. Needs ST-110. New dependency `tree-sitter-typescript`.
- ST-112 blob_sha cache (light, M). T-1 store, T-2 index_tree, T-3 rebuild, T-4 measure. Needs ST-110, ST-111. `rusqlite` becomes shared.
- ST-113 graph and queries (light, M). T-1 resolve, T-2 map/symbol, T-3 slice, T-4 impact. Needs ST-110, ST-111.
- ST-114 `code.*` actions (full, M). T-1 module, T-2 map/symbol, T-3 slice/impact. Needs ST-112, ST-113.

Coder brief of E2-A: plans and red tests of ST-110 to ST-114, in that order, plus the moved diff tests as guard; no test touched.

## Epic E2-B: diff hardening

Deliverable: unfalsifiable zones, exact reader, task-bounds guard, Decision-Diff wired.

- ST-115 zones algebra (full, M). T-1 strictest-of-both, T-2 full-paths native, T-3 linear glob. No dependency: can start first.
- ST-116 reader on codegraph (light, S). T-1 exact cfg(test), T-2 macro bodies. Needs ST-110.
- ST-117 `verify_task_bounds` (full, M). T-1 scope, T-2 locked tests, T-3 types. Needs ST-110.
- ST-118 Decision-Diff wired (full, L). T-1 type/body, T-2 compute, T-3 coverage/risk, T-4 impact. Needs ST-113, ST-115, ST-116.

Coder brief of E2-B: plans and red tests of ST-115 to ST-118; no test touched.

## Dependencies on other chantiers

- Chantier 1 (core/sqlite): none; the cache is a separate derived file.
- Chantier 3 (memory): `Locator::Symbol` and `notes`/`rules` in `code.slice` stay empty until it lands; codegraph exposes `symbol_id` and `body_hash` for it.
- Chantier 4 (ctdd, router): wires `verify_task_bounds` in `agents_chantier.rs`, pre-injects `code.slice` in `launcher.rs`, allows `code.*` to sessions, supplies `RG-*` rule ids.
- Chantier 5: `prs.merge` reads the summary's decisions (today it takes `decision_state` as input).
- Chantier 6: `Prs.tsx` drops `NotYet`, shows `impact`.
- Chantier 7: new crate joins the fast CI.
