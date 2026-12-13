# Experiment: three stories with and without Anvil (2026-12)

Each story is built twice from the same commit of `main`: once through the Anvil cycle and tools, once by the pilot with Claude Code set up the way a competent engineer would, without Anvil. Three stories, compared one by one. Qualitative: n = 3 is no statistical proof and is reported as such.

## Arms

| | Anvil arm | Engineer arm |
|---|---|---|
| Who drives | the C-TDD cycle (sheet, devil's advocate, red tests, fresh coder), pilot arbitrates | the pilot, prompting Claude Code |
| Instructions | the repository's `AGENTS.md` | `AGENTS.engineer.md` (`docs/experiments/AGENTS.engineer.md`): the pilot's engineering rules, no C-TDD cycle, no role split |
| Tools | Anvil (`kg`, `code`, `law`, `diff`), its store, its MCP, the cycle skills | Claude Code with no skills (`--disable-slash-commands`) and no MCP (`--strict-mcp-config`); the user's global CLAUDE.md and plugins stay, as in daily work |
| Repository | a worktree of the pilot's checkout, fresh session | its own fresh clone outside the checkout (no project memory), with `.ctdd/` and `.claude/` deleted, `AGENTS.md` replaced by `AGENTS.engineer.md`, no Anvil store |
| Branch | `exp/<story>-anvil` | `exp/<story>-engineer` |

The engineer arm may build and run `anvil` only as the product under change (its tests, the command the story is about), never as a navigation or knowledge tool: the code graph and the knowledge graph are what the Anvil arm brings.

Both arms start at the same commit of `main`, in separate directories; neither reads the other's branch. `laws/` stays in both: it is product source (E-1 is about it).

### `AGENTS.engineer.md`

The pilot's engineering rules, kept from `AGENTS.md`: read before writing (trace the flow, reuse what exists); KISS, YAGNI, DRY, SOLID with restraint; modules depend on the foundation only; comments say what, the why goes in the PR; tests must be able to fail (break the code once, no hollow assertions, a boundary case per behaviour); boy-scout rule; protected `main`, draft PR, trade-offs in the body; the fast local checks (`cargo fmt --check`, clippy `-D warnings`, `cargo nextest run` on the touched crates); everything in English. Removed: the C-TDD cycle and its phases, `state.json`, tests-first by a fresh coder, model per role, the frozen-contract and zone rules.

## Bias controls

- **Order**: story 1 Anvil first, story 2 engineer first, story 3 both at once.
- **Blind quality score**: a fresh session gets both diffs as `A` and `B` (coin flip, revealed after scoring) and scores code and tests against the acceptance criteria.
- **Merge rule (fixed in advance)**: the better blind score merges; the other branch is kept. A tie merges the smaller diff.
- The pilot's own times are not blind (the pilot drove the engineer arm): reported as such.

## Measures, per story and arm

| Measure | How |
|---|---|
| End-to-end time | first pilot message to the PR ready, from the session timestamps |
| Pilot messages | number of messages the pilot writes to reach the end, from the transcripts |
| Time to find the place (agent) | at the start, the agent's time and tool calls until its first edit in a file the final diff keeps, from the transcripts |
| Time to find the place (pilot) | during review, the pilot's time to locate where the change lives and what it touches, noted by the pilot |
| PR review time | the pilot's review, start to end, noted by the pilot |
| Decisions | the decisions taken during the story (by whom, where they are written), listed from the transcripts and the PR |
| Understanding (appropriation) | right after the review: the pilot justifies the code without rereading it (what each part does, why this choice, whether it meets what was wanted); a fresh session asks the questions from the diff and scores the answers against it |
| Code and test quality | the blind score; `cargo mutants` on the touched files of both branches (this experiment only) |
| Validity | acceptance criteria met, local checks green, defects found by the blind score |
| Cost (secondary) | tokens from the transcripts' `usage`, recorded automatically |

Results go in the table at the end, filled after each story.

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
- AC-4 On two past breakages given in the brief (the change that broke `main` before #473, and one more prepared before the story starts, identical for both arms), the selected tests include every test that failed.

## Results

| Story | Arm | End-to-end | Pilot msgs | Find place (agent) | Find place (pilot) | Review | Decisions | Understanding | Quality | Mutants caught | Validity | Tokens |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
