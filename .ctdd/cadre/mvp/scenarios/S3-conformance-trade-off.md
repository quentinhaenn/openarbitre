# S3 — Conformance trade-off

[Scenarios](README.md) · Development and rehearsal only, never scored. Real data, replayed in a scratch clone.

## Objective and question

Replay a real decision the pilot made: PR #476 "Faster test runs: check 5 per module, cargo nextest". *"Was this speed-up worth losing a check the spec still requires, and can I see that from the review alone?"* There is no expected verdict: the scenario checks that every fact the arbitration needs is visible, and that what is unknown reads as unknown.

## Initial data and provenance

Real, fixture `F-476` (scratch clone; never the live `main`). #476 is merged upstream; in the fixture it is replayed as an **open synthetic PR** from `87f4fefe` to `2ee6b939` on a local forge snapshot, so `review_summary` (open PRs only, RB-L9) and the gate apply as in production. No historical consultation mode is needed in the MVP.

| Item | Value | Checked |
|---|---|---|
| Base, head | `87f4fefe` → `2ee6b939` (2026-12-13) | `git show 2ee6b939` |
| Size | 5 files, 39 changed lines (17 added, 22 removed); 8 blocks under B's pinned segmentation | B 01 audit |
| Change 1 | `crates/cli/tests/support/conformance.rs` `subsets(n)`: every non-empty subset up to 6 modules (63 runs for 6), singles and pairs above → each module alone (6 runs) | l.68–79 old, l.68–72 new |
| Declared rationale | Comment l.68–69: "each module alone (pilot, 2026-12-13; was every subset, then pairs, over 11 minutes)" | `git show 2ee6b939:…/conformance.rs` |
| Contradiction | `.ctdd/stories/ST-04/02_specs.md` RG-ST04-5.2 (heading l.199), item 5 (l.205) still requires each subset | B 01 audit, B 06 |
| Measure | No run attached: the speed-up is not measured in the PR | — |
| Change 2 | `.config/nextest.toml`, `Makefile`, `AGENTS.md`: cargo nextest, law tests alone, doctests for `anvil-core` only | — |
| History | Merged on GitHub; no Anvil work item | — |

## Actors and permissions

Pilot (reviews, asks, decides; may record an arbitration). No agent session (historical PR). System: B's deterministic and enriched profiles (enriched on an explicit trigger).

## Nominal flow

| # | Actor and action | Engine result | Visible | Revisions |
|---|---|---|---|---|
| 1 | Pilot opens Work, projection Pull requests | #476 listed under "No story holds them" | Work | — |
| 2 | Pilot opens its review, deterministic profile | No decision for `subsets`; observation `o-rule-removed-RG-ST04-5.2` **unaddressed**; `subsets` and its test blocks unexplained; config decision for `nextest.toml` | Review: unaddressed observation first, residual lines listed | `K476`, context revision `C1` |
| 3 | Pilot triggers the enriched profile | Report on the **same comparison**: `d-subsets` (test, high) and `d-nextest` (operational, normal) | Two reports on one comparison, each with its own attributions | same `K476`, new report |
| 4 | Pilot reads `d-subsets` gist | before/after observed; rationale *declared* (pilot, 2026-12-13, source `git_blob` comment l.68–69); risk *inferred* "interactions between two modules no longer checked"; questions: amend RG-ST04-5.2? measured speed-up? | Registers: fact, intent, reading, unknown, each as glyph and word | `R476` |
| 5 | Pilot opens grounds | Evidence `contradicts` first: ST-04 specs l.199–205; then the two excerpts; context: only caller `crates/cli/tests/conformance.rs` l.192 | Excerpts at full width, the spec line opens in the document reader | — |
| 6 | Pilot opens the spec | ST-04 `02_specs.md` at l.199, rule RG-ST04-5.2 | Knowledge or document reader with the table rendered | document revision at `2ee6b939` |
| 7 | Pilot decides | Accept with a reason ("speed over pair coverage; amend RG-ST04-5.2"), reject, or ask | Receipt names the decision and the head; the open question "measured speed-up" stays visible | — |

## Degraded variants and counterexamples

| Id | Variant | Expected |
|---|---|---|
| S3-V1 | Hostile Git configuration in the clone (`diff.interHunkContext=4`, `diff.algorithm=patience`, `diff.renames=false`, `diff.noprefix=true`) | Still 8 blocks and 39 changed lines |
| S3-V2 (B example 5) | A follow-up head turns the body into `(1..n)` after a rejection | `d-subsets` `stale`, rejection outstanding |
| S3-V3 | A further head reverts the whole change | `withdrawn(change_removed)`, `outstanding_rejection` set, the gate waits for a human verdict |
| S3-V4 (C-X09) | Pilot asks a question on `d-subsets` | No work item: the request is in the global `unrouted` list, reachable from Work; nobody is notified as if an agent would answer |
| S3-V5 (AB-14) | In a variant with a work item attached, the PR is merged on the forge | `merged_outside`; `end` gives `outside_cycle` at another patch |
| S3-V6 | The model cites l.204 (item 4) instead of l.205 | Identifier check rejects the citation (RB-E6); the excerpt is not published as supporting evidence |
| S3-V7 | Enriched profile required by the project, adapter offline | `partial`; content of the deterministic report; merge row "Analysis" overridable |

## Revisions and transitions

Report A (deterministic) and report B (enriched) on `K476`; `d-subsets` `to_review` → pilot's verdict; S3-V2/V3 transitions as in B's example 5.

## Responsibilities

| Stream | Delivers |
|---|---|
| B | Replay in both profiles, rule observation with the spec line, bases and support, identifier check, unrouted handling of a request on a PR without work item |
| A | `unrouted` list; `merged_outside` and `outside_cycle` (S3-V5) |
| C | Work projection Pull requests, unaddressed observation first, registers, contradicting evidence first, spec opened at its line, "unknown" for the speed-up |

## Allowed and refused actions

Allowed: trigger interpretation explicitly; accept, reject or ask; open the spec. Refused: interpretation on opening the list (AR-7); a verdict on a stale head.

## Acceptance criteria

1. From the gist alone, the pilot names the contradicted rule and says that the speed-up is not measured.
2. The deterministic report shows the rule removal as unaddressed (test fails if the observation is missing or attributed).
3. Both reports share one comparison byte for byte and keep their own residuals.
4. The citation of l.204 is rejected; l.199–205 is shown.
5. A question on #476 appears in `unrouted`, not in an agent's queue.

## To measure or arbitrate

- The actual speed-up: run check 5 both ways on the fixture machine and attach the times, so the rehearsal can show "measured" next to "declared" (owner: the rehearsal, not B).
- The side finding stays open: amend RG-ST04-5.2 item 5 or restore the check (pilot).

## Fixtures and tests

`F-476` (two real heads, two synthetic follow-ups, hostile config); B examples 1, 2, 5. Tests: B segmentation and fixture comparison; C wording and order tests on examples 1 and 2; A `unrouted` test; S3-V5 with a simulated PR snapshot.
