# ST-83: sessions write their findings; contradiction sides

Full cycle in one sheet (phases 1 to 4); the devil's advocate (5) is folded into the Opus review (8). Pilot decision of 2026-12-07.

## Need

1. A launched session is told about the `arbitre memory` tools but not to write to them, so the memory stays empty.
2. `arbitre.memory.question.show` does not say which statement is which side of a contradiction, so the UI can only offer "Both".

## Rules

- RG-1 The launch message (`MEMORY_LINE`, one line) tells the session to record findings, decisions, traps and conventions with `arbitre memory assert`, with the files they concern.
- RG-2 `question.show` gives, per `examples` entry, `first` and `second` (add-only): the statements of the side `keep_first` / `keep_second` keeps.
- RG-3 "First" is `pair.a`, the smaller id of the unordered pair (`a <= b`); "second" is `pair.b`. An edge-based pair (not explicit) stands for the two ends of the edge. Exactly what `answer` reads.
- RG-4 `first` and `second` are subsets by project of what the pair shows, at most three each, of the asked environment only; both empty for a promotion.
- RG-5 No existing field changes (`statements` stays the union).

## Design

- `answer.rs`: private `side_ids` and `by_scope` shared by `examples` (unchanged output) and the new `sides(store, q, env)`.
- `arbitre_memory_vocab.rs`: `question_show` adds `first` / `second` to each example; schema documented.
- `session.rs`: sentence appended to `MEMORY_LINE`.
- `CONTRIBUTING.md` line on memory actions lists the new outputs.
- UI left alone: PR #300 (ST-69 T-4) is not merged. After it: use `first` / `second` for Keep first / Keep second and drop the "Both only" fallback.

## Plan

- T-1 `MEMORY_LINE` + literal assertion in `crates/agents/tests/session.rs`.
- T-2 `sides` + wiring + schema + `CONTRIBUTING.md`.
- T-3 Test `a_contradiction_names_which_statement_keep_first_keeps` (`crates/cli/tests/memory_vocab.rs`); wrong case tried: swapping a and b in `sides` fails it.

## Zones

Nothing lowered: all touched Rust files are Full (`zones.toml`). The judge may ask the `ci-change` label only if a protected path is touched; none is.
