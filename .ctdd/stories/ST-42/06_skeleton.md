# Skeleton: ST-42, Shared memory (vocabulary, contradictions, freshness)

Phase 6 applied by hand (the `skeleton` skill returns instructions only). Quentin's answers of 2026-12-06 are carried into specs, archi and plan (commits "carry the amended A-5 and A-8" and "questions are records only"). The plan (`04_plan.md` v2) is followed, PR 1 first.

## PR 1 files (T-1 to T-3, pure, `no_std` + alloc, Core / Full)

| File | Surface |
|---|---|
| `crates/memory/src/tbox.rs` | `normal_form`, `well_formed`, `Entry`, `Change`, `Version`, `Refusal` (ids `memory_entry_frozen`, `memory_entry_exists`, `memory_entry_unknown`, `memory_vocab_unknown_end`, `memory_invalid`), `Tbox::{base, fold, at, apply, entry, untyped}` |
| `crates/memory/src/vocab.rs` | `untyped` now delegates to `Tbox::base()` (version 1 consts stay the base) |
| `crates/memory/src/contradict.rs` | `Node`, `Edge`, `Motif`, `Pair`, `contradictions(nodes, edges, tbox, compatible)` |
| `crates/memory/src/promote.rs` | `n_promo`, `Usage`, `counting_authors`, `candidate`, `sort_of`, `most_frequent`, `single_valued`, `proposal` |
| `crates/memory/src/fresh.rs` | `Seen`, `Reason`, `Freshness`, `split_key`, `to_recheck`, `confirmed`, `Alert`, `alert`, `alert_edge`, `State` |

## Decisions while fixing the signatures

1. **Questions are records only** (A-8 amended: no stack slot of their own): no item per question, the question id is the record id `mq-<H>`; only the group item `mg-<generation>` exists on the core side. Supersedes archi decisions 2 and 7 for the item part (archi decision 12). R-1 probe now concerns the group item.
2. **Edge ids in `Pair`**: motif (a) pairs knowledge ids, motifs (b) and (c) pair edge ids; `kind_of` targets are class names, compared in normal form.
3. **`Tbox::fold` skips a stored version that no longer applies** (validated at write time) and keeps its number.
4. **`candidate` takes usages per scope**, already filtered to active attestations of active knowledge or edges by the caller; `trusted` is decided by the wiring (T-5).
5. **`to_recheck` is a function of given fingerprints**: a path missing from the reader map is `repo_unreadable`, so a result is never `up_to_date` unless every path was compared.

Next: PR 2 (T-4 to T-6) and PR 3 (T-7 to T-9), not started in this session.
