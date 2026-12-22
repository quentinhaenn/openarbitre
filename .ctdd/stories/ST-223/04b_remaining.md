# ST-223 T-5 to T-11 and ST-244: closed design (2026-12-23)

One branch, one delivery. Decided by the orchestrator under the pilot's mandate of 2026-12-23, to be confirmed by the pilot. `02_specs.md` binds; this file only says how, and where it differs.

## Differences from the plan

| Id | Plan | Here | Why |
|---|---|---|---|
| V-1 | T-6a: a content hash per block in `Report.withdrawn[]` | The hashes are on the **verdict record** (`contents`), those of the current blocks on the stored report | A decision whose id is kept while a part of it goes away never enters `withdrawn[]`; its refused part would come back unseen |
| V-2 | `diff.actions`, `diff.snapshot`, `diff.version` | Served by `diff.reviews` alone (`actions`, `changed`, `version`) | One read for the one screen that needs them |
| V-3 | The PR body kept in B's store | Its sha256 only, in the snapshot of `prs` and on the stored report | Freshness needs to know that it changed, nothing reads the text yet |
| V-4 | Delivery reads fixtures first | It reads the real records at once | Same branch |

## RG-ST223-26 Refused content (T-6a)

- The *content* of a block is a sha256 of its old and new texts, without path nor place (a block without text: its `content`). `Stored.contents`: occurrence -> content, every block of the comparison; absent in a report stored before.
- A verdict record keeps `contents`: those of the blocks the decision cites. An acknowledgement of a withdrawn decision keeps the contents of its own rejections.
- A content is *refused* when the latest `accepted`, `rejected` or `acknowledged` record that holds it is `rejected`.
- A refused content present in the current report is owed: by nobody more when a live decision citing it already owes; else by each live decision that cites it; else by the decision it was refused on, as withdrawn.
- A decision that owes only that way and whose own state is `accepted` reads `stale`. A live decision listed as withdrawn also allows `acknowledge`.
- Ceiling: the content must come back as the same whole block. Put back with one more line, or half of it, it is a new decision `to_review`.

## Records (module `diff`)

Field `body`, canonical JSON, written once, never updated or deleted. `at` is the clock, raised to one more than the latest `at` of the pull request when needed, so that two records never tie.

| Category | Id | Body |
|---|---|---|
| `review-log` | `<pr>/<decision>/<at>` | `decision, verdict, reason?, head, report, review_revision, snapshot, contents, at` |
| `lineage` | `<pr>/<decision>/<report>` | `decision, reason, successors, review_revision, blocks, at`; one per entry of `withdrawn[]` of each report that becomes current, in the same `apply` |
| `request` | `<pr>/<id>` | `pr, target, question, at`; `target` is `{decision, review_revision}` or `{report, block, fragments}` |
| `answer` | `<pr>/<request>/<event>` | `request, event, responder, text? or answer_head?, applicable, at` |
| `objection-resolution` | `<pr>/<objection>/<at>` | `objection, of, outcome, decision?, reason, at`; `of` is the `at` of the old review |
| `override` | `<pr>/<at>` | `head, report, version, codes, reason, at` |

A record of the PR that does not decode makes the rejections `unknown`, and refuses every write but the reads.

## Merge

`crates/cli/src/wiring/merge_verdict.rs` computes the facts over the store and the pull request as the forge gives it now. It is called for `prs.merge` and `agents.gesture.grant` in `call::execute`, and in `envelope_run` before `agents.take`. `diff.gate` and `diff.override` use the same function on the last snapshot. A refusal is `merge_refused`, its data `{pr, rows}`; `report_not_current` when the report or the version the pilot saw is no longer the one; `diff_module_off`.
