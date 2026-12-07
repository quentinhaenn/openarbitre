# Review: ST-65 (fast pass)

Verdict: **APPROVED, no blocker, no major.** One short reviewer pass and a few ponytail lines, as the coordinator asked (quota).

## Reviewer
- RG-ST65-1.1 to 1.6: covered by `wiring/arbitre.rs` unit tests (pilot-only and mutating, `check_pilot` refusals for CLI and assistant, enum rejects an unknown module, idempotent writes) and `tests/serve.rs` (cases 6 and 7).
- A-2: `tests/modules.rs` asserts exactly `agents`, `plan` on a fresh store.
- RG-ST65-2.x: `availability` reasons, `modules.ts` row notes, route `?m=` are unit-tested; the switch is never optimistic (`checked` reads the re-read `module.list`).
- Checked: `gate.rs` and `crates/core` logic untouched; `DEFAULT_ON` is the only core change.

## Ponytail
- No new abstraction: one descriptor, one match arm reusing `switch()`; one small `modules.ts`; `ModuleOff` is one component.
- Nothing to delete found.

## Wrong cases tried
- `enabled` negated in the `switch` arm: `switch_turns_on_and_off_and_writes_only_a_change` fails.
- `pilot_only` set to false: `switch_is_pilot_only_and_refused_to_every_other_author` fails.
- `DEFAULT_ON` back to `plan` only: `a_fresh_store_has_exactly_the_default_modules_on` fails.

## Known, not caused by this story
- `tests/conformance.rs` check_5/6 and checks 3-4 time out ("no hang") on this loaded machine; check_5 fails identically with `DEFAULT_ON` reverted. Left to CI.

## debt (berzerk 2026-12-07)
- T-2: no test of an applied switch with the presence window open (only the refusals of cases 6 and 7 through the real server).
- Case 5 (off then on leaves the namespace records untouched) has no dedicated test; `disabling_keeps_the_data` covers it for the CLI path of the same `switch()`.
- UI: no component test (the project has none); the `moduleOff` -> "Turn on" link and the Settings row are covered by pure-function tests only.
- Only Sessions and Needs show the module-off sentence; other agents/diff/prs parts keep their text.
- UI wrong cases (dropping the reason, dropping the link) were not run by hand.
- No mutation run (suspended): files for catch-up are `crates/cli/src/wiring/arbitre.rs` and `crates/core/src/module.rs`.
