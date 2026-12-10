# Spike: the phase cycle in `.law` v0 (2026-12-10)

Domain: `crates/agents/src/chantier.rs` (phases, pilot decisions, refusals), with its existing tests (`crates/agents/tests/chantier.rs`, including the proptest of RG-ST39-1.3). Files: `chantier.law` (the law, gaps marked `GAP`), `chantier.spec` (what `compile` would print for three rules), `checks.rs.txt` (one tagged check). Written by hand, nothing compiled.

## What held

- `\refusal` fits the code one to one: five refusals, each with its refusal code, resolved by case conversion (`chantier_ended` to `CHANTIER_ENDED`).
- `\policy` with a `\when` carries data-driven rights (`\only Agent \may submit(phase) \when allowed(role, phase)`): no new construct.
- Boundary `\example`s fall out of `REF-04` (500 accepted, 501 refused) and catch a check written against 499 or 501.
- Tagging the existing tests is cheap; the proptest already gives more than 10 activations.

## Findings

| # | Finding | Weight | Proposal |
|---|---|---|---|
| F-1 | **Ordered collections are missing.** The domain's core invariant (a validated prefix, at most one open phase, the rest closed) is about the list of phases. v0 only writes it as an opaque call `cycle_shape(work_item)`. `TR-01` per phase is therefore too permissive (any phase may go from `Closed` to `InProgress`), and model checking of one 4-state variable finds nothing. | blocking | Add `\forall x \in path` and `\exists x \in path`, position (`\precedes`), and built-ins `count`, `first`. Model checking over collections bounded at 4 elements (here 4^4 = 256 states) then finds the shape on its own. |
| F-2 | **Name resolution by case only fails on real names.** `work_item` does not find `Chantier`. Business words and code words differ. | blocking | Bind in code (L-3): a comment `// LAW: work_item` on the Rust type, read by codegraph like `// CTDD:`. Case conversion stays the default. |
| F-3 | **A bool term cannot be a condition.** `phase.pilot` must be written `phase.pilot = Yes`, which turns a bool into a fake enum (and then fails to resolve: `sort_mismatch`). | small | A bare path of sort `bool` is a condition. |
| F-4 | **No text sort.** "A note goes with validate only if empty" and "at most 500 characters" need `empty(note)` and `length(note)`, which resolve to nothing in the code. | small | Built-ins `length`, `empty`, `count`, known to the compiler, never resolved. |
| F-5 | **Stringly code cannot resolve values.** `Validate` and `Pilot` are strings in the code (`"validate"`, `by == "pilot"`), not enum variants. | small, on the code | The law shows the debt: those become enums in the code (boy-scout, in the domain's story). No string-to-value resolution in the compiler. |
| F-6 | **`\temporal` and `\degraded` are not exercised**: the domain has no deadline and no failing port. | note | Second spike only if wanted; candidate: the authorization of a gesture (ST-44) and the store full case. |
| F-7 | The guard in `law::when` restates the code's condition (`count > 500`). A test copied from the code would agree with a wrong threshold. | covered | The `\example`s at the boundaries catch it (8). No change. |

## Cost seen

Law for one real domain: 50 lines, about 30 minutes, most of it on F-1. Binding: two of nine names need F-2, one needs F-3, two need F-4. Checks: existing tests, tagged, plus a loop for 10 activations where a test had one case.

## Verdict

The grammar holds for refusals, policies and boundaries. It does not hold for the domains that matter most for model checking (lists of states) until F-1 lands, and it does not bind real code until F-2 lands. F-1 to F-4 are amendments to `lang.md` before the stories; F-5 is code debt.
