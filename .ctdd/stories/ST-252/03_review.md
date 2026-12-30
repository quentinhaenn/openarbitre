# ST-252 · Review

Two independent read-only Mistral Flash sessions, neither of which wrote a test or code of the story:
`s-12496c747d8a` on the whole diff (verdict: return), `s-8a0c633a4957` on the fixes (F1 to F6 closed, F8 open).
Arbitrated by the delegated orchestrator. No human validation is claimed here.

## Findings

| # | Finding | Decision |
|---|---|---|
| F1 high | A continuation could be queued and delivered after the pilot stopped the session | Fixed: facts read again under the lock, a push to a session the pilot stopped is skipped. Red test first |
| F2 medium | `needs.ts` did not say why an item is held | Fixed, three sentences, red test first |
| F3 medium | A same-named test could answer for an ignored sealed test | Fixed: the seal covers attributes, signature and body; an ignored line is not a pass. Two red tests first |
| F4, F5 low | The note did not name its session; the mandate did not say to commit | Fixed, red tests first |
| F6 low | A continuation was delivered while the report could not be read | Fixed: it waits; the pilot sees `no_live_session` |
| F7 low | Reads repeated for each delegated item of a list | Kept: nothing is read without a delegation |
| F8 | A call of `delegate` without `on` withdraws | Kept: the catalogue reads every absent boolean as false; it removes an authority, never gives one. Said in the description and the contract |
| F9 low | The tool timeout applies to every server | Kept: the file only holds Anvil's |
| R1 low | An ignored same-named neighbour refuses a passing sealed test | Kept: safe side, can be contested |

Accepted ceiling: a sealed test whose module is cut off, with a same-named test in the same program, still reads as passed. It takes a visible edit that the review sees.

Over-engineering pass (ponytail) on the product diff: no abstraction, option or dependency to remove; the emptied filter of the code proof was deleted.

## Found by the live run, fixed before the merge

| Finding | Fix |
|---|---|
| The planner stopped to ask for a section of `AGENTS.md` that only this repository has | The mandate says that a missing file is not needed, what to decide alone and when to ask |
| The planner invented the form of `zones.toml` | The mandate gives the path and the form |
| Rules written as list items were not read, the sheet was accepted, and the skeleton could never hand over (`nothing_sealed`) | The parser reads them; a sheet that cites no rule is refused at its hand-over |
| The tags were put inside the test functions; the refusal did not say where they are read | The refusal and the mandate say it |
| Vibe served each session the tools of the first role of the day: the coder had no action to move its tasks | The tool server's folder is the session's copy (`docs/decisions/vibe-headless.md`) |
| `agents.chantier.open` answers a session differently from the pilot | By design (RG-252-10); listed with the other two such actions in the conformance test |

## Contested tests

Two tests were wrong and went back to their author: `row_2` of the domain set, and the orchestrator's own test of the unread sheet (contested by the coder). One coder widened the code to please a wrong test and one skipped sealed tests without a manifest: both refused, the second with a new red test.

## Live run

2026-12-30, throwaway store and repository, real Mistral sessions, built from the merge candidate. The pilot's two gestures (the sheet, the last phase) were simulated by the orchestrator and are not a reception by the pilot.

One intention (a loyalty price, an overflow to fix) went from `open` to the last decision in 14 min 23 s, with five sessions for five roles and nothing copied between them. The server was killed (`kill -9`) during the skeleton phase: no session lost, none started twice. The coder's process was killed 30 s after its start: one continuation, same session, sealed tests green at the hand-over.

| Role | Model | Runs | Input not cached | Cached | Output | Time |
|---|---|---|---|---|---|---|
| planner | Flash | 1 | 23109 | 579584 | 14673 | 99 s |
| devil-advocate | Flash | 1 | 15955 | 139776 | 12578 | 70 s |
| skeleton | Flash | 1 | 59856 | 2395648 | 68447 | 418 s |
| codeur | Nano | 2 | 6098 | 232320 | 8880 | 124 s |
| reviewer | Flash | 1 | 30770 | 723968 | 21963 | 132 s |

Checked outside Anvil in a fresh clone: 14 tests red at the skeleton commit, 14 green at the code commit, no test file changed by the coder. Cost reported: 0 $.
