# ST-214: review (phase 8)

Independent reviewer: one Opus agent that wrote none of the code, 2026-12-22, in its own worktree. Three passes: the whole change, then the fixes of the first pass (on `4a888ef1`), then the fixes of the second (on `165b9cad`). All browser work used a stub server.

**Verdict: no go at the first pass, go with amendments at the second, and at the third "no go until one line is fixed, then go".** That line is fixed in `8c116af9`. A second independent Opus reviewer, sent by the orchestrator, then read that commit: fixed, no new defect.

## First pass

| # | Finding | Outcome |
|---|---|---|
| 1 | blocking: the wait for a change was cut at 120 s and shown as a service that is down (a rule of this story, RG-23) | fixed: at its limit the page asks again |
| 2 | an old read could overwrite a newer state | fixed: a read that ends after a newer one is dropped |
| 3 | "Nothing was sent" said in a chain whose first action had left | fixed (RG-22) |
| 4 | the page stayed held after a known outcome | fixed: 5 s at most (RG-24) |
| 5 | text typed on Knowledge erased by a late answer | fixed: a field is cleared only if it still holds what was sent |
| 6 | the same on other fields | fixed the same way |
| 7 | Touch ID had no limit of its own | fixed: 65 s |
| 8 | doubts stated by the server itself disappeared after 6 s | fixed: 20 s |
| 9 | a newer line replaces the unknown one | accepted |
| 10 | dropped waits stayed open and filled the browser's six connections | fixed: they are cancelled |

## Second pass: two regressions of these fixes

| # | Finding | Outcome |
|---|---|---|
| A | major: with the window open and its reads hung, they piled up and no write could leave | fixed: one look at a time |
| B | major: the page could believe the window open and never offer to open it again | fixed: it reads the window after opening it, and forgets it when an answer says it is closed |
| C | minor: one request that hangs hid the whole first load | fixed: what the service offers is shown first |
| D | minor: enrolling had no limit | fixed: 65 s; read only, no step covers it |

The reviewer closed A, B and C with its own probes at the third pass, and D by reading.

Mutations: three survived (a panel closing on any outcome, "Clean up idle" showing a refusal before an unknown, no second read of the window after an opening). Each now has a step that fails on it. The step "stays longer than 6 s" could not fail; it now can. A filter that matches no step now fails.

After the last pass, the step of finding A failed once in a full run: it expected one hung read, and won or lost a race. The page can have two, the full read that follows the load and the 5 s look, and stays at two (watched for 40 s). The step now forces both every time.

## Third pass: the merge with main

| Finding | Outcome |
|---|---|
| blocking: the limit replaced the signal with which Review (ST-225) drops an older report; two unit tests failed | fixed: both signals are joined |
| found by the lead at the same time: 120 s would cut a healthy `diff.summarize` (a fetch, then a model call of 120 s) or a long `diff.report` | fixed: 10 min for both, unit test first |
| wording, asked by the orchestrator: a report without an answer was shown as a service that is down | fixed: the outcome is unknown, and only the pilot asks again; a step in `review-live.mjs` |

Ponytail: nothing to cut at the second pass.

## Accepted

- The browser may resend a request by itself (RG-21), accepted for now by the pilot.
- Chrome opens six connections. When six reads of the page get no answer, the next action leaves only once one of them ends, and is unknown at its own limit. A cap of 3 or 4 reads at once was built and dropped: with 3, three slow lists keep the page from reading anything else (a step of `review-live.mjs` failed every time), and with 4, one open terminal takes the last connection. A service that answers no read would not answer the action either.
- `VerbBar` still recognises one case by its sentence; that file is being changed by another stream.

## Not checked

Real Touch ID, the real service, Safari and Firefox. No step covers enrolling, Environments, the review reasons or the agenda blocks on a lost answer.
