# ST-255: full-scale reception of the autonomous cycle (2027-01-02)

One real extraction (the rules of the sealed run, from the wiring to `crates/ctdd`), done by Anvil on a test store with the released program of `main` at e81aeb83, no model pinned. The orchestrator played the pilot by delegation: none of the validations below is a personal validation of the pilot.

## What happened

| Time | Event | By |
|---|---|---|
| 16:39 | intention, delegation, budget | pilot's part |
| 16:47 | sheet handed over, validated at 16:48 after a full reading | session, then pilot's part |
| 16:55 | challenge: 7 amendments; validated | session, then the system |
| 17:06 | skeleton: 11 red tests, sealed; validated | session, then the system |
| 17:11 | code: all green, no test touched; validated | another session, then the system |
| 17:17 | review: no blocker | another session |
| 17:21 | sent back with a note: a hole in the tests | pilot's part |
| 17:28 to 17:35 | tests completed, code taken back by a fresh coder, second review | three new sessions, the system between them |
| 17:36 | validated, work item ended | pilot's part |

## Figures, against ST-248

ST-248 is the reference: a comparable extraction led by hand, one session per phase. Its times come from its commits.

| | ST-248 | ST-255 |
|---|---|---|
| Sheet to the end of the review | 3 h 21 | 38 min (57 min with the second round) |
| Copy and paste by the pilot | 4 | 0 |
| Transitions made by hand | all | none |
| Gestures on the pilot's side | not counted | 6: open, delegate, budget, sheet, return, end |
| Technical arbitration asked of the pilot | not counted | 0 |
| Sessions | not counted | 8, in 9 runs (one run for nothing, below) |
| Tokens | not recorded | 47.7 M read, of which 46.8 M cached; 463 k written |
| Spend shown by the tool | not recorded | 0 $ (subscription) |
| Work of the sessions | not recorded | 58 min |
| Errors, retries | not recorded | 0 run cut, 0 continuation; 77 calls denied to the sessions |
| Machine, first round | not recorded | load 2.8 on average, 6.9 at most; 2.7 GB at most for the sessions; 34 GB of free disk at least |

Tokens written per role (two rounds): skeleton 214 k, sheet 81 k, review 65 k, challenge 53 k, code 49 k.

## Quality

- Sealed tests: the coder changed two files, no test (`git diff --name-only 37bf4ce1 00489a80`).
- Eight wrong cases tried by the orchestrator on the delivered code: each one fails a test.
- Independent critical review (Opus): no blocker, no major. One hole in the tests that the Mistral review had missed: a package with a library and a program. Sent back through the product, and closed: without the rule, the new case is the only one that fails.
- Build folders of the eight copies: all given back by Anvil.

## What the trial found in Anvil

- A return with a note started a fresh session **and** woke the previous one: 5 min 40 and 46 k tokens for nothing. Its hand-over would have been refused. Fixed (`docs/contract/ST-252.md`, RG-252-11). The critical review of that fix found that a note was lost when the next session ended before it worked; fixed too.
- The budget of a work item, the limits of a run and those of the machine had no screen. Added to Settings > Agents and to the actions of a work item.

## Outside the trial, done by the orchestrator

Reading and validating the sheet, the critical review and its session, the wrong cases, the merge of the branch, the pull request, the full test pass and the deployment. Anvil does none of the last three.

## Limits

- One work item, one afternoon, a pure move of rules: it says nothing of a larger or vaguer story. ST-254 is the other measure: 148 min, a full round trip between code and tests, and four interventions of the orchestrator.
- The Mistral review missed the hole here, and a blocker in ST-254. A critical review by another model is still needed before a merge.
- The spend is what the tool reports; a subscription reports 0.
- A note is limited to 500 characters.

## Do it again

1. Settings > Agents: a model per tier (1 to 3), no pinned role. The model name decides the tool: a `mistral-` model runs in Vibe, a Claude model in Claude Code. Settings > Agents also holds the limits.
2. `anvil agents chantier open --chantier <name> --repo <path> --intention "$(cat intention.txt)"`. An intention says what is wanted, where, and what must not change.
3. In the interface, on the work item, More actions: Delegate, then the token budget.
4. Read and validate the sheet. Anvil does the rest until the end of the review.
5. `anvil agents chantier show --chantier <name>` says where it is and why it waits; `anvil agents chantier cost --chantier <name>` gives the figures; `anvil agents machine show` the room on the machine.
6. Read the review, then validate or send back with a note. The branch is the one of the last session that handed the code over.
