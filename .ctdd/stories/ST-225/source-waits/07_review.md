# ST-225 review (a source opens at once)

Independent Opus reviewer, 2026-12-22, commit `678c4ce2`, tree `d05fa310`. By reading; the scenarios below are traced in the code, not reproduced in a browser.

## Final verdict: APPROVED at `8ff9e43d` (see "Second pass")

Subject to the browser suites, which the author runs on that tree.

## First pass, `678c4ce2`: CHANGES REQUESTED (small)

The cause is right and the fix removes the wait: `useRead` no longer starves, and an older store generation never replaces a newer one. Two effects of the new project list need a correction (F1, F2), and one rule of AC-2 has no test (F3).

## Findings

| # | Severity | Where | Failing scenario | Suggested fix |
|---|---|---|---|---|
| F1 | medium | `screens/ReviewG3.tsx:91-104` | `err` is final while the panel is open, and it marks the source as read-over, which unlocks the verdict. (a) The first list answer is `storage_busy`: the panel says it could not be read, and the good list that follows is ignored (`if (x \|\| err) return`). (b) The pilot declares the missing repository, returns to Review and opens a source before the new list answers: the old list is tried, "no declared repository could read it", and the new list is ignored. Before, (b) waited for the right list. Closing and reopening the source recovers. | Clear `err` when `key` changes: the text is then read and `mark` turns "not readable" into "opened". Add a refused-then-good case to the browser test. |
| F2 | medium | `store.tsx:500`, seen at `screens/Project.tsx:140` | Create a project: `NewProject` goes to its page after the store read, before the new list answers. The page starts from the old list and says "No such project. It is not declared on this device." until the answer; it said "Loading" before. Under load this lasts seconds. Removing a project shows it in the list for the same time. | Let the caller know the data is from an earlier mount, and keep `Loading` on that page until its own read answers. |
| F3 | medium (test) | `store.tsx:477`, `render/review-live.mjs:210-228` | The list delay is constant, so answers arrive in order. Deleting `gen < mine.gen` should leave the new cases green: "an older one never replaces a newer one" is not covered. | One case where the first list answer is slower than the second and differs from it. |
| F4 | low | `store.tsx:477` | Two reads can share a generation: `conn` goes `live` to `down` without a new one. If the first answers last, it replaces the newer answer until the next generation. | Number the reads (a counter in the ref) instead of comparing `gen`. Same size, and closes the case. |
| F5 | low | `screens/ReviewG3.tsx:93` | The panel can still wait without a word when the list gets no answer at all (cut or 120 s limit: `useRead` swallows it), until the next store change. Same if the action leaves the catalogue while a good list is kept: `data` and `refused` are both null. | Accept and state it in AC-4, or have `refused` cover both. |
| F6 | low | `screens/ReviewG3.tsx:333-340` | "File changes" opened while the list is null or refused reads nothing and keeps "read when opened"; it must be closed and reopened. Existed before; the refusal is now known and still not said there. | Show `refused` there too. |
| F7 | low | `screens/Inbox.tsx:60-62` | Capture opened just after the only project was removed: the state keeps the removed name, the select has no such option, and `inbox.add` still sends it. Needs the old list, so new with this change. | Send the project only if it is still listed. |
| F8 | low | `store.tsx:500-501` | A mounted screen that renders again with its older answer writes it over a newer `lastProjects`. The next mount starts from it, then corrects itself. | None needed; writing it where the answer arrives would avoid it, and the write during render. |

## Checked, no finding

- `useRead`: a change of action or input, and `enabled` off then on, give a new ref object, so late answers to the old question are dropped. Unmount: the late `setR` does nothing. StrictMode: the second effect shares the request and the same answer is set twice.
- After a pilot's write: requests are still never shared across generations. An answer sent before the write can now be shown until the new one arrives; what was on screen was at least as old, except on a screen with no answer yet, which used to say "Loading". This is what AC-2 asks. The effects that depend on an answer (`Laws.tsx:91`, `workSource.tsx:30`) tolerate it.
- ST-214 RG-24: `refresh` is untouched, and `useRead` now follows the same order rule (F4 apart). A newer refusal does win over an older success in plain `useRead`; `useLastRead` and `useProjects` keep the good answer.
- Login or environment change: `anvil.project.list` takes no input and lists every environment, so the kept answer is not tied to a login.
- Wrong content: the excerpt is asked by commit id, so the order of the repositories cannot change the text. `not-anvil` is not taken for `anvil`.
- "Opened": closing before the answer marks nothing. A refused list marks "not readable", which the verdict says.
- Other mounts: the inbox capture is the only screen that copies `useProjects()` into state at mount. Its new default is ST-169 AC-4, so the corrected expectation in `lost-answer.mjs` is right.
- The other new browser cases can fail: without `lastProjects` the first exceeds 1.5 s, without the `useRead` change the second never gets a list, without `reposFor` `/r/a` is asked, without `refused` the third waits.

## Over-engineering

Lean. `reposFor` can be one stable sort: `[...repos].sort((a, b) => +named(b) - +named(a))`. Nothing to delete.

## Run and not run

- Run on this tree: `npx --no-install tsc --noEmit` (clean), `node --test src/` (966 pass).
- Not run: the browser suites (in use by the author), any cargo command, any wrong case. The "can fail" statements above are by reading.

## Second pass

Merge candidate `8ff9e43d`, tree `e5e8bab4`, `main` at `9fab44ed` merged in. By reading again.

| Finding | Result |
|---|---|
| F1 | Fixed: `err` is cleared when the list changes, and a browser case covers a refused list followed by a good one. The case of a stale list from an earlier mount no longer exists. |
| F2, F7, F8 | Gone with `lastProjects`. Other screens start from `null` again, and `lost-answer.mjs` is unchanged from `main`. |
| F3 | Fixed: a browser case releases the first list answers last. The author reports that it fails when an older answer is accepted. |
| F4 | Fixed: `useRead` counts its askings, so two reads of one generation are ordered too. |
| F5 | Open, not blocking: with no answer at all, the next store or connection change asks again, and the verdict stays locked meanwhile. Follow-up. |
| F6 | Open, not blocking: existed before, and "File changes" gives no right to judge. Follow-up. |

Checked:

- `useRead`, every caller: a new question or `enabled` off then on starts a new count, so an old answer cannot come back. StrictMode asks twice, shares one request and sets the same answer. The gap between a pilot's write and the next answer is as in the first pass.
- The two effects of `Code`. First mount: clearing does nothing, and an error set by the reading effect is queued after it, so it stays. List changed with an error shown: the reading effect returns, the clear renders again, and `err` in its dependencies starts the read. List changed during a read: the old read is ignored and a new one starts. The mark stays as it was during the new read, then follows its result; what a failed read counts for is ST-235.
- Context: `Folio` (with `FullDiff`) and `Inspector` are both under the provider, and nothing else uses them. `FullDiff` takes the list when it is opened, as before. The page stays mounted from one pull request to the next, so only its first list is waited for.

| New | Severity | Where | Finding |
|---|---|---|---|
| F9 | nit | `screens/ReviewG3.tsx:26` | The comment of the removed `useRepos` is left above the one of `Repos`. Delete it. |

Run on this tree: `tsc --noEmit` (clean), `node --test src/` (970 pass). Not run by the reviewer: the browser suites, cargo, any wrong case (the five listed by the author are his report).
