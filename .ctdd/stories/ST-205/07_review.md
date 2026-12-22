# ST-205 PR 1: review (phase 8)

Independent reviewer: a fresh Opus agent that wrote none of the code, 2026-12-22, on `201ec2c1`. Method: the `reviewer` skill, then `ponytail-review`; three probe scripts in Chrome on the built page, 20 mutations on a copy. **Verdict: go with amendments** (1 blocking, 4 major, 9 minor).

The fixes below were written and checked by the lead; **the reviewer has not read them again**.

| # | Severity | Finding | Outcome |
|---|---|---|---|
| 1 | blocking | `\degraded` rules did not exist for the page: missing from the list, their lines given to the rule above | fixed; a test compares `RULES` with `is_primitive` of `parse.rs` |
| 2 | major | "Names the compiler could not resolve" also listed `spec_drift`, `no_check`, `duplicate_id`: the service gives them the kind `resolve` | fixed: only `missing` and `ambiguous`; the journey now serves the real kind |
| 3 | major | a repository that could not be read was reported as "the rule is not there" | fixed: `<repository> could not be read, so <rule> cannot be looked up` |
| 4 | major | a short address opened a rule before every repository was read, then took it back | fixed: nothing opens while a repository it depends on is still read |
| 5 | major | the answer of Verify was drawn as a lasting success, and its `diagnostics` were dropped | fixed: the served words, dated, without colour; same for Compile |
| 6 | minor | two results for one id: only the first was shown | fixed: none is attached, both are listed apart |
| 7 | minor | direction characters still raw in short fields | fixed in `toDomains`, and where a repository or a file name is drawn |
| 8 | minor | an absurd date blanked the Project page | fixed: one date function for the card and the page |
| 9 | minor | "1 finding" after a syntax error, when the later checks did not run | fixed: the page says so |
| 10 | minor | the way back on a phone lost the place in the list | fixed: the focus returns to the rule just left |
| 11 | minor | after a new read the focus stays on the line number, not on its text | accepted |
| 12 | minor | "and whether they hold" in the page's subtitle | fixed |
| 13 | minor | a bad character before a rule keyword; `1.5h` coloured as valid | first fixed; the second is colour only, noted in the code |
| 14 | minor | 20 000 findings on one line were slow | fixed, with a bounded test |

Surviving mutations: the rule keywords, the id class, units, built-ins, hidden characters, the kinds of the name table and the second result now each have a test. `LW-113` has no test of its own: `Story.tsx` and `Project.tsx` compile against the card, which is what the rule asks.

Ponytail: `col` removed from `Place`; `parseVerdictLine` and the second badge style deleted; one date function. Kept: the name table, which repeats findings, until PR 2 (LW-45).

## Known limit, outside this PR

The service keeps one flat list of results and filters it by rule id only (`law.rs`, `store_verdicts` and `status`). A result recorded for `REF-01` of one law can be served under `REF-01` of another. When both are recorded the page now attaches neither; when only one is, the page cannot tell. It needs its own ticket in the engine.

## Not checked

The real service in the browser (only this repository's own two laws were read through the real `law.status`), a screen reader, a full keyboard pass, contrast.
