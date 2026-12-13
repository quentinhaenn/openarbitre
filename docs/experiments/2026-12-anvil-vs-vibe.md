# Experiment: three stories with and without Anvil (2026-12)

Each story is built twice from the same commit of `main`: once through the Anvil cycle and tools, once by the pilot vibe coding with plain Claude Code. Three stories, compared one by one. Qualitative: n = 3 is no statistical proof and is reported as such.

## Arms

| | Anvil arm | Vibe arm |
|---|---|---|
| Who drives | the C-TDD cycle (sheet, devil's advocate, red tests, fresh coder), pilot arbitrates | the pilot, prompting Claude Code |
| Tools | `kg`, `code`, `law`, `diff`, AGENTS.md, skills, Anvil MCP | `claude --safe-mode` (no CLAUDE.md, skills, plugins, hooks, MCP) |
| Models | per AGENTS.md (Sonnet, Haiku) | the pilot's choice, recorded |
| Input | the brief below, identical for both arms | same |
| Branch | `exp/<story>-anvil` | `exp/<story>-vibe` |

Each arm runs in its own worktree from the same base commit; neither reads the other's branch. AGENTS.md still sits in the vibe worktree as a file: the vibe arm does not open it on purpose.

## Bias controls

- **Order**: story 1 Anvil first, story 2 vibe first, story 3 both at once.
- **Blind review**: a fresh session gets both diffs as `A` and `B` (assignment by coin flip, recorded after scoring) and scores them against the acceptance criteria. The pilot does not pick a favourite before the scores.
- **Merge rule (fixed in advance)**: the better blind score merges; the other branch is kept, not deleted. A tie merges the smaller diff.

## Measures, per story and arm

| Measure | How |
|---|---|
| Cost | input/output tokens and dollars, summed from the session transcripts' `usage` |
| Wall time | first prompt to the last commit |
| Pilot time | number of pilot interventions (arbitrations, prompts) and minutes, noted by the pilot |
| Acceptance | each criterion met or not, by the blind review |
| Defects | defects found by the blind review, by severity |
| Test strength | `cargo mutants` on the touched files of both branches (this experiment only; mutation is suspended for the sprint) |
| Diff size | lines added and removed, files touched |
| Appropriation | a few days later, the pilot explains each version's trade-offs without reading the code; scored against the diff |

Results go in a table at the end of this file, one row per story and arm, filled after each story.

## Stories (briefs given to both arms)

### E-1 `law verify` passes on main (bug, S)

On `main`, `anvil law verify` exits 1: `INV-01..03` and `REF-01..03` of `laws/agents.law` report `VACUOUS 0 of 10`, so these laws check nothing.
- AC-1 `anvil law verify` exits 0 on `main`.
- AC-2 Each of the six laws is exercised by at least one generated case, and still fails when the code it covers is broken (show one break per law).
- AC-3 A law that no case exercises is still reported `VACUOUS` (the check is not weakened to pass).

### E-2 `code symbol` structured and ranked (tool, S/M)

`anvil code symbol` helps agents find a symbol but its output is noisy text.
- AC-1 A structured output (JSON) per match: symbol name, kind, file, line, enclosing module.
- AC-2 Matches are ranked: exact name before partial, definitions before references, then by path; the order is stable.
- AC-3 The text output stays readable for a person and lists the same matches in the same order.
- AC-4 A name with no match returns an empty list and exit 0.

### E-3 Run only the tests a diff reaches (feature, M)

The full suite takes about 3.5 min; most PRs touch one area.
- AC-1 Given a git range, a command lists the tests reached by the changed code, through the code graph (`TestedBy` links and callers).
- AC-2 A change to a file with no known test, or to a `Cargo.toml`, falls back to the whole crate (never silently runs nothing).
- AC-3 The list can be passed to `cargo nextest` as a filter.
- AC-4 On three past PRs, the selected tests include every test that failed on that PR before its fix.

## Results

| Story | Arm | Tokens | $ | Wall | Pilot (n / min) | AC met | Defects | Mutants caught | Diff | Appropriation |
|---|---|---|---|---|---|---|---|---|---|---|
