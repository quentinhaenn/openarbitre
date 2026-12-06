# Review: ST-42 PR 1 (T-1 to T-3, pure rules)

Phase 8: the `reviewer` and `ponytail:ponytail-review` skills were invoked on the diff `main..st-42/story` (code part: `crates/memory/src/{tbox,contradict,promote,fresh}.rs`, `vocab.rs`). Both returned instructions only; their axes and formats were applied by hand. Scope: PR 1 only; T-4 to T-9 are not implemented, so this review does not cover them.

## Verdict: APPROVED for PR 1 after the fixes below

## Conformity
| Rule | Status | Notes |
|---|---|---|
| RG-ST42-1.1, INV-ST42-1 | covered | version 1 = base, versions 2..5 read back, frozen refusals, refused names, `untyped` flips by version (`tbox.rs` tests) |
| RG-ST42-1.5 | covered | normal form, 64 characters boundary, control character, `Debt`/`debt ` one name |
| RG-ST42-1.2 (pure part), PROP-ST42-1 | covered | N boundary, same author twice, scopes not added, unverified, refused, malformed, moot then new author |
| RG-ST42-2.1, INV-ST42-3, PROP-ST42-5 | covered | three motifs, equal values agree, compatible per motif, permutation proptest, row 14 |
| RG-ST42-3.1, 3.2 (`confirmed`), 3.4, 3.5 (`State`), INV-ST42-8, 10 | covered | missing, absent, different, gone, no path, unreadable never up to date, alerts |
| Rows 14, 15, 17 to 19, 21, 22, 56, 57 | rule level | CLI level belongs to PR 2 |

## Findings applied
- Reviewer: row 14 (starting vocabulary has no exclusive pair) had no test: added. `Tbox::fold` skipping a version that no longer applies was untested: added.
- Ponytail: `promote::sort_of` was a one-line `if` with no caller: deleted (the wiring picks the sort in T-4). `Tbox::at` cloned the versions: `fold` takes an iterator (-3 lines). `fresh::confirmed` hand-rolled sort and dedup: `BTreeSet`. net: -12 lines.

## Open points for PR 2
- `Tbox::apply` does not check that a removed class is still a domain, codomain or disjoint end of another entry (ceiling, left as is; the removed name only becomes refused).
- `ops.rs::summary` still calls the version 1 `vocab::untyped`; T-5 switches it to the current `Tbox`.
- The R-1 probe now concerns the group item `mg-` only (questions are records, A-8).
