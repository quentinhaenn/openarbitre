# ST-205: read a law and see whether it holds (MVP C.4, reduced scope)

Revision of 2026-12-22. It replaces the plan of 2026-12-21 (`3d0ed00e`, 61 sessions with the editor) after the pilot's [scope reduction](../../cadre/mvp/scope-reduction-2026-12-21.md) and after what landed on `main` since. The earlier text stays in git; it is the starting point when the editor returns.

Unit C.4 of stream C. Zone `Gen` (interface only). **Not validated: nothing here is built before the pilot's answer** to the three questions below.

## Need

A session proposes a law in its working copy. The pilot must read it, see what the compiler says about it at the right place, and see what the last verification proved, without opening an editor or a terminal.

Today's Laws page shows the main checkout's law as uncoloured text with one line per diagnostic. It never shows a proposed law, has no page per rule, shows a result as a badge with no rule for how old it is, and does not follow the G3 design of Review.

## What the pilot gets

1. **A page per rule** in the G3 composition: the list of rules on the left, the rule in the middle with its title, result and age, the coloured source beside it.
2. **Proposed or current.** For each session's copy of the repository, the law as it stands in that copy, uncommitted lines included, with the compiler's findings on their lines and the lines that differ from the current law marked.
3. **Check again.** One button re-reads that copy; the line under it says when the text was read and what was found.
4. **What was proven, in exact words**: tests, exercise, model exploration and proof stay four separate statements; an old result is shown as old.

## Three questions for the pilot

| # | Question | Recommendation | If the answer is no |
|---|---|---|---|
| **P-1** | Build the reader with plain page elements and leave CodeMirror for the day editing returns? This changes the 2026-12-21 note, which kept the CodeMirror tasks because the read-only layer was planned on it. | **Yes.** Laws are 9 to 35 lines long today. A read-only page needs no editor engine, no new dependency, no 135 kB chunk and no size gate. The page's own text is also what the pilot's VoiceOver test found missing in CodeMirror (continuous reading in Safari, reachable diagnostics); to be confirmed by a new test, not assumed. | The reader is built on CodeMirror as in `3d0ed00e` (T-1, T-7, T-8, T-9, T-11): 7 sessions more, and the already validated dependency is installed. |
| **P-2** | Make **Check** re-read the copy through `law.status`, and postpone `law.check` with the editor? | **Yes.** `law.check` compiles a text that is not on disk; without an editor every text is on disk. Measured on 2026-12-22: `law.status` on a worktree already returns the uncommitted text and its findings (evidence below). It takes #510's T-11 and T-15 out of this story's way and removes story ST-213. | #510 finishes `law.check` first, and the screen sends it the text it has just read. The action has no `repo` input in #510's current descriptor: with several repositories only `worktree` can name one, which must be settled before its contract is signed. |
| **P-3** | Drop the early "frame focus" PR? | **Yes.** `screens/Frame.tsx` is used by one screen, `Scenarios.tsx` (sample data). Review and this page do not use it, and the Knowledge tasks that waited for it are postponed. | It stays as planned in `3d0ed00e` (4 sessions); nothing here waits for it. |

## Evidence for P-2 (run on 2026-12-22, installed binary, scratch repository and scratch store)

The Atlas fixture committed on `main`, plus a linked worktree whose `laws/sharing.law` holds the proposed v2 text, **not committed**:

| Read | Text returned | Findings |
|---|---|---|
| `law.status --repo <main checkout>` | the 9-line current law | none |
| `law.status --repo <worktree>` | the 13-line proposed law | `missing`: `` `link.grace_ends` is not in the code `` and `spec_drift`, both at line 9 column 1 |

Two limits. Today the finding sits on the rule's first line; its exact span (line 12, columns 55 to 69) comes with #510 (T-3b, written, not merged). And this was read through the command line; the page's HTTP route is checked by the first task.

Cost on this repository: 14 s for the first read, then 0.35 s twice (the index is cached). A copy is therefore read only when the pilot selects it.

## Acceptance criteria

1. The 45 keywords of the page equal the compiler's; a word added on either side fails a test.
2. The source shows line numbers, coloured words, and every finding on its line, or on its exact span once the engine serves one. A finding outside the text is listed apart, never moved to a nearby line.
3. Selecting a copy shows that copy's text, path and session. The text of one copy is never shown under the name of another, including while a read is in flight.
4. `Check again` sends one read. The page says when the text was read, and that a clean compile is neither a test result nor a proof.
5. A refused or unread copy, a law absent from the copy, and a law with no finding are three different sentences.
6. Only a `pass` that the engine does not mark stale is drawn as success. Before #510 the engine does not say whether a result is stale: the page then shows the result's revision and date and says that its freshness is unknown.
7. A result attaches to a rule by its id. A result whose rule is gone is listed as such; an id used twice gets no result.
8. No example is given a value that nothing executed.
9. Everything works by keyboard and at 390 px; the page follows G3 beside the reference captures `g-forge-folio-t3-law.jpg` and its 390 px sibling.

## Out of scope

Editing, drafts, saving, conflicts (postponed on 2026-12-21). Checking a text that is not on disk. Detecting a law changed after its plan was validated (frozen with S-A5 PR 2; the page must not suggest it does). Evaluating an example. A rule "in words" beyond its written title: no source serves it. Any change to Rust, the contract, presence or `store.tsx`.

## Dependencies

- **PR 1 waits for nothing.** It uses only `law.status`, `law.compile`, `law.verify` and `agents.session.list` as they are on `main`.
- **PR 2 waits for #510** (S-A5 PR 1): exact spans, staleness, guarantee words (written on its branch) and the per-rule facts of T-10 (not written).

## Cycle

Full cycle kept, although the reduced scope would fit the light one: the plan exists and the page states guarantees. One independent devil's-advocate pass (`05_da_review.md`), then the phase 8 review on each PR.
