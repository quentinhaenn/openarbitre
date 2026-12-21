# Local narration experiment, 2026-12-21 (Qwen3 8B over the deterministic report): stopped on memory pressure

**Status: no narration was produced.** The model loaded once, and loading it alone took the machine to memory-pressure level 4 (critical) within 4 s; the run aborted itself as designed and was stopped. The scripts, the nine inputs and the dry run are ready. The trials resume as soon as the machine can host a 5.6 GB model at normal pressure. Question under test (doctrine, `docs/decisions/proportional-compute.md`): the minimum generative intelligence needed for a useful narration once the information is prepared upstream.

## What was done

- **Model**: `qwen3:8b-q4_K_M`, the only model pulled. `ollama show`: quantization `Q4_K_M`, 4096 embedding length, thinking capable (disabled by `think: false`). Ollama 0.40.24, installed by the pilot.
- **Server**: `ollama serve` started by `run.py` in its own process group on `127.0.0.1:11434`, `OLLAMA_NO_CLOUD=1`, `OLLAMA_NUM_PARALLEL=1`, `OLLAMA_MAX_LOADED_MODELS=1`, `OLLAMA_KEEP_ALIVE=0`; stopped by pid at the end. After the stop: no `ollama` or `llama-server` process left. No brew service, no launchd, nothing at login. The pull and the one aborted trial are the only times it ran.
- **Variants** (`scripts/narration-experiment/local/`):
  - **A**: the Haiku input, rebuilt with `build_input.py` from `anvil diff report` (signed binary, scratch store, same heads as `narration-2026-12-21.md`). **Reproduced**: 76 691, 45 863 and 11 941 bytes, i.e. the 76.7, 45.9 and 11.9 kB recorded. The doc records no hash, so byte-identity is not provable. Original prompt and schema, three lists with `[fait]`/`[interprétation]` tags, `verify.py` unchanged.
  - **B** (`compact.py`): the report cut into units (modules created, one config, one public-API change per file, removed test, changed law, and one impact unit per file grouping its changed symbols). The model sees only `ref | kind | subject (| symbol names)`: no counters, states, residues, ids or evidence. 1.2 to 4.2 kB.
  - **C**: B plus human context, each block with a source id: PR title and body (full, 4000 characters cap, not reached), headlines of non-merge commits (cap 30, not reached), the story's `Need` (and the acceptance criteria for ST-215, which has no contract file), up to six rows of `docs/contract/ST-<n>.md` ranked by keyword match with the units, and two code excerpts of 10 lines (the definition of the biggest impact symbol, so strictly the signature). 5.1 to 12 kB.
- **Division of labour, by construction** (`render.py`): code renders the counters, the coverage (blocks explained or not, fragments cited), the residues, the limits, the unreadable files, the guarantee-like fields (declared rationale: `unknown`), the evidence ids and the per-unit facts (adds/removes/changes, callers, tests). The model writes only: a summary, one sentence per unit, up to three typed interpretations (`hypothese`, `risque`, `question`, refs restricted to existing units by a JSON-schema enum), and in C a `purpose` list whose `source` is an enum of the context ids. A model sentence that contains a digit (C: a digit not in the context), a state word (`expliqu`, `couvert`, `garanti`, `vérifi`, `testé`, `résidu`...) or a path not in the input is dropped and counted, never edited. Units the model skipped are still rendered, with their code facts and no sentence. `test_render.py` covers the gate. This replaces the free `[fait]` tag of A: a fact is whatever the code printed.
- **Guards in `run.py`**: `num_ctx` set per input (estimated tokens at 2.2 bytes per token, plus `num_predict`, rounded up to 1024, never above 40 960), `num_predict` explicit, an input that does not fit is recorded as a limit and never trimmed; the server log is grepped for truncation; `done_reason` and `prompt_eval_count` are kept; a sampler every 2 s of pressure level, swap, Ollama RSS, load and cargo; abort of the generation if the level reaches 2 or swap grows by 1 GiB; wait for idle cargo/rustc and pressure level 1 before each block, and stop the whole run after 30 minutes of abnormal pressure; cold = unload then call, warm = second call with a different first system line (so the prefix cache cannot hide the prefill).

## Planned contexts (dry run, nothing sent)

| Variant, PR | Input bytes | Estimated tokens (upper) | `num_ctx` | KV cache (f16) |
|---|---|---|---|---|
| B 539 / 549 / 505 | 1 535 / 2 506 / 4 234 | 1.1k / 1.6k / 2.5k | 4096 | 0.56 GiB |
| C 539 / 549 / 505 | 7 389 / 9 317 / 13 685 | 3.9k / 4.8k / 6.9k | 6144 / 7168 / 9216 | 0.84 / 0.98 / 1.27 GiB |
| A 539 / 549 / 505 | 13 374 / 47 296 / 78 124 | 6.3k / 21.7k / 35.8k | 9216 / 24576 / 38912 | 1.27 / 3.38 / 5.34 GiB |

KV cost is 144 KiB per token (36 layers, 8 KV heads, head dim 128, f16), computed, not measured. Every variant fits the model's 40 960 window; none is known not to fit. A on #505 would need about 5.6 GB (weights) plus 5.3 GB (KV) plus compute buffers, about 11 to 12 GB on a 24 GB machine.

## The one measured trial (B, #539, cold, `num_ctx` 4096): aborted

| Measure | Value |
|---|---|
| Machine | 24 GB, 12 cores; idle level before the start: 2 (warn) for more than 10 minutes, swap 4.6 of 6 GB, then level 1 for the start |
| `ollama ps` | 5.6 GB, 100% GPU, context 4096 |
| Ollama RSS peak | 5.3 GB |
| Pressure | level 4 (critical) after 2 samples (about 4 s); swap 4 616 to 6 237 MB, then 7.3 GB of 8 GB after the unload (macOS grew the swap file); free memory 25% at the end |
| Load average | 5.8; no cargo or rustc running; the other load was other sessions, Chrome, Slack and a VM |
| Outcome | generation aborted before any token (no latency, throughput or text); model unloaded, server stopped, pressure back to 1 at idle |

The cause is not the context size (4096 is the minimum) but the 5.6 GB of weights on a machine already swapping. The pilot's rule (stop at warn or worse, continue only when back to normal) was applied; a second attempt would repeat the swap-out of other sessions' memory, so it was not made.

## Haiku reference (from #559, no new remote call)

Per the #559 doc: CLI-estimated cost `total_cost_usd` 0.004 to 0.010 USD per PR (a local estimate, per-PR values not recorded in the doc); subscription quota consumption: not observable, not estimated; theoretical API-equivalent cost: unknown (no price source cited here). Tokens: 7 713 to 37 579 cache write, 4 139 to 4 785 output, of which 2 357 to 2 916 thinking; 15.3 to 19.6 s wall. The narrations and the hand-found defects are in `narration-2026-12-21.md`.

**Isolation gap of #559.** The child environment inherited from the parent remains a recorded one-off exception, not generalised. Isolated authentication (a token exported for the adapter) must be solved before any new remote trial; no remote trial is planned or made here.

## To resume

Free memory (close the heaviest applications or end idle sessions) until `sysctl kern.memorystatus_vm_pressure_level` is 1 with swap well under its cap, then:

```text
python3 -I scripts/narration-experiment/local/run.py <inputs> <out> --dry-run   # checks everything except the model
python3 -I scripts/narration-experiment/local/run.py <inputs> <out>             # B, C, A; cold then warm; stops the server at the end
```

Inputs are built by `anvil diff report` (scratch store) and `build_input.py` (A), `compact.py` (B, C; C needs `gh pr view --json title,body,commits` read-only). Order of the run: B, C, A, smallest first. Still to do after the run: the verdicts by hand (fidelity, errors, French, understandable by a non-specialist) and the side-by-side reading page for the pilot.
