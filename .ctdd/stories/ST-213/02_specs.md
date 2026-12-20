# ST-213 — Specs (phase 2): wiring rules

Source of truth: [`ST-205/02_specs.md`](../ST-205/02_specs.md) (LW ids, fixtures, F-LAW, F-ATLAS) and `05_da_review.md` there. This file lists only what is **new or moved**; ST-205's LW-nn text is not copied.

## Rules moved from ST-205 (marked "moved to ST-213" there, ids unchanged, no renumbering)

| Rule | What | Task here |
|---|---|---|
| LW-90 [W] | `law.status` v2 facts, golden sample, v1 rows as point diagnostics (LW-12), draft facts only from the last check answer | T-1, T-2, T-3 |
| LW-91 [W] | `law.check`: exact keys, `worktree` omitted when absent, exact range on `link.grace_ends`, `end` present, `domain_unknown` and `worktree_unknown` read `unavailable`, answer without `explored` is `remainder` | T-1..T-3 |
| LW-92 [W] | `law.save` as served: `{repo, worktree, path, base, text}`, refusal ids checked against the engine's tests, unknown id shown verbatim, where `law_save_unbound` sits, which file `base` is compared with | T-5, T-6 |
| LW-93 [U/F] | `checkInput`, `saveInput` as cases, `ui-inputs.json` regenerated, validated by `ui_inputs_tests.rs`; no source before this story holds the literals `law.check` or `law.save` | T-2, T-5 |
| LW-94 [W] | S1 end to end with the pilot (steps 3, 7, V2, V3, V13, V14) | T-8 |

Stay in ST-205 and are **re-run here on the real samples**, not moved: LW-10 (placement on the S1 sample), LW-12, LW-34, LW-36, LW-80. LW-39's pure `canSave` bound stays in ST-205; only its **measured constant** `CHECK_URL_MAX` moves (new rule below).

## New rules

**LW-95 [U/W] Unknown outcome as a consumer of ST-214.** Until ST-214 is on `main`, `lawEnginePort.save` maps every `null` of `runInWindow` to the unknown-outcome path of LW-34/LW-35 (`Not confirmed`). Once ST-214 lands, the port reads its three outcomes: cancelled before send gives `Nothing was sent` (no unknown outcome), an explicit refusal gives the refusal's words, and a lost response after send gives `outcome-unknown`. In no case is anything sent again, no timer, no retry (LW-35). A [U] test per outcome on a literal wrapper answer; the switch is one adapter function, not a flag in the reducer.

**LW-96 [W] The check URL is measured.** T-1 measures the largest `law.check` GET the real server (`tiny_http`) and Chrome accept and records the number; `CHECK_URL_MAX` of ST-205 LW-39 is replaced by it (or, if A serves a POST, the port uses it and the bound is the body cap). A text over the bound is refused by `canSave`-style gating with its words, never sent and cut.

**LW-97 [W] Sources of the proposed text and the copy.** The answers to Q-7 (does a status or read take the copy) and Q-8 (where the proposed text of S1 step 3 comes from) are recorded in T-1. If Q-7 is "no", `reconcile` keeps reporting `unknown-source` for a copy draft (ST-205 LW-26) and the S1 demo reads the copy's file by the route A names; if the answer needs a change in a ST-205 model module, it is an amendment reported to the pilot (stop 3), not edited quietly.

## Trace

| Rule | RC / AC | Scenario | Layer | Task |
|---|---|---|---|---|
| LW-90..LW-93 | RC-L3, L12, A-C4, A-C5a, A-C5b, AC-11 | S1 steps 3, 7 | W, U/F | T-1..T-7 |
| LW-94 | AC-11 | S1 steps 3, 7, V2, V3, V13, V14 | W | T-8 |
| LW-95 | Am-6, ST-214 | V13 | U/W | T-6 |
| LW-96, LW-97 | I-13, I-4 | S1 step 3 | W | T-1, T-3 |
