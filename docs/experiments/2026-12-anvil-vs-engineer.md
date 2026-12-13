# Anvil and everyday Claude Code — paired field study, December 2026

**Question.** On my own project, does the complete Anvil workflow reduce my active attention per valid, reviewable change while preserving code quality and my ability to explain and modify it? Three paired stories, six fresh starts, one experienced pilot. Report each pair individually. This cannot identify the effect of one component, predict performance on another product or establish statistical significance.

## Before either arm starts

- Freeze this protocol revision, both prompts, common brief, acceptance fixtures, judge instructions, challenge questions and private checks. Record their hashes and preparation time. Keep private checks and answers outside both working directories and the knowledge store. Use a neutral evaluator to prepare them if available. If a run has already started, mark it exploratory, keep the original conditions and record unavailable measures as NA. Never reconstruct attention from gaps in a chat.
- Pin one product SHA per pair (initial baseline 3fb3bba6), and one **assistance** build of Anvil for all six runs. Log its SHA, configuration and store starting state. Separate product builds and test data from this installation. Record Claude Code version, model and effort, role overrides, plugins, enabled tools, cache warmth, machine, concurrency and any throttling. Use the same primary model, machine and comparable build caches. Record unavoidable differences.
- Set an equal time budget and retry policy for both arms before starting. Include retries and failed attempts. At cutoff retain the partial result and mark unfinished. No extending only the promising run.
- E-1 starts Anvil first, E-2 Engineer first. Start E-3 together, log contention and any queue for the pilot. Flip a separate coin per pair for review order. Keep both drafts out of detailed pilot review until both arms stop. Freeze their heads before judging. Avoid merging until both results for that pair are recorded.
- **The pilot's existing knowledge is legitimate in both arms.** Prompt, explain architecture and point to files as in everyday work. No artificial amnesia or message quota. Only knowledge acquired from the other run is off limits. Log leaks, previous exposure to solutions and their likely effect. Send newly needed product clarifications verbatim to both and record timing. Do not copy implementation hints, paths learned during the first run, diffs, transcripts or feedback across arms. Keep independent agents, context and histories.

## Setup in practice

- **Assistance build**: `cargo install --path crates/cli --root ~/.anvil-exp` at the pair's product SHA, used by the Anvil arm as `~/.anvil-exp/bin/anvil` (MCP and CLI); its SHA goes in each run record. Product builds stay in each arm's own `target/`.
- **Engineer clone**: setup changes never enter Git history: `git sparse-checkout` hides `.ctdd/` and `.claude/`, and `git update-index --skip-worktree AGENTS.md` before `AGENTS.engineer.md` is copied over it.
- **Private material**: `~/Perso/exp-private/<story>/` (outside both working directories and the Anvil store): private checks, faults, questions, run records, raw logs, hashes.
- **Pilot clock**: the timer page `Anvil · Temps pilote` (activities, markers, unexpected returns), exported to CSV into the private folder after every session.
- **Main during a pair**: no merge until the pair's results are recorded; a failure the story fixes stays on `main` meanwhile.

## Conditions

Use exp/<story>-anvil and exp/<story>-engineer. Keep laws/ and all product sources in both. Reproduce the baseline behavior and smoke checks before starting. If setup alone changes the behavior, resolve or report it before comparing.

**Anvil.** Fresh worktree, repository AGENTS.md, applicable C-TDD cycle, role split, skills, store, MCP and kg/code/law/diff tools. Pilot arbitrates. Record actual tools used, including unsuccessful calls, what changed as a result and a transcript reference. Do not require gratuitous calls.

**Engineer.** Fresh clone outside the project, fresh Claude Code session driven by the same pilot. Use [AGENTS.engineer.md](AGENTS.engineer.md) as AGENTS.md. Keep global personal instructions and everyday plugins. Exclude project memory, .ctdd/, .claude/, Anvil store, skills and MCP. Start with --disable-slash-commands and --strict-mcp-config, verify effective tools and record exceptions. Allow ordinary search, editor, Git and tests. Building and running Anvil as the product under test is allowed, including observing the changed command. Using it to navigate, plan, recall or review is excluded. No mandated cycle, role split or tests-first order.

Keep preparation changes local and separate. Record a setup inventory. Stage only intended deliverables by explicit paths. Verify the proposed merge diff against the common SHA excludes setup deletions, instruction replacements, timing logs and private checks. Reapply the product patch to a clean copy of the common SHA and run the same evaluation checks there. Retain method artifacts separately for cost and usefulness, including any required in the eventual PR.

## Timing and evidence

Use one pilot attention clock across all arms. Log timestamp with timezone, story, arm, activity and optional note at every transition. A new activity ends the previous one. Stop on any switch away, including breaks and unrelated work. If switching directly between arms, stop one and start the other at the same instant. Record omissions and corrections explicitly. Keep raw logs private.

| Event or interval | Operational definition |
|---|---|
| Setup | Separate common research overhead (judge preparation, scoring, timing, quizzes) from necessary arm-specific setup. Record one-time install separately from recurring work. |
| Active pilot | Sum non-overlapping recurring setup, framing/prompts, steering/permissions, fixes, review and necessary rework through the pilot's verdict. Include reading, thinking and typing. Exclude passive waits and research-only work. |
| Waiting pilot | Time the pilot actually waits for this run with no other activity. If doing other work, stop waiting. Never add waits to active time. |
| Agent blocked | From an explicit blocking request until reply or cancellation, from transcripts. Union overlapping intervals within the arm. Do not count ordinary messages or sum this with pilot time. |
| Interruptions | Count unplanned returns prompted by a request after leaving the story. Record a marker on return. Count planned returns and total pilot messages separately. |
| Delivery | First pilot message to first ready PR with stated checks, or cutoff. Record both wall time and any external outage. Separately log time to final verdict and all rework. |
| Agent navigation | From first message to first correct location, first correct impact identification and first useful product/test edit, separately. Count calls up to each. Require explicit transcript evidence verified against the solution. A coincidental search hit or story edit does not count. Missing evidence is NA. |
| Pilot navigation | Within review, mark when the pilot can name the relevant location and affected behavior. Verify against the diff. Record prior familiarity and reopened files. This is a subset of review. |
| Autonomy | Union of observed intervals of productive agent work without active pilot involvement. Exclude idle/blocked time. NA if activity boundaries are unavailable. |
| Usage | Aggregate unique requests across parent and child sessions by model, including input, output, cache reads and writes. Record estimated price basis or NA. Keep judging costs separate. |

**Example.** 09:00 framing, 09:03 away, 09:12 unexpected return to steer, 09:14 waiting, 09:16 away, 09:30 review, 09:32 location identified, 09:36 stop. Active = 3 + 2 + 6 = 11 min. Waiting = 2 min. Review = 6 min including 2 min locating. One interruption. A request at 09:08 answered at 09:14 adds 6 min of agent blocking on its own timeline.

## Evaluation frozen before launch

1. **Validity gate.** Check each AC independently on the frozen head. Require common local checks (fmt, clippy with warnings denied, nextest on touched crates with all features, applicable doctests/UI tests), private regressions and no weakened checks. Record baseline failures separately. A broken, unfinished or unverified submission cannot win on speed. Preserve the first result before any repair. Record repair cost and retest.
2. **Blind review.** Randomize A/B independently from order. Give a fresh judge the same brief, base source, sanitized code/test patches and normalized check evidence. Strip identifying metadata and method-only files without altering product code. No branch names, PR narratives or timing. Score independently before comparing. For each category award full credit minus evidenced deductions (minor 1, material 5, major 10, floor zero). Cite file/line or reproducer and impact for each, no double deduction. Lock scores, then ask for arm guesses and confidence before revealing identities.
3. **Common challenges.** Apply identical precommitted behavioral faults to equivalent locations in clean evaluation copies. Count a kill only for the expected behavioral failure. Separate compilation failures, timeouts, equivalent and inapplicable cases. Also run cargo mutants on touched production files in both arms for this study only. Report killed, survived and exclusions with denominators. Different diffs generate different mutants.
4. **Pilot review.** Use each arm's normal review tools, record active minutes and reopened sources. List decisions, actor, rationale, evidence and whether the pilot had to reconstruct it. Keep the second review flagged for familiarity.
5. **Understanding (ownership at review).** The pilot no longer writes code: ownership is judged where the pilot works, at review. (a) Immediately after each review, without notes or tools, prewritten questions about location, behavior, rationale, alternative and regression test; a fresh evaluator scores each 0 wrong/absent, 1 partial, 2 correct with evidence from the code or recorded reasoning. Questions and scoring target behaviour, decisions and impact, not language detail: the pilot does not master Rust (a condition of the study, equal in both arms), so naming the exact files or functions is not required for full credit when the behaviour and its location in the architecture are right. (b) Review catch: the defects found by the validity gate and the blind judge are matched against the pilot's review comments; report caught / found, by severity. No delayed probe and no matched change (pilot decision, 2026-12-13: mastery comes from practice, and practice is steering agents and reviewing).
6. **Decision.** Report validity first, then paired active minutes, quality and understanding at review side by side. Record trade-offs explicitly. If both valid, prefer higher blind quality for merge, then smaller production diff (added + deleted lines, excluding generated files), then pilot decision with reason. If neither valid, merge neither. Follow normal PR review. A merge winner does not establish a workflow winner.

| Blind rubric | Maximum |
|---|---:|
| Functional correctness and edge cases | 30 |
| Test relevance and fault detection | 25 |
| Simplicity and maintainability | 15 |
| Architectural fit and reuse | 15 |
| Robustness and errors | 10 |
| Scope discipline | 5 |

## Common briefs

### E-1 — Make law verify meaningful (bug, S)

At the reported baseline the six agents laws give VACUOUS 0 of 10. Capture actual output before starting.

- AC-1: anvil law verify exits 0 on the candidate. Keep all six rules and existing minimums (10 each), tagged checks and Full rigor.
- AC-2: exercise each law with generated cases. Show traceable activations from real behavior, including distinct relevant inputs or states. Repeating an identical observation or writing synthetic hits is insufficient. Demonstrate one behavior-breaking change per law and its detection.
- AC-3: an unexercised law still reports blocking VACUOUS. A below-threshold control also blocks. The evaluator separately prepares six private faults, one per law, before either run.

### E-2 — Structured and ranked code symbol (tool, S/M)

The action already exposes matches with id, kind, file and line and an empty list for unknown names (crates/cli/src/wiring/code.rs:193–211 and code_tests.rs:269–292). Record existing CLI JSON/text behavior. Preserve existing fields and consumers.

- AC-1: expose JSON matches with explicit name, enclosing module, kind, file, one-based line and definition/reference distinction. Include resolvable references to matched definitions. Specify the root module and unresolved-reference convention in the shared fixture.
- AC-2: exact names before partial, then definitions before references, then path, line and stable identifier. Repeat queries give the same order.
- AC-3: readable text lists the same matches in the same order. Freeze a small fixture before launch. For query parse, include a parse definition in b.rs, a reference in a.rs and a parse_more definition in a.rs. Expect those three in that order. Include same-name definitions in different modules.
- AC-4: no match returns an empty list and exit 0. Verify both CLI modes.

### E-3 — Select tests reached by a diff (feature, M)

Record full-suite time on the same machine and cache state. Before starting, freeze two real reproductions with named runtime test failures, at least one additional hidden case, and three ordinary localized changes with known reachable tests. Supply both public reproductions to both arms. Save base/head SHAs, commands, observed failure IDs, suite sizes and expected scope. If unavailable, postpone E-3.

- AC-1: given a Git range, list tests reached through TestedBy links and callers. Include indirect coverage.
- AC-2: for a file with unknown coverage or a changed Cargo.toml, fall back to the affected crate, or workspace if ownership is ambiguous. Never silently run nothing.
- AC-3: produce a usable nextest filter. Verify actual selected IDs and execution.
- AC-4: include every observed failing test on public and private runtime regressions. Treat the pre-#473 missing triage::confined build failure separately. Require a build check that surfaces it even without runnable tests. An empty failure set is no evidence of recall.
- AC-5: on at least two of the three localized changes select a strict subset of the full suite while retaining known affected tests. Report selected/total, graph and selection overhead, execution and total elapsed vs full run on comparable caches. A universal all-tests filter fails.

## One record per run

Copy this sheet privately before each run. Keep both arms' files out of the other context. Publish only redacted results after the pair is locked. Use NA with a reason for missing data.

- Story, arm, order, review order, protocol/product/tool SHAs, prompt and fixture hashes, conditions, budgets, setup inventory:
- First message, ready/cutoff, final verdict, active minutes by activity, waits, agent blocked, autonomy, interruptions, messages:
- Agent location / impact / useful edit (times, calls and evidence), pilot location, review minutes and files reopened:
- Decisions and rationale, actor, where recorded, components used and concrete effect:
- AC and check results, hidden cases, blind breakdown and deductions, judge guess, faults killed/eligible, mutants, exclusions, rework:
- Immediate /10, review catch (caught / found by severity), exposure and deviations:
- Usage by model, cost basis, research overhead and raw log references:

| Story | Arm | Valid | Active min | Wall min | Interruptions | Review min | Quality /100 | Now /10 | Review catch | Cost |
|---|---|---|---|---|---|---|---|---|---|---|---|
| E-1 | Anvil | | | | | | | | | |
| E-1 | Engineer | | | | | | | | | |
| E-2 | Anvil | | | | | | | | | |
| E-2 | Engineer | | | | | | | | | |
| E-3 | Anvil | | | | | | | | | |
| E-3 | Engineer | | | | | | | | | |

For each pair report Anvil minus Engineer, missingness, contamination and one concrete event explaining the difference. State separately whether attention fell, quality held and understanding held. If they disagree, report a trade-off. Do not pool the three tasks into a causal claim.
