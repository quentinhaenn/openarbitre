# ST-205: plan (reduced scope)

Validation covers this file, `01_story.md` (P-1, P-2, P-3), `02_specs.md` and `03_archi.md`. **Validated by the pilot on 2026-12-22**, yes to the three questions, `law.check` staying strictly advisory: its answer informs the pilot and never opens, blocks or satisfies a gate.

| PR | Branch | Content | Starts | Sessions |
|---|---|---|---|---|
| 1 | `story/st-205-laws-read` | The current laws, one page per rule, honest results | at validation | 7 |
| 2 | `story/st-205-laws-check` | Copies, comparison, Check, exact words, guarantees, examples, S1 demonstration | #510 merged with T-10, T-11 and `repo` | 9 |

16 sessions on the plans' scale (S 1, M 2, L 3), against 38.75 kept by the reduction note for ST-205 and ST-213. Counted differences: 7 for the editor engine and its size gate (P-1) and 4 for the frame PR (P-3). The other 11.75 are a judgement, not a sum: one story and two PRs instead of two stories and five, one page instead of four layers, no in-product sample mode and no port. PR 1's measured time corrects PR 2's figure.

Tests are written first; a fresh coder makes them pass without touching them (`git diff --name-only` checked on return).

## PR 1

**T-1 Red tests and skeleton** (M, story session). LW-01 to LW-04, LW-100, LW-101 (line and outside), LW-32, LW-40, LW-41, LW-43, LW-109 (no `stale`), LW-111, LW-113 to LW-115; `render/laws.mjs` for LW-81, LW-102, LW-112, seen failing. Files: `lawMode.ts`, `lawMode.test.ts`, `laws.ts`, `laws.test.ts`, `render/laws.mjs`. Reuse: the stub server of `review-live.mjs`, `hallmarkOf`, `inScope`.

**T-2 Source and findings** (S, Sonnet). LW-01 to LW-04, LW-100, LW-101. Files: `lawMode.ts`, the finding part of `laws.ts`. Read `crates/ctdd/src/lex.rs` for the word rules.

**T-3 Page** (L, Sonnet, after T-2). The other rules. Files: `laws.ts`, `screens/Laws.tsx`, `g3.css`.

**T-4 Checks, captures, review** (S, lead, with an independent Opus reviewer and `ponytail-review`). Captures at 1440 and 390 px beside the reference; `07_review.md`.

**Stop: the pilot reads PR 1** (captures and link) before PR 2, as the reduction note keeps it (T-16b). PR 1 is useful alone.

## PR 2

**T-5 Served shapes and red tests** (M, story session). First, on a real server with a scratch store and the Atlas fixture: the page's HTTP reads of LW-104, the longest accepted request, and the served shapes against the signed contract. A difference is a stop. Then the tests of the rules marked PR 2 and of LW-101 (span) and LW-109 (`stale` served).

**T-6 Copies, comparison, Check** (M, Sonnet). LW-30, LW-91, LW-103 to LW-108.

**T-7 Exact words, guarantees, names, examples** (M, Sonnet, after T-6: same files). LW-10, LW-42, LW-45, LW-50 to LW-52, LW-109, LW-110.

**T-8 S1 demonstration, checks, review** (L, lead). On a scratch repository made from the Atlas fixture, real engines, scratch store, with a session record written for the demonstration and declared as such: the proposed text shows `link.grace_ends` as missing, line 12, columns 55 to 69; the name is declared in the copy; `Check again` shows no finding. Amended steps 3 and 7, V1, V9, V10. The pilot runs or watches it. Then captures, independent review, `07_review.md`.

## Checks of each PR

`npm test`, `npx tsc --noEmit`, `npm run build`, `npm run render`, `node render/laws.mjs`; `git diff --name-only` against `zones.toml`. No Rust is touched, so no `cargo` run.

Wrong cases tried. PR 1: a keyword removed from the list; columns counted in UTF-16 units; a result attached by position; an absent `stale` drawn as success. PR 2: a late answer of the first copy shown under the second; the text shown before the check accepted the copy; a comparison that forgets removed lines; the service down during `Check again`.

## Stops

#510's served shape differs from its contract; any need for Rust, `store.tsx`, presence or a new dependency; red checks after two rounds; more than twice the size.

## What changes elsewhere if this is validated

- **ST-213 and PR #531:** its kept part (status, `law.check`, demonstration) is PR 2 here; the pilot decides on closing the PR. Its `law.save` part stays in git for the editor's return.
- **#510 (stream A):** its remaining list is unchanged. P-2 adds `repo` to `law.check` and to its contract row (T-13), and amends RG-209-24.
- **CodeMirror amendment:** stays validated and not applied.
- **S1:** already amended by the reduction note; no further change.
