# ST-239 review

Independent readers, none of whom wrote the code. They read exported copies; no cargo run by any of them.

| Pass | On | By | Verdict |
|---|---|---|---|
| Contract and plan, before the code | `3aa37df4` | Opus | five blocking findings, all taken into R-10, R-12, R-13 and the contract text the pilot signed |
| Red tests | `af818d5f` | Opus | every expected value of `changes.rs` matches git by hand; coverage gaps closed in `6d19025e` |
| Whole change, first pass | `07bad20a` | Opus, `reviewer` and `ponytail-review` | changes requested: F1, F2 blocking |
| Fixes, second pass | `34dff037` | same reviewer | approved, nothing blocking; G1 to G6 |

## What was found, and where it ended
- **F1** A document that lands after its hand-over could be approved without having been on screen. Fixed: a part counts as read only for the content it was opened with.
- **F2** Every store change read every file of the change again. Fixed: each side is read once, four at a time, with a progress count.
- F3 what Light gives up, F4 lines left out, F5 images, F6 a name held outside any project, F8 words lost after a code fence: fixed.
- F7 two repositories of one project holding the same name: one is shown, silently. Goes to ST-237.
- G1 no test held "every file read before Approve": test added, and it fails when the check is broken. G2 the count left the live region. G3 a work item of no project says so before any click, both buttons off. G4, G5 fences. G6 a failed read is tried again at the next store change: test added.
- G1 to G6 were closed by the lead after the second pass; no reader has seen that last commit.

## Known ceilings
- A failed read waits for the next change of the store; there is no "read again" button.
- The page's work grows with the square of the number of files: 3 000 files took 3.4 s against a stub that answers at once.
- A single lower-case word after a code fence is taken for its language and not shown.
