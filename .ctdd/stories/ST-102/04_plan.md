# ST-102: plan

One PR, tasks T-1 to T-4, one fresh Sonnet agent per task. Checks per AGENTS.md (`cargo fmt --check`, clippy and test of `arbitre-cli`, `npm test`), `arbitre diff summarize` before push, CI green gates the merge, wrong cases listed in the PR. Size S, about 1.5 h.

### T-1 Epic pair in `dates.set`, repository pair removed (Std)
- Rules: RG-102-1, RG-102-4, D-1 to D-4.
- Files: `crates/cli/src/wiring/agents_dates.rs`, `agents_dates_tests.rs`.
- Reuse: the existing `dates_set` body (pair match, `parse_date`, lock, idempotent write, `Change::Delete` on clear); `epic_unknown` refusal text from `agents_epic.rs`; the `record` and `map_store` helpers.
- Do (amended, `05_devil.md`): remove `repo`; add input `epic` to the descriptor; extend the pair match; the `end` field of the epic record (`Epic.end`, empty at creation); existence by `state(EPIC, name)` on Present; `kind: epic`; drop `ends` from `Dates`/`read`; replace the `ponytail:` line.
- Tests: the RG-102-1 list, mismatched pairs, dropped epic gives `epic_unknown`, re-open keeps the end.

### T-2 The read: epic flags, repo end retired (Std)
- Rules: RG-102-2, RG-102-4, D-5 to D-7.
- Files: `crates/cli/src/wiring/agents_roadmap.rs`, `agents_roadmap_tests.rs`, `agents.rs` (pass today into the action body if needed).
- Reuse: the epic row builder (`("name", ..)` fields), the digest assembly, the `Dates` reader; `arbitre_plan::today(ctx.clock)`.
- Do: add `end`, `after_target`, `overdue` to the epic object and descriptor; remove block `end` and milestone `after_end` and their descriptor entries; remove their digest lines; output byte-identical to today with no date.
- Tests: strict `>` and `<` boundaries, no flag without an end, key absent without target, Paris-time overdue, legacy record ignored.

### T-3 Interface (Gen)
- Rules: RG-102-3.
- Files: `crates/web/ui/src/left.ts`, `screens/Progress.tsx`, their tests next to ST-86's.
- Reuse: `DateInput`, `dayWords`, `postable`, `useStore().can`.
- Do: epic row date line and input (`End of <title>`), words `after the milestone target` / `overdue`; remove the repository End row, `afterEnd`, `LeftBlock.end`; `DateInput` picks the field name from the input key.
- Tests: the RG-102-3 list.

### T-4 Docs and local checks (Gen)
- Files: new `docs/contract/ST-102.md` (amendment, removed list, additions), `docs/glossary.md`; one-line pointer to ST-102 in ST-86 `02_specs.md` D-2 (its text stays as history).
- State: `state.json` tasks `done` as each ends; phases closed in the merge PR.
