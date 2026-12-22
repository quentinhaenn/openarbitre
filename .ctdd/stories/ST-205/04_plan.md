# ST-205: plan (reduced scope)

Validation covers this file, `01_story.md` (P-1, P-2, P-3), `02_specs.md` and `03_archi.md`. The tasks below assume **yes** to the three questions.

| PR | Branch | Content | Starts | Sessions |
|---|---|---|---|---|
| 1 | `story/st-205-laws-read` | Read, compare, check again | at validation | 6 |
| 2 | `story/st-205-laws-facts` | Exact spans, staleness, four guarantee rows, examples, S1 demonstration | #510 merged with T-10 | 5 |

11 sessions on the plans' scale (S 1, M 2), against 38.75 kept by the reduction note. The difference: 7 for the editor engine and its size gate (P-1), 4 for the frame PR (P-3), the rest from one story instead of two, no port, no sample-data mode and one page instead of four layers. These are estimates; the measured time of PR 1 corrects PR 2's.

Tests are written first; a fresh coder makes them pass without touching them (`git diff --name-only` checked on return).

## PR 1

**T-1 Route check, red tests, skeleton** (M, story session)
- First: the page's HTTP read of `law.status` with a linked worktree's path, against a real server on a scratch store and the Atlas fixture. If it does not answer as the command line did, stop and report: P-2 falls.
- Rules: LW-01 to LW-04, LW-100, LW-101, LW-103, LW-106, LW-107, LW-32, LW-40, LW-41, LW-43, LW-109, LW-110, LW-111, LW-113; `render/laws.mjs` for the `[R]` rules, seen failing.
- Files: `lawMode.ts`, `lawMode.test.ts`, `laws.ts`, `laws.test.ts`, `render/laws.mjs`.
- Reuse: the stub server of `review-live.mjs`, `hallmarkOf`, `toSession`, `useStories`, `useProjects`, `inScope`.

**T-2 Source and findings** (S, Sonnet). LW-01 to LW-04, LW-100, LW-101. File: `lawMode.ts`, the finding part of `laws.ts`. Read `crates/ctdd/src/lex.rs` for the word rules.

**T-3 Page** (M, Sonnet). The other rules. Files: `laws.ts`, `screens/Laws.tsx`, `g3.css`. After T-2.

**T-4 Checks, captures, review** (S, lead with an independent Opus reviewer and `ponytail-review`). Captures at 1440 and 390 px beside the reference; `07_review.md`.

**Stop: the pilot's reading of PR 1's captures and link** before PR 2, as the reduction note keeps it (T-16b). PR 1 is useful alone.

## PR 2

**T-5 Served shape and red tests** (S, story session). Compare #510's real answer with LW-10, LW-42, LW-50, LW-51 and LW-109. A difference with the signed contract is a stop.

**T-6 Spans, staleness, guarantees, examples** (M, Sonnet). Files: `laws.ts`, `screens/Laws.tsx`, `g3.css`.

**T-7 S1 demonstration, checks, review** (M, lead). Scratch repository from the Atlas fixture with real engines: the proposed text shows its finding on `link.grace_ends`; the name is then declared in the copy; `Check again` shows no finding on it. Steps 3 and 7 as amended, V1, V9, V10. The pilot runs or watches it.

## Checks of each PR

`npm test`, `npx tsc --noEmit`, `npm run build`, `npm run render`, `node render/laws.mjs`; `git diff --name-only` against `zones.toml`. No Rust is touched, so no `cargo` run.

Wrong cases tried, one per rule group: a keyword removed from the list; columns counted in UTF-16 units; a result attached by position; an absent `stale` drawn as success; the reading component without its key (the first copy's text under the second's name).

## Stops

The HTTP read of T-1 differs from the measure; #510's shape differs from its contract; any need for Rust, `store.tsx`, presence or a new dependency; red checks after two rounds; more than twice the size.

## What changes elsewhere if this is validated

- **ST-213 and PR #531:** nothing left to build; the pilot decides on closing the PR.
- **#510 (stream A):** T-11 (`law.check`) and T-15 (its proof) move to the editor's return; the exact span on `link.grace_ends` still needs its proof, through `law.status`. T-10 is needed by PR 2.
- **ST-214:** unchanged by this story; no write here.
- **CodeMirror amendment:** stays validated and not applied.
- **S1 steps 3 and 7:** `law.check` reads `law.status` on the copy. A scenario wording change, covered by P-2.
