# Refonte chantier 2: codegraph and diff hardening

Source: `.ctdd/cadre/audit-2026-12-09.md` chapter 2 (findings 2.1 to 2.3 only exist; the audit has no 2.4 to 2.6), Design B, Chantier 2. Rules: `docs/decisions/engine-first-refonte.md` (everything revocable, contract thawed), `docs/decisions/tests-first-coder.md` (owner writes red tests per task, one fresh coder makes the epic green). Story ids ST-110 to ST-118 (ST-119 free). Planning only.

## Verdicts

| Finding | Verdict | Story |
|---|---|---|
| 2.1 extract/coverage/verdict not wired in `diff.summary`, `decisions` never returned | confirmed (`lib.rs:127-179`, `wiring/diff.rs:237,263`, `Prs.tsx:269-271`); `verdict` also has no action writing a `Review` | ST-118 |
| 2.2.1 index recomputed per diff, dropped | confirmed (`rust/mod.rs:98`) | ST-110, ST-112 |
| 2.2.2 no `code.*` tool | confirmed; names differ from Design B (`outline/callers/callees` vs `map/slice/impact/symbol`), Design B kept | ST-113, ST-114 |
| 2.2.3 `Locator::Symbol` missing | confirmed (`memory/src/key.rs:13`), belongs to chantier 3 | none here |
| 2.3 `Zones::union` lets a PR lower a zone | confirmed (`zones.rs:35-40`, `:82`); also for later PRs and via a caller-chosen base (devil's advocate) | ST-115 |
| `macro_rules!` bodies skipped | confirmed (`rust/parse.rs:231`) | ST-110, ST-116 |
| `#[cfg(test)]` by substring | confirmed (`rust/structure.rs:174`) | ST-110, ST-116 |
| glob is O(P x S) | false: backtracking, exponential worst case (`zones.rs:112-130`); fix is a DP over segments, O(\|p\|·\|s\|) | ST-115 |
| `full-paths` native in diff | confirmed gap (only agents read it); the gate files join the list (today `crates/diff/src/rust/**` is Std, "Full by omission" was false) | ST-115 |
| `verify_task_bounds` | absent | ST-117 |
| timing claims (0.3 ms, 80 ms, 900 tokens) | unverified, measured and recorded, not thresholds | ST-112, ST-113 |
| 2.4 to 2.6 | not in the audit file | none |

Devil's advocate findings (2026-12-09, all decided): `05_devil.md` in each story touched (ST-110 to ST-118).

## Epic E2-B: diff hardening (first)

Deliverable: unfalsifiable zones, exact reader, task-bounds guard, Decision-Diff wired. **ST-115 lands FIRST among the chantier 2 PRs**: it makes the gate files Full (`scripts/full-paths.toml`), so every later PR is judged by the hardened gate.

- ST-115 zones algebra (full, M). T-1 strictest of three (base, head, tip of `default_base`) and `zones_lowered`, T-2 full-paths native incl. the gate files, T-3 linear glob. No dependency.
- ST-116 reader on codegraph (light, S). T-1 exact cfg(test), T-2 macro bodies and leading `::` (the one place of the `macro_definition` change). Needs ST-110.
- ST-117 `verify_task_bounds(diff, allowed_files, locked_test_body_hashes)` (full, M; whole-file item locking feeds `locked_test_body_hashes`). T-1 scope, T-2 locked tests (every item, Rust only), T-3 types. Needs ST-110, ST-115.
- ST-118 Decision-Diff wired (full, L). T-1 type/body, T-2 compute, T-3 coverage/risk, T-4 impact, T-5 `prs.merge` wiring (recompute, decisions, impact, rejected fails). Needs ST-113, ST-115, ST-116.

Coders (hard chantier, replaces "one coder per epic"; no test touched; each after the owner's red tests):

| Coder | Model | Scope |
|---|---|---|
| B1 | Sonnet | ST-115 T-1, T-2 |
| B2 | Haiku | ST-115 T-3 (glob) |
| B3 | Haiku | ST-116 |
| B4 | Sonnet | ST-117 |
| B5 | Sonnet | ST-118 T-1/T-2, then T-3/T-4 |

Order: B1, B2 first (ST-115 PR). B3, B4, B5 are listed first in the chantier but each waits for its dependency: B3 and B4 need ST-110 (A1, A2) merged, B5 needs ST-113 (A4) merged. Merge order of the PRs: ST-115, ST-110, then the rest by dependency.

## Epic E2-A: codegraph (Design B)

Deliverable: `arbitre-codegraph` (Rust and TypeScript index), `blob_sha` cache, `code.map/slice/impact/symbol`. The cache (`rusqlite`) sits behind the cargo feature `cache`, off by default, so `arbitre-diff` (the pre-push hook) does not pull it.

- ST-110 crate, Rust symbols and edges (full, L). T-1 move + boundary, T-2 symbols (exact `is_test`, `EXTRACTOR_VERSION` golden), T-3 edges (no macro-body change: ST-116).
- ST-112 content-hash cache (light, M). T-1 store, T-2 index_tree (key = git blob sha `sha1("blob <len>\0" + bytes)` computed in-process from the bytes read once, no git call; `sha1` is a new dependency), T-3 rebuild/corruption/busy, T-4 measure. Needs ST-110. `rusqlite` becomes shared, `sha1` is new.
- ST-113 graph and queries (light, M). T-1 resolve (scope rule: no rustc bis, `resolution: exact|heuristic`), T-2 map/symbol, T-3 slice, T-4 impact. Needs ST-110.
- ST-114 `code.*` actions (full, M). T-1 module, T-2 map/symbol, T-3 slice/impact. Needs ST-112, ST-113.
- ST-111 TypeScript (light, M), LAST. Kept in chantier 2 by the pilot (goal "codegraph Rust + TypeScript"; `tree-sitter-typescript` granted). Nothing depends on it.

Coders: A1 Haiku ST-110 T-1 (pure move); A2 Sonnet ST-110 T-2/T-3; A3 Haiku ST-112; A4 Sonnet ST-113; A5 Haiku ST-114. No test touched; the moved diff tests stay as guard.

## Dependencies on other chantiers

- Chantier 1 (core/sqlite): none; the cache is a separate derived file.
- Chantier 3 (memory): `Locator::Symbol` and `notes`/`rules` in `code.slice` stay empty until it lands; codegraph exposes `symbol_id` and `body_hash` for it.
- Chantier 4 (ctdd, router): wires `verify_task_bounds` in `agents_chantier.rs`, pre-injects `code.slice` in `launcher.rs`, allows `code.*` to sessions, supplies `RG-*` rule ids.
- Chantier 5: none for `prs.merge`: ST-118 T-5 owns it (recompute the summary, never trust the stored one; read decisions and impact; rejected fails). ST-149 keeps the recording of reviews.
- Chantier 6: `Prs.tsx` drops `NotYet`, shows `impact`.
- Chantier 7: new crate joins the fast CI.

## Pilot warnings

- No rustc bis: 90% structural precision, method calls by heuristic (`resolution: "heuristic"`), no type, trait or generics resolution (ST-113).
- Chantier 4: a light C-TDD grammar with a short profile, one `spec.md` (3 RG, `files_allowed`, `skeleton_lock`).
- Bootstrapping trap: do not turn the full orchestration back on before chantiers 1 to 4 run clean.
