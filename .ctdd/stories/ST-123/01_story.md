# ST-123: notes anchored to a symbol, fresh by its body hash (chantier 3, epic 3B)

Audit 2026-12-09 ch.2.2 point 3, Design A point 2, Part III chantier 3 point 1. Depends on chantier 2: `symbol_id` and `body_hash` from `crates/codegraph` (until it merges, the red tests use a fake `SymbolPrints` reader at the wiring seam).

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| 2.2.3 a note can only target a file | confirmed | `memory/src/key.rs:13-17` `Locator::{File, Session, Gesture}`; `evidence()` fingerprints whole files (`arbitre_memory.rs:509-513`, the `ponytail:` there names "range, symbol" as BL-5) |
| Edit at the bottom of a file stales a note on the top | confirmed | `fresh::to_recheck` compares one print per path (`fresh.rs:67-93`); the print is the git blob id of the file (`Git.fingerprints`) |
| `Locator::Spec { project, story, rule_id }` | by design later | the compiler that knows rules is chantier 4 (`crates/ctdd`); here the anchor exists and parses, its freshness is `NoPath` until then |

## Acceptance criteria
- AC-1 `Locator::Symbol { repo, symbol_id }`, text `symbol:<repo>:<symbol_id>`, class `symbol`; `symbol_id` is the codegraph form (`rust:arbitre_diff::zones::Zones::union`, `ts:...`), non-empty, no control character, no leading `-`; `repo` must belong to the project (`memory_repo_outside_project`).
- AC-2 `Locator::Spec { project, story, rule_id }`, text `spec:<project>:<story>:<rule_id>`; `project` must equal the writing project; class `spec`. Freshness `no_path`.
- AC-3 Freshness of a symbol is the codegraph `body_hash` of the symbol: attested at confirm, read at the reader's place at search and read. A moved or reformatted symbol with the same body hash stays `up_to_date`; a changed body is `to_recheck (different)`; a vanished symbol is `to_recheck (gone)`; a language or repository codegraph cannot read is `repo_unreadable`.
- AC-4 Same file, two anchors: a note on `symbol:r1:rust:c::Bar` stays `up_to_date` when `fn foo` below it changes; a note on `r1:src/lib.rs` goes `to_recheck`.
- AC-5 `has_path`, `split_key`, `neighbour_terms` and `path_matches` treat symbol and spec keys as non-paths for the file-prefix filter; `memory.search concerns: "symbol:r1:rust:c::Bar"` matches exactly that symbol.
