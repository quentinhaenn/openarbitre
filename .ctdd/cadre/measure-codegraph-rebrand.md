# Measure: planning the Anvil rebrand with and without the arbitre tools

2026-12-12, Sonnet 5.5, one run per arm, headless, same prompt, same working copy (658ad856), read-only. The tools arm was told to use `arbitre code` and `arbitre kg` first; the control arm not to use the CLI.

| | Control | With tools |
|---|---|---|
| Duration | 78 s | 79 s |
| Model calls / tool calls (refused) | 7 / 18 (1) | 8 / 31 (5) |
| Output tokens | 8 419 | 10 335 |
| Cache write | 79 053 | 100 070 |
| Cache read | 319 627 | 460 690 |
| Context, first to last call | 38k to 79k | 39k to 100k |
| Cost reported by the CLI | $0.43 | $0.55 |

**No gain measured. Not usable in a pitch.**

- The graph was barely used: `code symbol` only; `map`, `slice`, `impact`, `context-for` never. A rename is a text search task.
- `kg search` returned nothing for "rename" and "signing": the decisions are in the agent's memory files, not in the knowledge graph.
- The extra cost is not explained by the tools alone: their output was about 10 000 characters; the rest is larger text searches. One run per arm cannot separate that from noise.
- Both plans reached the same structure and the same main risks. The control arm did not find the session recap (it was stored outside the memory directory).

Earlier interactive run, not comparable (other harness state): 117 s, 11 calls, 12 036 output, 89 176 cache write, 835 290 cache read, context 51k to 108k.

## A fairer test

A change of a public signature used across crates, where `code impact` answers what text search cannot; at least three runs per arm; score the result (callers and tests missed) as well as the tokens.

## To run again

Pilot, 2026-12-12: the same kind of request (a global rebrand) after the project knowledge has been added to the knowledge graph.
