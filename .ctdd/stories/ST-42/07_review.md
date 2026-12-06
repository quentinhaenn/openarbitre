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
- Ponytail: `promote::sort_of` was a one-line `if` with no caller: deleted (the wiring picks the sort in T-4). `Tbox::at` cloned the versions: `fold` takes an iterator (-3 lines). `fresh::confirmed` hand-rolled sort and dedup: `BTreeSet`. net: one copy of the alert rule removed.

## Open points for PR 2
- `Tbox::apply` does not check that a removed class is still a domain, codomain or disjoint end of another entry (ceiling, left as is; the removed name only becomes refused).
- `ops.rs::summary` still calls the version 1 `vocab::untyped`; T-5 switches it to the current `Tbox`.
- The R-1 probe now concerns the group item `mg-` only (questions are records, A-8).

# Review: ST-42 PR 2 (T-4 to T-6)

Phase 8: the `reviewer` and `ponytail:ponytail-review` skills were invoked on the diff `origin/main..st-42/pr2`. Both returned instructions only; their axes and formats were applied by hand.

## Verdict: APPROVED, with the gaps below named

## Conformity
| Rule | Status | Notes |
|---|---|---|
| RG-ST42-1.2, 1.3, INV-ST42-4, PROP-ST42-1 | covered | rows 1 to 6, 8 to 11, 56, 57; moot authors are the set before the write (found by test) |
| RG-ST42-1.4, INV-ST42-1, 9 | covered | rows 12, 13, 15, 16 (CLI absence, MCP absence, `pilot_only`, in-process as the interface) |
| RG-ST42-2.1 to 2.4, 2.6, PROP-ST42-2 | covered | rows 17 to 19, 21 to 26, 59 to 61; proptest on the explicit motif only |
| RG-ST42-2.2 failure rule | covered | row 58 with `full_after`; crash leaves nothing visible |
| RG-ST42-3.1 to 3.5, INV-ST42-8, 10 | covered | rows 29 to 31, 34, 35, 38, 39, 41, real git, launched sessions |
| RG-ST42-3.2, 3.3 | covered | rows 32, 33, 37, 40, 42 |
| RG-ST42-4.3, INV-ST42-6 | covered | proven token verifies, wrong token refused, unlaunched unverified |

## Gaps (not hidden)
- Row 20 (two real processes) and the 200-question stack row are not tested; the items are only the group item now, so the second is moot. Row 20 stays for PR 3's end-to-end task.
- PROP-ST42-2 covers motif (a) only; motifs (b) and (c) are covered by literal cases.
- Row 36 and the author's own-copy side of row 31 are tested on `freshness()` directly (unit test), not through a launched session: binding to the session copy is T-7.
- `Proven` carries `repo` and `copy` only (`id` equals the caller text, `tool` unused): no dead field.
- Alerts never clear unless the pilot restores or withdraws the knowledge himself; the group count stays above 0 until then. Question for Quentin, in the PR body.

## Findings applied
- Reviewer: `evidence` compared the repository entry to the toplevel as raw text (symlinked temp dirs never matched): now canonical (`same_dir`), shared with freshness.
- Reviewer: setting name `arbitre.memory_n_promo` is invalid for `settings.set` (`is_segment` has no underscore): the setting is `arbitre.memory-n-promo`.
- Reviewer: `version` is a reserved property name: the read input is `at_version`.
- Ponytail: no dead code or single-implementation abstraction found beyond what the contract forces; the thin `read`/`search` wrappers stay (callers: neighbours, ST-41 tests). net: 0 lines possible.

## Wrong cases tried
15, each broken once, the named test fails (see the PR body).

# Review: ST-42 PR 3 (T-7 to T-10)

Phase 8: the `reviewer` and `ponytail:ponytail-review` skills were invoked on the diff `origin/main..st-42/pr3`. Both returned instructions only; their axes and formats were applied by hand.

## Verdict: APPROVED

## Conformity
| Rule | Status | Notes |
|---|---|---|
| RG-ST42-4.1, INV-ST42-7 | covered | rows 44, 45, 49, 53, 54; row 46 (no project); rows 31 (own copy) and 36 through launched sessions |
| RG-ST42-4.2 | covered, one deviation | launch line only with `Capability::Memory` and a prompt (unit + binary); the result does not name the project (A-9) |
| RG-ST42-2.2 concurrency, row 20 | covered | two real processes, 6 rounds, one question per individual after `reconcile` |
| RG-ST42-3.6, INV-ST42-10 (seen) | covered | rows 62 to 65 (rule, store, interface in process, CLI and MCP absence) |
| T-8 flow | covered | promotion, contradiction, freshness and confirm, correct with alert, seen, open questions equal derived contradictions |

## Findings applied
- Reviewer: row 20 found a real defect, two writers creating the same keyed individual: the second was refused `item_invalid`. `classify` and `assert` now replan once.
- Reviewer: PR 2 tests assumed a launched session confirms from the current directory; binding makes it use its own copy. Tests rewritten (sessions merge `main` in their copy), row 40 uses an unlaunched caller.
- Reviewer: the measure found a write at 135 ms (threshold 100 ms): verdict in the decision record, projection not built.
- Ponytail: the alert is computed in one place (`Pile::knowledge_alert`, `edge_alert`), removing the copy in `Snap::alerts` and `summary`. Nothing else to cut. net: one copy of the alert rule removed.

## Gaps (not hidden)
- Row 47 (launcher without capability) is tested on the pure rule and `watched_rules`, not through a launch with `SimLauncher` (the `Agents` launcher is built from the environment).
- `taken_retry` covers `classify` and `assert` only; `correct` creates no individual.
- `lease::timeout_stops_the_whole_group_with_its_grandchild` failed once under load on the shared Mac and passed alone (not touched by this PR).

## Wrong cases tried
Listed in the PR body.
