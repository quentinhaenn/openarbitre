# ST-152: PR review screen on the v2 engine

Chantier 6, epic E6-B. Audit Part III chantier 6 item 2. Needs chantier 2 ST-118 (`decisions`, `impact` in `diff.summary`), chantier 3 ST-126 (`arbitre.memory.context_for`), chantier 4 ST-131 and ST-133 (`ctdd.compile`). Shapes below come from those stories' specs; the coder re-reads their `docs/contract/ST-*.md` once and asks the owner if a fixture literal differs (a test is never touched by the coder).

## Verdicts
| Claim | Verdict | Evidence |
|---|---|---|
| `Prs.tsx` shows "not yet" next to the decision list | confirmed | `Prs.tsx:269` `<NotYet part="prsSummary" inline />` then `:271` `<DecisionList ...>`; `prs.ts:197` `toDecisions` already reads `decisions` and `decisions_error` (chantier 2 verdict) |
| impact radius (unmodified callers) missing | confirmed | no `impact` read anywhere in `src/`; ST-118 adds `impact: {untouched_callers:[{symbol,file}], tests:[...]}` |
| notes linked to touched symbols missing | confirmed | `Prs.tsx` has no memory read; `Panel.tsx:97-128` shows notes for requests only |
| story rule coverage missing | confirmed | no `ctdd.compile` read; ST-133 returns `{rules, gaps, scope_files, ...}` |

## Rules
**RG-152-1** `impactOf(summary)`: `null` without an `impact` key; else `{callers, tests, line}` where `line` is `No caller outside this PR`, `1 caller outside this PR` or `N callers outside this PR`, followed by `, M test(s)` when tests exist.
**RG-152-2** `sortDecisions(ds)`: `violates` first, then `uncovered` by risk (`high`, `medium`, `low`, `unrated`), then `respects`; stable inside a class. `decisionsErrorWords(id)`: `change_too_large` gives `The change is too large to read decisions (more than 1000 files).`, anything else `The decisions of this change could not be read.`
**RG-152-3** `contextInput(project, files, symbols)` is the `arbitre.memory.context_for` input `{project, files, symbols, hops:1, max_notes:8}` with `files` capped at 50; `notesOf(answer)` lists notes fresh first, `stale` flagged.
**RG-152-4** `storyOf(pr)`: `ST-<n>` from the branch (`st-152/...`) or the title (`ST-152: ...`), else `null`. `coverageLine(compiled)`: `N of M rules covered` plus `; missing: A, B` when gaps exist.
**INV-152-1** A section whose source action is absent from `st.can([...])` shows one line "not available on this server", never an empty list.

## Acceptance criteria
AC-1 `NotYet` removed from the PR sheet; AC-2 on a PR with `decisions`, `impact` and a story id, the sheet shows the four sections (manual, pilot); AC-3 all pure functions tested.
