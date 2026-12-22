# ST-205: devil's advocate on the reduced plan

One independent pass (fresh Opus agent, 2026-12-22) on `80684b0d`. Verdict: **go with amendments**. It read code and ran no server or interface test. The passes on the earlier, larger plan are in git at `3d0ed00e`.

The amended text below has **not** been reviewed again.

| # | Finding | Disposition |
|---|---|---|
| B-1 | `law.status` reports `spec_drift` on every proposed rule; `law.check` leaves it out | The proposal to replace `law.check` is withdrawn. LW-104, LW-114 |
| B-2 | `law.status` reads the file twice: text and findings can differ while a session writes | Same. The text checked is the text shown (LW-104) |
| M-1 | A leftover folder makes `law.status` answer for the main checkout | Nothing is shown before `law.check` accepts the copy (LW-104) |
| M-2 | The interface cannot prove which repository a copy belongs to | The list is an offer; the engine proves it, given a `repo` input: question P-2. T-8 says how its session record is made |
| M-3 | Removed lines were never shown | LW-107, with a deletion-only test |
| M-4 | `Check again` by remounting loses the last text when the service is down | Explicit reads held in the screen (LW-30, LW-108) |
| M-5 | A copy's own results were ignored | LW-110 |
| M-6 | A green `PASS` survived on the story and project pages; `modelCheck` says "passed" from an empty list | LW-109 covers `RulesCard`; LW-114 deletes `modelCheck` |
| M-7 | Requirements dropped without saying so | Restored: LW-45, LW-50 to LW-52, LW-115. RC-L11's cost is in P-1 |
| M-8 | Overlap with #510 not planned | `01_story.md`, Dependencies; `04_plan.md`, last section |
| m-1 | Wrong name for the 390 px capture | Corrected |
| m-2 | T-1 and T-3 undersized; saving not broken down | T-3 is L and T-1 lost the route check and the copy rules; the uncounted part of the saving is called a judgement |
| m-3 | One unreadable law refuses the whole copy | LW-106 |
| m-4 | The served detail was lost | LW-40 |
| m-5 | A proposal cannot be linked to | Stated in "Out of scope" |

The reviewer also suggested shipping the reader of current laws first and the copies later: adopted (PR 1, PR 2).

Checked true by the reviewer: `law.status` is readable by the page over HTTP and accepts a worktree path (by reading the code); 45 keywords; the lengths of the laws; line 12, columns 55 to 69; `Frame.tsx` has one user; #510's T-10 and T-11 are not written. Not checked: the timings, a live HTTP call (T-5 does it first), the visual fit.
