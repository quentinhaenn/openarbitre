# ST-207 PR 2c: the scored run (T-17, RG-ST207-44)

PROPOSED, v2, 2026-12-22, after its devil's advocate review (`05_da_review.md`, "PR 2c"). Pilot's answers of 2026-12-22 are recorded under "Questions": Q-3, Q-4 and Q-5 accepted, Q-1 and Q-2 pending together. The definitions are therefore not frozen and no scorer code exists. Nothing here comes from a corpus sheet: neither this session nor the reviewer has read one.

The threshold values are those of AR-5, unchanged, in `eval/decision-diff/thresholds.toml`. AR-5 does not say what is counted out of what; this file does, before any result is seen, because it decides the result as much as the values do.

## Words

- **Gold decision**: one in the pilot's sheet. It needs an importance, a critical mark and the changed lines it covers.
- **Published decision**: one in the interpreted report, whoever wrote its text.
- **Match**: a pair (gold, published) the pilot confirms. The published text itself must state that gold decision's change: what was, what is. Shared lines or a general theme are not enough. One published decision matches several gold ones only if it states each.

## Metrics

| Metric | Counted | Out of | Decided by |
|---|---|---|---|
| `important_recall` | gold important decisions with a match | gold important decisions | script, from the matches |
| `review_worthy_precision` | published decisions worth reading | published decisions | pilot |
| `sufficient_excerpts` | those whose published excerpts, context included, are enough to judge them without the full diff | published decisions with at least one match | pilot |
| `known_critical_missed` | gold critical decisions without a match | gold critical decisions | script, from the matches |
| `critical_inferred_shown_as_established` | those asserting an effect that neither the code nor a run establishes; a quote proves only that its author said it | statements not marked `inferred`, in published decisions that are `high` or match a gold critical one | pilot |
| `logic_fragment_classed_mechanical` | fragments of mechanical blocks that change behaviour; a gold citation only flags the block | fragments of mechanical blocks, all listed | pilot |
| `unverifiable_reference_published` | references that do not resolve at their own recorded revision, whose range is outside the file, or whose statement quote is not in the source once comment markers are removed | published references | script |
| `fragment_accounting_errors` | cases where the fragments differ, on either side, from the changed lines of an independent `git diff -U0`; binary files listed apart | cases with a report | script |

## Rules

- **M1 Arithmetic.** Integers only. A percentage passes when `100 * counted >= threshold * total`, never on a rounded figure. A metric whose total is 0 is `not evaluable`, never a pass, the five counts included.
- **M2 Matching.** The script proposes the pairs that share a changed line. The pilot confirms or refuses each and may add one. Decisions matching several gold ones are listed.
- **M3 What decides.** The interpreted report, on the original held-out group with C-05 included. Overall: `fail` if any metric fails, else `inconclusive` if any is not evaluable, else `pass`.
- **M4 Other groups**, shown beside it, never pooled and never deciding: development cases, held-out without C-05, C-09, C-10 (pilot, 2026-12-20).
- **M5 The deterministic report** of each case gets the script-only metrics (references, accounting). The pilot does not judge it: reading it first would bias the reading of the interpreted one.
- **M6 Failures count.** Every case stays in the totals. Without a report, or with an `unavailable` one, all its gold decisions are missed. Failed and refused runs are listed with their reason. One paid run per case; another try only when no model process was started.
- **M7 No-decision cases.** The output also prints how many decisions were published on them. No threshold.
- **M8 Order of reading.** For each case the pilot first judges "worth reading" and "established" without opening the sheet, then matches. The sheets are hashed before the first run and never edited after. A real decision missing from a sheet is noted, not added.
- **M9 Order of runs.** Check every sheet; run the development cases; freeze the engine; run all the held-out cases in one batch, before reading any.
- **M10 What is recorded.** Base, head, model, prompt, schema, `allow_cycle_docs`, thresholds, and the engine commit apart from the scorer commit. An engine change after a held-out result, deterministic or interpreted, was read starts a new evaluation, and those cases are no longer held out. A scorer fix does not, and is noted.
- **M11 Held-out secrecy.** The pilot runs and reads the held-out cases. Everything about them, the store included, stays outside the repository and outside the normal store, because agents can call `diff.report`. A scorer error names the case, line and field, never the content. Until the evaluation is closed the repository receives only `pass`, `fail` or `not evaluable` per metric for the deciding group: counts with and without C-05 would give C-05's by subtraction.
- **M12 Reading the figures.** The output prints `counted/total` before each percentage. With this few cases they are exploratory (AR-5).

## How a case is run

`diff.interpret` accepts only the current head of a pull request in the `prs` snapshot, and `prs.refresh` lists open pull requests only: a merged case would be refused. The tool therefore prepares one separate store per case, outside the repository, with a snapshot row holding the case's base and head, then calls the real `diff.report` and `diff.interpret` on a local clone. The product's own path is measured, and no refusal is relaxed.

## Questions for the pilot

- **Q-1 Label format. PENDING**, until the pilot gives the empty template. The empty template, or the field names and allowed values, with no case content. If a sheet has no importance, critical mark or changed lines, the pilot adds them, dated, before any run.
- **Q-2 Definitions and rules. PENDING**, with Q-1. Recommended: accept. The three that change the result most: the strict match, the reading of "established", and M3 (`inconclusive` is a possible outcome). Sign together with Q-1 or after it, since a missing field would change a definition.
- **Q-3 Reading time. ACCEPTED 2026-12-22.** The pilot reads each published decision of the interpreted report once. Recommended: accept; a model judging would grade the same kind of text it writes.
- **Q-4 Is the held-out run worth its cost? ACCEPTED 2026-12-22: development cases first.** The held-out cases other than C-05 carry no decision (log, 2026-12-20), so the deciding recall rests on C-05 alone, annotated by Codex. Recommended: run the development cases first, then decide; label one more held-out case with decisions if a recall conclusion is wanted.
- **Q-5 What the repository receives** (M11). **ACCEPTED 2026-12-22.** Recommended: outcomes only until the evaluation is closed, counts afterwards.

## Build, once Q-1 and Q-2 are answered

Red tests on synthetic sheets, then a `decisions` command in the existing `diff-eval` tool, reusing `score::tenths` and the TOML reader already there; the runs go through the `anvil` binary. No new dependency. Stop before the first scored run: it is paid and it is the pilot's.
