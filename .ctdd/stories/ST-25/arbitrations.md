# Arbitrations for Quentin: ST-25

Defaults below are taken (recorded in `state.json` as "default (pending Quentin)") and the work continues; a different answer is cheap to apply unless noted. G-3 itself (the labelling) is your gesture, described in `04_plan.md`.

## A-1 : Size of the set
- **Question**: how many cases will you label.
- **Options**: (a) 40 cases (about 2 h, two sittings); (b) 30 (about 1 h 20, cut line); (c) 50 (about 2 h 30, the top of the plan's range).
- **Recommendation**: (a), with permission to stop at 30. Below 30 the per-category numbers stop meaning anything (R-12 of the v3 plan).

## A-2 : Whose pull requests
- **Question**: only this repository's agent-written PRs, or a mix with human-written PRs from public Rust repositories.
- **Options**: (a) 16 of this repository and 24 from tokio, ripgrep, regex, lemmy; (b) only this repository (the plan's "PR d'agents"); (c) only external.
- **Recommendation**: (a). This repository alone has no SQL migrations and one author's habits (the extractor would learn them); I found no outside agent-written PR worth labelling. Lemmy is the only one with migrations. Agent-written outside PRs are a follow-up.

## A-3 : Matching granularity
- **Question**: what counts as a hit.
- **Options**: (a) the pair (category, file); (b) pair plus overlapping lines; (c) decision to decision (one to one).
- **Recommendation**: (a). Cheapest for you (you list files, never lines) and independent of how many decisions each side writes. (b) when ST-26 shows files are too coarse (a big file with two unrelated changes).

## A-4 : Held-out split
- **Question**: keep 25 % of the cases unseen by the extractor's author until ST-26's final run.
- **Options**: (a) yes, `split = test` on 1 case in 4, chosen from the commit hash; (b) no split.
- **Recommendation**: (a). With 40 cases a tuned extractor scores well on cases it has seen. Costs you nothing: you label every case the same way.

## A-5 : Where the set lives
- **Question**: titles, links and commit hashes of third-party PRs, committed in this public repository.
- **Options**: (a) `eval/extractor/` in this repository (no third-party code, only references); (b) a separate private repository.
- **Recommendation**: (a). The set must run in anyone's checkout (open source; the harness is part of the claim "we measure the extractor"). A rewritten upstream history fails loudly.

## A-6 : Who writes the labels
- **Question**: from scratch by you, or an agent drafts and you correct.
- **Options**: (a) you, from scratch, with title, link and file list (about 2.5 min per case); (b) an agent drafts and you validate (about 1 min per case); (c) (a) now, and an agent's draft kept hidden as a second reader later.
- **Recommendation**: (a), (c) as follow-up 4 if you want an agreement figure. (b) is faster but the extractor of ST-26 is also agent-written: labels drafted by an agent would measure agent against agent, and anchor you.

## A-7 : Recall and precision targets
- **Question**: ST-26 must "reach objectives on the harness"; which numbers.
- **Options**: (a) decide when the first numbers exist (the harness has `--min-recall` and `--min-precision`, no defaults); (b) fix now (for instance 80 % recall, 70 % precision per measured category).
- **Recommendation**: (a): a target set before any measure is a guess. ST-26's cycle asks you once, with the numbers of the first extractor in front of you. Any number I put here would be invented.
