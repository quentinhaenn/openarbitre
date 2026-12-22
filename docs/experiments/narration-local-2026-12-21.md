# Local narration experiment, 2026-12-21 (Qwen3 4B and 8B over the deterministic report)

Question (doctrine, `docs/decisions/proportional-compute.md`): the minimum generative intelligence needed for a useful narration once the information is prepared upstream. Pilot-authorised, local only, outside the protected corpus. Scripts: `scripts/narration-experiment/local/`. Side-by-side reading page for the pilot: `narration-local-2026-12-21.html` (Haiku, 4B, 8B per PR and variant, narrations as generated); it is in French on purpose (the pilot's reading page).

## Method

- **Models**: `qwen3:4b-q4_K_M` and `qwen3:8b-q4_K_M`, the only two pulled; `ollama show` confirms Q4_K_M for both (4.0B and 8B parameters, context 40 960). Ollama 0.40.24, installed by the pilot. `think: false`, temperature 0.3, seed 1, JSON-schema constrained output.
- **Server**: started by `run.py` in the foreground of the script, `127.0.0.1:11434`, `OLLAMA_NO_CLOUD=1`, `OLLAMA_NUM_PARALLEL=1`, `OLLAMA_MAX_LOADED_MODELS=1`; stopped by pid after each block; model unloaded after each trial. No service, nothing at login, no sudo, no brew, no remote call (this covers the model runs; `compact.py` uses `gh` read-only). After the last block: no ollama or llama-server process. Nothing of the pilot's applications was closed by any script.
- **Gate before each model block**: memory pressure level 1 held for 600 s (polled every 60 s) and at most 10 `claude` processes (`pgrep -x claude | wc -l`), cargo/rustc idle before each trial; the generation is aborted at level 2 or worse or if swap grows by 1 GiB. Swap stays allocated on macOS: recorded, not gated.
- **Variants**:
  - **A**: the Haiku input, rebuilt by `build_input.py` on the same heads as #559: 76 691, 45 863 and 11 941 bytes, matching the 76.7, 45.9 and 11.9 kB recorded (no hash was recorded, byte-identity is not provable). Original prompt, schema and `verify.py`.
  - **B** (`compact.py`): the report cut into units (modules created, config, public-API change per file, removed test, changed law, impact per file). The model sees `ref | kind | subject` only: no counters, states, residues, ids or evidence. 1.2 to 4.2 kB.
  - **C**: B plus human context, each block with a source id: PR title and body in full, non-merge commit headlines, the story's `Need` (and the criteria for ST-215), up to six contract rows matched by keyword, and the definition of the biggest impact symbol (10 lines). 5.1 to 12 kB, nothing truncated.
- **Division of labour, by construction** (`render.py`): code writes the counters, coverage, residues (explained and unexplained blocks), limits, unreadable files, declared-rationale state, evidence ids and per-unit facts (adds/removes/changes, callers, tests). The model writes a summary, one sentence per unit, up to three typed interpretations (`hypothese`, `risque`, `question`) and, in C, `purpose` sentences each tied to a context id. Refs and sources are JSON-schema enums of existing ids: an invented ref cannot be generated. A model sentence with a digit (C: not in the context), a number word, a state word (explained, covered, verified...), a path not in the input or a file name belonging to another unit is dropped and counted, never edited; a unit without sentence is still rendered with its code facts.
- **Gate versions.** The first gate let three things through, found by hand: a counter spelled as a word (4B C #549: "Cinq modules", there are eight), file names attributed to the wrong unit (4B B #505: "agents.rs" for `wake.rs`, the same attribution defect as Haiku), and it dropped valid sentences because of a full stop glued to a path. The final gate (number words, file names checked per unit, trailing punctuation) was applied to the stored outputs afterwards; all variant B and C texts below and in the page are rendered with it. The raw model outputs are committed (see Artefacts); the rendering is reproducible from them.
- **No truncation, no silent loss.** `num_ctx` set per input (estimate at 2.2 bytes per token, plus `num_predict`, rounded up to 1024; never above 40 960). The estimate was high by 1.4 to 2.8 times (actual 3.1 to 3.8 bytes per token); the server log reports `truncated = 0` for every request. One output was cut by its own `num_predict` (4B C #505, below).

## Results under everyday load (4B, B and C)

The pilot's normal conditions, about 5 to 6 `claude` processes at the start, load average 15 to 18 when the trial aborted, 7.2 GB of 8 GB swap in use, cargo seen running during trials. Pressure stayed at level 1 for all trials except one.

| Model | Variant, PR | Start: level / swap MB / claude procs | Prompt tokens | Output tokens | Wall cold / warm s | tok/s | RSS peak MB | `ollama ps` size | Peak level / swap MB |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 4b | B 505 | 1 / 7155.56 / 5 | 1199 (est 2468) | 1351 | 23.37 / 24.51 | 64.45 | 3305 | 3.3 GB | 1 / 7156 |
| 4b | B 539 | 1 / 7163.56 / 5 | 399 (est 1096) | 243 | 6.2 / 4.31 | 68.78 | 3219 | 3.3 GB | 1 / 7164 |
| 4b | B 549 | 1 / 7163.56 / 5 | 688 (est 1581) | 614 | 10.87 / 11.12 | 67.46 | 3304 | 3.3 GB | 1 / 7164 |
| 4b | C 505 | 1 / 7155.56 / 5 | 4001 (est 6920) | 1800 | 43.04 / aborted 7.97 | 51.21 | 4048 | 4.1 GB | 1 / 7156 |
| 4b | C 539 | 1 / 7155.56 / 5 | 1979 (est 3881) | 481 | 11.25 / 10.86 | 63.59 | 3609 | 3.7 GB | 1 / 7156 |
| 4b | C 549 | 1 / 7155.56 / 5 | 2624 (est 4833) | 837 | 18.64 / 16.78 | 60.91 | 3753 | 3.8 GB | 1 / 7156 |

4B C #505 warm was **aborted at pressure level 2** (cargo and load 18 at that moment): the guard worked, the model unloaded, the series waited for level 1 again.

## Results on the lightened machine (4B and 8B)

After the pilot freed memory: level 1 held 10 minutes, 2 to 3 `claude` processes, swap 1.8 GB of 3 GB, load 2 to 8. Cold = after an unload; warm = the same call with another first system line (so the prefix cache cannot hide the prefill).

| Model | Variant, PR | Start: level / swap MB / claude procs | Prompt tokens | Output tokens | Wall cold / warm s | tok/s | RSS peak MB | `ollama ps` size | Peak level / swap MB |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 4b | A 539 | 1 / 1767.56 / 3 | 4282 (est 6329) | 368 | 15.78 / 25.73 | 57.27 | 4009 | 4.1 GB | 1 / 1768 |
| 4b | A 549 | 1 / 1767.56 / 3 | 15525 (est 21749) | 505 | 54.95 / 94.68 | 40.5 | 6258 | 6.4 GB | 1 / 1768 |
| 4b | B 505 | 1 / 1831.56 / 2 | 1199 (est 2468) | 1351 | 23.25 / 24.76 | 64.77 | 3305 | 3.3 GB | 1 / 1832 |
| 4b | B 539 | 1 / 1847.56 / 2 | 399 (est 1096) | 243 | 6.11 / 4.52 | 66.31 | 3260 | 3.3 GB | 1 / 1848 |
| 4b | B 549 | 1 / 1831.56 / 2 | 688 (est 1581) | 614 | 12.03 / 10.97 | 66.91 | 3266 | 3.3 GB | 1 / 1832 |
| 4b | C 505 | 1 / 1831.56 / 2 | 4001 (est 6920) | 1800 | 40.64 / 40.72 | 54.57 | 4051 | 4.1 GB | 1 / 1832 |
| 4b | C 539 | 1 / 1831.56 / 2 | 1979 (est 3881) | 481 | 11.24 / 10.78 | 63.69 | 3609 | 3.7 GB | 1 / 1832 |
| 4b | C 549 | 1 / 1831.56 / 2 | 2624 (est 4833) | 837 | 18.48 / 16.58 | 61.33 | 3755 | 3.8 GB | 1 / 1832 |
| 8b | A 539 | 1 / 1767.56 / 2 | 4282 (est 6329) | 466 | 29.39 / 24.61 | 37.27 | 6451 | 5.9 GB | 1 / 1768 |
| 8b | A 549 | 1 / 1767.56 / 3 | 15525 (est 21749) | 596 | 88.84 / aborted 70.08 | 27.57 | 8702 | 8.2 GB | 1 / 1768 |
| 8b | B 505 | 1 / 1807.56 / 2 | 1199 (est 2468) | 1179 | 33.14 / 33.18 | 40.71 | 5795 | 5.1 GB | 1 / 1808 |
| 8b | B 539 | 1 / 1807.56 / 2 | 399 (est 1096) | 190 | 9.5 / 5.81 | 41.81 | 5716 | 5.1 GB | 1 / 1808 |
| 8b | B 549 | 1 / 1807.56 / 2 | 688 (est 1581) | 663 | 18.67 / 18.08 | 41.64 | 5786 | 5.1 GB | 1 / 1808 |
| 8b | C 505 | 1 / 1767.56 / 3 | 4001 (est 6920) | 1582 | 60.57 / 62.3 | 33.96 | 6539 | 5.9 GB | 1 / 1768 |
| 8b | C 539 | 1 / 1807.56 / 2 | 1979 (est 3881) | 460 | 18.31 / 16.88 | 38.77 | 6105 | 5.5 GB | 1 / 1808 |
| 8b | C 549 | 1 / 1767.56 / 3 | 2624 (est 4833) | 817 | 31.82 / 28.53 | 36.61 | 6227 | 5.6 GB | 1 / 1768 |

Readings:
- **Memory**: 4B 3.3 GB at 4k context, 4.1 GB at 9k, 6.4 GB at 24k; 8B 5.1 GB at 4k, 5.9 GB at 9k, 8.2 GB at 24k. The KV cache is 144 KiB per token (computed), 3.4 GiB at 24 576 and 0.6 GiB at 4096; the measured sizes agree. Pressure stayed at level 1 in all lightened trials except 8B A #549 warm (aborted at level 2, partial output kept as a limit, no retry).
- **Speed**: 4B 55 to 68 tok/s on B and C, 8B 34 to 42 tok/s; cold and warm differ little once loaded (load time 0.5 to 3.8 s, files in cache). A narration of #505 (the largest) takes 23 s (4B, B), 33 s (8B, B), 61 s (8B, C). Haiku (#559): 15 to 20 s with thinking.
- **Input size**: B is 1.1k to 2.5k estimated tokens (399 to 1 199 actual), C 2.0k to 4.0k, A 4.3k (#539) and 15.5k (#549). Prefill is cheap; generation dominates.
- **Not executable**: A on #505 (about 36k tokens, 38 912 context, 11 to 12 GB for the 8B) was not run on either model: it does not fit reasonably next to the pilot's daily environment. A on #549 and #539 ran on both.
- **Impact on other work**: load average 2 to 8 during trials, the machine's own state decided the gate, not the model. Not measured: the latency of the other sessions, so the effect on other work is unknown beyond the guards.

## Judgement against the sources (by hand)

One line per trial; the narrations are in the page. Summary of the pattern:

- **B is readable and faithful but almost empty.** The model sentences repeat the unit label ("a public API was modified in file X"); everything useful (counts, states, residues, limits, ids) is printed by code. No reason, purpose or effect is invented, but a non-specialist learns nothing about *why*. The economic gain is large (1.2 to 4.2 kB instead of 12 to 77 kB, 6 to 33 s on 4B and 8B) and the marginal value of the generation is small: the code-rendered page is already the narration.
- **C is where the model earns its keep, and where it can be wrong.** 8B C #539 gives the exact purpose and the exact risk from the PR; 8B C #549 gives the aim, the proposed-contract status and the impact rule. 8B C #505 inverts the story ("decisions no longer carry a revision", "sessions now keyed by (phase, round)": both are the state *before* the PR) and mistranslates "bound transitions". 4B C #539 has the right content in damaged French; 4B C #549 is vague; 4B C #505 is cut at its token cap (unusable, limit recorded).
- **A (Haiku input) does not suit small models.** 4B A #549 answers in English and enumerates modules; 4B A #539 turns "untouched callers" into "unused callers" (factual error); 8B A #539 ignores the tag format (verifier: 10 of 10 rejected); 8B A #549 is the only acceptable one (3 of 10 rejected).
- **Errors by class**, under the final gate: attribution (wrong file for a unit, found in 4B B #505, now blocked), inversion of before and after in context (8B C #505, not blockable by construction), garbled French (4B C), generic filler (B, both), format non-compliance (A).
- **Understandable by a non-specialist?** Only C purpose lines say what the change is for; B and A say what was touched. The doctrine's "small model explains a computed result" holds for restating and qualifying; it does not hold for reading intent out of a rich context without a check.

## Haiku comparison (from #559, no new remote call)

Haiku followed the tag and citation format 59 times of 59 (verifier: 0 rejected) with 3 factual defects (2 attribution errors, 1 distortion) and loose tags; local models, on the same input A, followed the format badly (4B 3 of 9 rejected on #539, 8B 10 of 10) and one degenerated. On B and C the format is enforced by construction, so the comparison there is on content only. Cost, three distinct things: **CLI-estimated** 0.004 to 0.010 USD per PR (`total_cost_usd`, per-PR values not recorded in #559); **subscription quota consumption**: not observable, not estimated; **theoretical API-equivalent**: unknown (no price source cited here). Local trials: no cost, 3.3 to 8.7 GB of memory, 20 to 95 s of GPU.

**Isolation gap of #559.** The inherited parent environment stays a recorded one-off exception and is **not generalised**; isolated authentication must be solved before any new remote trial. No remote trial was made or planned here.

## The 8B failure under extreme load (kept as a result, requalified)

The first 8B attempt (B #539, cold, 4096 context) took the machine to pressure level 4 within about 4 s of the load: Ollama RSS 5.3 GB, swap 4.6 to 6.2 GB then 7.3 of 8 GB, load average 5.8, with about 25 to 30 agent sessions plus Chrome, Slack and a VM running. The run aborted itself before the first token. This is **a test under exceptional load, not evidence that the 8B is incompatible with the pilot's daily use**: on the lightened machine the same model ran 16 trials at level 1 (one warm trial aborted at level 2). It does show the size of the margin: 5 to 6 GB for the 8B at small contexts is a real budget when the machine is saturated.

## Adoption criterion: coexisting with the daily environment

Being able to run next to the pilot's applications, without his closing anything, is an adoption criterion in its own right. Today: the guards (gate, abort at level 2, one generation, unload after each trial) make the run safe but not invisible; under everyday load the 4B ran 11 of 12 trials and was aborted once; the 8B was untested at everyday load apart from the extreme-load failure. Nothing in this experiment closes, pauses or throttles another application, and nothing should.

## Later

An **adaptive policy**: postpone non-urgent generations while local resources are insufficient (pressure, swap, `claude` processes, cargo), run the urgent ones on the smallest model that fits, and fall back to the code-rendered page (variant B without sentences) when nothing fits. **No implicit remote switch**: any remote call stays an explicit, per-use decision of the pilot. Not built here.

## Conclusion on the question

On these three PRs, **the code-rendered page (counters, states, residues, ids, limits) carries the information; a 4B or 8B model adds readable sentences but little meaning on B**. The minimum generative step that adds something is, **provisionally**, **C with the 8B** (see variant D below: structure fixes the #505 ambiguity without a model), restricted to purpose sentences tied to a context id, with a human or a rule checking the before/after of any "changed" claim; the 4B is fast (about 65 tok/s) but its French and its precision fall short of that role. Open: a check of purpose sentences against their cited block (not general semantic verification: one quoted span per sentence), and a retry with a larger output cap for the 4B C #505 case.

**Decision (pilot, 2026-12-22):** keep the deterministic rendering alone until B.2; local narration stays experimental and does not delay the return to work (product direction section 2).

**Architectural lesson.** Correct provenance of a sentence does not guarantee its semantic fidelity. Logical consequences, negations, conditions and business exceptions must not depend solely on a generative rephrasing. Observed case: #505 `b1`, where a correctly cited sentence inverted the consequence.

## Variant D: separated blocks with provenance (manual preparation), 2026-12-22

Why: on #505 the story's `Need` describes the state *before* the change and 8B C presented it as what the PR introduces: an ambiguity in the context preparation. D tests whether separating the blocks removes it. Protocol (product direction section 7): the 3 PRs, the two installed models, **one generation per model and PR (6 in all)**, no stabilisation wait, no cold/warm series, no repeat; guards unchanged (level 2 aborts, one generation at a time, unload after). No download, no remote call, nothing changed in production. The gate before the run was level 1 held and at most 10 `claude` processes (the 10-minute hold was dropped for D, as the pilot asked).

**Preparation is MANUAL, not automated.** `d_manual.py` holds hand-written elements, each with its block (before, target, justification, unknown) and its provenance (PR body section, story `Need`, spec row), copied or condensed from the cited sources; what no source states is absent. The observed facts (counters, blocks, units, residues, unreadable files) are still computed by the code from `diff.report`, as in B and C. Automating D (finding the before/after in a PR body or story) is real development and belongs to B.2; it was not attempted. The manual step is part of the cost of D and is not measured.

**Three renderings per PR, same structured data** (page: section "Variante D"):
- **Deterministic, no model**: French frame (headings, counters, per-unit facts) and the element texts **quoted as written, in English**, each with its source. No model call.
- **4B** and **8B**: the model rephrases each element and unit in plain French for a non-developer (prompt `prompt_d.txt`), refs constrained by schema enums, the same drop-not-edit gate. A dropped sentence falls back to the original quote.

Results (one run each; start state for all six: level 1, swap 1.7 GB of 3 GB, 3 `claude` processes, load 4 to 8, cargo seen running):

| Model | Variant, PR | Start: level / swap MB / claude procs | Prompt tokens | Output tokens | Wall s | tok/s | RSS peak MB | Peak level | Dropped |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 4b | D 505 | 1 / 1703.56 / 3 | 1729 | 837 | 17.33 | 65.53 | 3569 | 1 | 0 |
| 8b | D 505 | 1 / 1703.56 / 3 | 1729 | 1472 | 42.88 | 39.64 | 6099 | 1 | 4 |
| 4b | D 549 | 1 / 1703.56 / 3 | 1182 | 615 | 12.85 | 66.76 | 3425 | 1 | 2 |
| 8b | D 549 | 1 / 1703.56 / 3 | 1182 | 802 | 23.99 | 40.28 | 5951 | 1 | 2 |
| 4b | D 539 | 1 / 1703.56 / 3 | 938 | 498 | 11.47 | 60.74 | 3419 | 1 | 0 |
| 8b | D 539 | 1 / 1703.56 / 3 | 938 | 549 | 19.76 | 42.08 | 5889 | 1 | 0 |

**Fidelity** (by hand, against the sources):
- **8B**: no before/after inversion on any PR: the "before" block is stated as before and the target as target, including #505, which was the point. Defects remain: #505 `b1` inverts the *consequence* of the before state ("a validation ... is not applied if the record changed", the source says it **is** applied, which is the defect); #549 "callers" translated as "utilisateurs"; #539 "the pilot" rendered as "l'équipe qui gère le projet"; a nuance lost in `x2`; two summaries add a purpose no element states (#549). 6 sentences dropped by the gate (2 on #549, 4 on #505, quote shown instead); at least 3 are false positives, the French number word translating a number word of the quoted source ("twice", "two-step", "six analyzers"): the gate compares against the English text.
- **4B**: stays in **English** and copies the elements nearly word for word on #539 and #549 (no rephrasing, no plain-language gain); the #539 summary adds a judgement ("reduces risks"). On #505 it stops after 25 of 33 items: none of the 8 elements is rephrased (quote shown), and the summary invents a reason for the removed test ("no longer needed"). The case that mattered is not handled.

**Readability / understanding gained over the deterministic rendering.** The deterministic rendering already carries every element and its provenance, in the order before, target, justification, unknown; the ambiguity on #505 is gone *because of the structure*, with or without a model. What the model adds is (a) translation of the English sources into French and (b) some glosses (a daemon "must not be killed"). The 8B does (a) acceptably and (b) barely (the word "démon" stays unexplained); the 4B does neither. A non-developer reads the 8B rendering more easily than the English quotes, at the price of the defects above, which a reader cannot spot without the source. Given the elements are written in English only because the repository is, the same gain would come from writing them in French at the source, or from a deterministic translation of a closed vocabulary: not tested.

**Cost.** Six generations, no stabilisation: 4B 11 to 17 s, 3.4 to 3.6 GB RSS; 8B 20 to 43 s, 5.9 to 6.1 GB; prompts 938 to 1 729 tokens, outputs 498 to 837 (4B) and 549 to 1 472 (8B); pressure stayed at level 1; about 2 minutes of generation in all. The preparation by hand dominates the real cost.

**Reading.** D confirms that **structure beats model size** here: separating before, target, justification and unknowns fixes the #505 ambiguity at no generation cost. A model rephrase is a locale/readability layer, and only the 8B is usable for it, with a mandatory check of before/after and of consequence words ("applied", "not applied"), which the gate does not do. Provisional, like the rest: 3 PRs, one run, one reader, manual input.

## Limits

One run per case (seed 1, temperature 0.3), three PRs, one reader (judgement by hand, one pass). C #505 4B cut by its cap and not retried. The everyday-load series covers the 4B only. Warm and cold are close because the files are in the page cache; a truly cold disk read is not measured. The 8B A #549 warm trial was aborted at level 2. Variant A on #505 not executed. Variant D input was hand-written in `d_manual.py`; its effort is not measured and is a limit of the experiment; automating it is B.2 work. Server logs (`serve.log`, 0.1 to 0.4 MB each) and the full per-PR reports (up to 2 MB) are not committed; everything else is (see Artefacts).

## Reproduce

```text
python3 -I scripts/narration-experiment/local/run.py <inputs> <out> --dry-run   # everything but the model
python3 -I scripts/narration-experiment/local/run.py <inputs> <out>             # blocks 4B B,C; 8B B,C; 4B A; 8B A, with the gate
python3 -I scripts/narration-experiment/local/evaluate.py <inputs> <out> <page.html> <metrics.md> [judgments.json]
```

D: `d_manual.py` (manual elements), `run.py ... --d`, `evaluate_d.py`.

Inputs: `anvil diff report` on a scratch store, `build_input.py` (A), `compact.py` (B, C; C needs `gh pr view --json title,body,commits`, read only).

## Artefacts

All experiments are kept, failures included (aborts, cut outputs, the 8B failure under extreme load), under `docs/experiments/narration-local-2026-12-21/`: `inputs/` (variants A to D inputs), `out-everyday/` (4B under everyday load), `out-light/` (4B and 8B, lightened machine), `out-d/` (variant D), `out-early/` (first aborted attempt), `evaluation/` (metrics tables, judgments by hand). Each trial is one JSON file with the raw output, timings and guard readings. Not committed: server logs and the full per-PR reports (size); the reports are rebuilt by `build_input.py`.
