# ST-118: Decision-Diff wired

Full cycle (stored record format, crosses diff and cli), epic E2-B, size L. Specs in `02_specs.md`. Depends on ST-113 (impact), ST-115 (zones for risk, lands first; `lib.rs` and `summary.rs` are Full through `scripts/full-paths.toml`, not by omission), ST-116 (reader correctness). The summary also carries ST-115's `zones_lowered`; `decisions` risk reads the three-sided zones. Coder B5 (Sonnet). `05_devil.md`.

## Need

Audit 2.1: `extract -> coverage -> verdict` is built and tested but nothing calls it.

## Verdict table

| Finding | Verdict | Evidence |
|---|---|---|
| `wiring/diff.rs` never calls extract/coverage and never returns `decisions` | confirmed | `crates/cli/src/wiring/diff.rs:237,263` only call `arbitre_diff::summarize`; `summarize` (`crates/diff/src/lib.rs:127-179`) builds rules and zones only; `git grep "extract::extract"` hits tests only (`crates/diff/tests/extract_run.rs:50`, eval bin) |
| `Prs.tsx` shows `NotYet` and `DecisionList` together | confirmed | `crates/web/ui/src/screens/Prs.tsx:269` and `:271`; `toDecisions` reads `decisions` / `decisions_error` already (`prs.ts:197`, `prs.test.ts:133-146`) |
| "verdict" is dead too | partly: library only | `verdict::resolve` has no caller outside tests and no action writes a `Review`; recording the pilot's accept/reject is an interface and chantier 5/6 question, not part of the summary |
| wiring into `prs.merge` | IN scope (pilot, chantier 2 goal: impact and decisions in `diff.summary` AND `prs.merge`) | the merge gate takes `decision_state` as input (`crates/cli/src/wiring/prs.rs:415-420`, `verdict_of` at `:514`). `prs.merge` recomputes the summary (never trusts a stored one: devil's advocate, the base of a stored summary is caller-chosen), reads `decisions` and the `impact` radius, and a decision marked rejected fails the merge. Owns what ST-149 (chantier 5) lists for the gate |
| `code.impact` radius in `diff.summary` | missing | no `impact` key; added here |

## Acceptance criteria
AC-1 to AC-3: the keys of `02_specs.md`; AC-4: a repository where extraction fails still returns the rules summary plus `decisions_error: "decisions_unreadable"` (never fails the whole summary); AC-6: `prs.merge` recomputes the summary (zones of three sides, `zones_lowered`, decisions, impact), reads `decisions` and `impact`, and a decision with `review: rejected` fails the merge; a client-sent `decision_state` or stored summary is ignored; AC-5: `docs/contract` note listing the add-only keys and the migration (none: old records decode).

## Tasks
T-1 type and body; T-2 compute; T-3 coverage and risk; T-4 impact; T-5 `prs.merge` wiring.
