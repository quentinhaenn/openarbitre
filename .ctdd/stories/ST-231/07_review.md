# ST-231 - Phase 8 review (independent)

Reviewed: `git diff story/g3-legibility...HEAD` at `05fb1d91` (tree `ab5fb7d0`). Skills: `reviewer`, `ponytail:ponytail-review`.

## Verdict: CHANGES REQUESTED

Grouping, folding, the examples path and the two zones work, and no row that was read is dropped. But the list states "none" while it is still being read or when the read failed, and it gives no sign of a missing environment or a truncated list. An employer pull request can also be filed under a personal project.

## Findings

### F-1 [MAJOR] A list being read, failed, partial or truncated looks complete
`ReviewG3.tsx:756` (counter) and `:771` (empty sentence). Seen in the browser with a stubbed service:

| Case | What the list says |
|---|---|
| `prs.list` still pending | "none", "No pull request matches the scope." |
| `prs.list` refused | the same |
| two accounts, employer refused or pending | "3 open · 2 drafts", nothing about employer |
| `truncated: true` | "3 open · 2 drafts", nothing about the cut |

`answered` only says the accounts were read (`store.tsx`, `acc !== null`), not the lists. The sentence is older than this story; the total beside it is new and makes the claim stronger. The old list handles the pending and failed cases (`Review.tsx:34-38`). `truncated` is parsed in `prs.ts:78` and shown nowhere.

Fix: reuse the `loading` and `problems` rules of `Review.tsx`. While an environment in scope has no list, say "Reading…" and show no total. Name the environment that failed, with its reason. When a list is truncated, say so beside the count.

### F-2 [MEDIUM] Grouping ignores the environment
`prGroups.ts:16-20`. With a personal project "Anvil" holding `/r/ANVIL` and an employer project "Work" holding `/w/anvil`, the employer pull request `acme/anvil#1` is listed under the personal "Anvil". Matching by folder name is a declared limit, but both sides already carry `environment`, so this case is avoidable.

Fix: hold a row only when `p.environment === project.environment`, with a test. Two owners of one name inside one environment remain the known limit.

### F-3 [MEDIUM] Without the project list, everything falls under "No project", unexplained
`ReviewG3.tsx:763`. While `anvil.project.list` is pending, all rows sit under "No project", then jump to their groups. If it is refused they stay there, without the note R-1 asks for. If the pilot had folded "No project", every row is hidden (0 of 5 visible in the pending case).

Fix: until the projects are read, group by repository only, or say "Reading the projects…". On a refusal, say the projects could not be read. Do not apply the "No project" fold in either case.

### F-4 [MINOR] On a phone, "Back to list" from an example leaves the examples
`ReviewG3.tsx:530`. At 390 px, from `?m=examples&sel=f476`, it goes to `#/review`. The fixtures used to be in that list, so this is a regression when going through the examples.

Fix: `go({ page: 'review', ...(fx.live ? {} : { m: 'examples' }) })`.

### F-5 [MINOR] Five rules can break with every test green
Each was broken on a copy and rebuilt; `review-live.mjs --list` still passed:
- R-4: the mark on a folded **project** header (only the repository header is checked).
- R-2: the total at the head of the list.
- R-5: the word "draft" on a row.
- R-6: the "Examples" link at the bottom of the list; the test opens the address directly.
- R-7: the lit page when nothing is open.

In the unit tests, a locator that cannot be parsed can lose its header text unnoticed (`prGroups.ts:23`).

Fix: one assertion each in the existing journey, one unit case for the locator.

### F-6 [MINOR] Laws titles are now cut at three lines, with no tooltip
`g3.css:103` applies the clamp to every `.li .t`; the Laws row (`Laws.tsx:121-124`) has no `title`. Read from the code, not reproduced. The Laws list also loses its `--iron-rail` texture in the g3 theme (`g3.css:66`) and gains the new edge, which the story does not mention.

Fix: scope the clamp to `.lp details .li .t`, or add the tooltip in Laws.

### F-7 [NIT] Records
- `theme.ts` is changed (`safeStore` exported) but missing from `zones.toml`.
- `state.json`: T-1 to T-3 have no `at`, and no task has `started`.

## Rules

| Rule | Status |
|---|---|
| R-1 groups | Partial: F-2, F-3 |
| R-2 counters | Right for what was read; F-1 |
| R-3 fold | Met |
| R-4 current one | Met; project level untested (F-5) |
| R-5 rows | Met |
| R-6 examples | Met; F-4 |
| R-7 two zones | Met in the seven themes: different backgrounds, a border and a shadow |

## Checked and right
- No row lost: unknown repository, fork, case differences, two owners of one name, a repository held by two projects, the same locator in two environments (listed twice, as before).
- Damaged storage opens everything. With full storage the fold works for the visit and nothing breaks.
- The sections are native `details`/`summary`: focusable, state exposed by the browser. The mark is `aria-current`.
- `?sel=f476` still opens the example, with the examples beside it.
- No horizontal overflow at 390, 901 and 1440 px. Laws keeps its 288 px column.

## Complexity (ponytail)
- `ReviewG3.tsx:679`: delete: the nested-toggle guard. The next line already ignores it, since the parent's `open` has not changed; removing it leaves the journey green.
- net: -1 line possible.

## What I ran
- `npx tsc --noEmit`: clean. `npm run build`: ok. `node render/review-live.mjs --list`: PASS.
- `npm test`: the first run had one failure, a time limit in `lawMode.test.ts` (264 ms) while other suites ran on the machine. That file passed alone; a second full run gave 963 pass, 0 fail.
- A scratch copy of the journey: 13 list states, then 7 themes at 901 and 1440 px.
- Wrong cases on a copy: 8 in `prGroups.ts` (7 caught), 8 in `ReviewG3.tsx` (2 caught; the 6 others are the five of F-5 and the guard above).

## Not run
- The full `review-live.mjs`, `laws.mjs`, `npm run render`, cargo, any `anvil` command, the real service.
- A screen reader, and real key presses on the sections (focus was checked, the toggle is the browser's).

## Answers
All in commit bb768c98.

| Finding | Done |
|---|---|
| F-1 | `unread` and `problemsOf` moved to `snapshot.ts`, used by both lists. Reading status without a total; failed environment named; "at least" when partial; truncated list said; empty sentence only once all is read. A first read that is refused is now reported in the old list too. |
| F-2 | `groupPrs` compares environments when both are known. Unit test. |
| F-3 | Pending: repositories under "Reading the projects…", not foldable. Failed: "The projects could not be read.", with a fold key apart from the saved "No project" one. `useProjects` now says `pending`. |
| F-4 | "Back to list" from a fixture returns to `m=examples`. |
| F-5 | Journey assertions and the locator unit case; each seen failing on a broken copy. |
| F-6 | The cut applies to `.lp details .li .t` only. The Laws list keeps the flat rail and edge, which R-7 asks of the list. |
| F-7 | `zones.toml` and `state.json` completed (`at` from the commit times; `started` was not recorded). Nested-toggle guard deleted. |

The journey's stub now parks held requests and destroys them before the next case: Chrome makes a request for the same address wait on one still open.
The random failures of the ST-220 part of `review-live.mjs` (also seen on `05fb1d91`) came from Chrome keeping the pages left behind with their open connections, six at most. Fixed by a launch flag in `render/check.mjs` (`c8ce3b5a`).

## Second pass

Reviewed: the fixes of `bb768c98`, then the two merges of main (`68727e72`, `74e7083e`), at `74e7083e` (tree `1bda8b44`).

### Verdict: CHANGES REQUESTED, two small fixes (S-1, S-2)

F-2, F-4, F-5, F-6 and F-7 are fixed. F-1 and F-3 are fixed in every case first reported; each keeps one uncovered path, below. The merge lost nothing.

### S-1 [MEDIUM] A refused account list still reads as "none" (rest of F-1)
`ReviewG3.tsx`, `reading` and `failed`; `store.tsx`, `answered = acc !== null`. With `prs.account.list` refused, the page says "none" and "No GitHub account is set (Environments), or the prs module is off". Neither is known. The wording is older than this story, but it is the false "none" F-1 is about.
Fix: expose the refusal of `prs.account.list` from `usePrSnapshots`, show "The GitHub accounts could not be read." with its reason, and no total. Add the case to the journey.

### S-2 [MEDIUM] Folding the group of a failed project list hides the failure, and is remembered
`ReviewG3.tsx`, the `${g.key}?` key. The separate key does its job: a saved "No project" fold hides nothing. But the warning sits inside the foldable group, and the new key is saved too (`["p:No project?"]`). After one fold, the next failure shows "No project · 3 open · 2 drafts", 0 rows and no reason: F-3 again. The heading "No project" is also a claim that cannot be made then.
Fix: treat failure like pending: "The projects could not be read." as a line above, then the repositories without a project header. The second key goes away.

### S-3 [MINOR] A project scope can show its rows under another project
Two personal projects A (`/r/web`) and B (`/s/web`), scope set to B: the rows appear under "A". `groupPrs` receives every project whatever the scope. Present in the first version, missed in my first pass.
Fix: when a project is selected, pass only that project to `groupPrs`.

### S-4 [NIT] Tests and old list
- The filter of failures by the selected environment (`inScope`) can be removed with the journey still green.
- `problemsOf` in the old list is right: a refused first read now shows its reason, and the other environment stays listed. No test covers that screen. When every list is refused it still adds "No pull request matches the scope." under the reason, as before.

### Merge
- One conflict, in the `review-live.mjs` stub. The result keeps this branch's `prs.list` and main's `diff.report` (`S.reports`, `S.lostReport`). Compared with an automatic merge, nothing else was edited by hand; the second merge has no manual change.
- The Chrome flag in `check.mjs` changes the test browser only.

### What I ran
- In the worktree: unit tests, 978 pass, 0 fail.
- In a scratch copy of this tree: `tsc` clean, build, one full `review-live.mjs` (ST-231 and ST-220 parts PASS, 44 s).
- A scratch probe of 14 states of the list and 2 of the old list, one browser at a time.
- 9 wrong cases on the copy: 8 caught, among them the environment check, the refused first read, the saved fold on failure and "at least". The one that passed is in S-4.

### Not checked
- `laws.mjs`, `lost-answer.mjs`, `bar.mjs`, `npm run render`, cargo, the deployed interface, a screen reader.
- The cause given for the random failures (pages kept with their connections): the full journey passed once here, I did not reproduce the failure without the flag.
- The Laws list on screen: the clamp's scope was read in the CSS, and measured by the journey on the examples list only.

### Answers to the second pass

| Finding | Done |
|---|---|
| S-1 | `usePrSnapshots` gives `refused`. The list says the accounts could not be read, with the reason, without total or empty sentence. Journey case. |
| S-2 | A failed project list is shown like a pending one: a warning above the list, outside any fold, repositories without a project header. The second fold key is gone. Journey case. |
| S-3 | With a project selected, `groupPrs` gets that project only. Journey case. |
| S-4 | Journey cases for the environment filter and for the old list; each seen failing on a broken copy. |
