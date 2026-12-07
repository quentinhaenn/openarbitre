# Arbitrations for Quentin: ST-76

Defaults below are taken and the work continues; a different answer is cheap to apply.

## A-1 : Where do budgets, caps and `check_command` live?
- **Question**: new optional settings need a stored field; a new field in a stored record may be a record-layout change, which is frozen.
- **Options**: (a) caps 3 and 2 as constants, budgets and check command as additive optional fields of `agents/settings/pilot`; (b) all constants, no budget setting.
- **Default**: (a). If the frozen-contract review says additive fields still need an amendment, fall back to (b) for budgets and open an amendment story. Possible frozen-contract touch.

## A-2 : Idempotence key of the launch
- **Question**: "one launch per (work item, phase, round, task)" needs the session record to carry phase and task; if it does not, adding them is a record change (frozen).
- **Options**: (a) derive from the session name (`<work item>-<phase>-<n>`, `valid_name`); (b) new fields on the session record.
- **Default**: (a). Possible frozen-contract touch only with (b).

## A-3 : Where does the token/turn usage of a phase come from?
- **Question**: the adapter exposes `ARBITRE_CLAUDE_BUDGET_USD` and a model read from transcripts; per-session token counts may not be readable.
- **Default**: budget in turns and, where the adapter can read it, tokens; unreadable = no alert (RG-76-8). The USD cap is untouched.

## A-4 : Where does the story size (S/M/L) come from?
- **Default**: the pilot states it when creating the work item; no size = Full.

## A-5 : Existing work items and phase names
- **Question**: ST-39 builtin names (`story, specs, plan, da, code, review`) become `sheet, da, skeleton, code, review`.
- **Default**: no migration, new work items only; a cycle set with `cycle-set` still wins.

## A-6 : Which phase does a failed precheck go back to?
- **Default**: one phase back (`da` to `sheet`, `review` to `code`), findings as the note of the history entry.

## A-7 : Skeleton in the light cycle
- **Default**: none, as in `light-cycle.md`; tests are written with the code.

## A-8 : A task the pilot wants to skip
- **Default**: the pilot marks it `done` through the existing reply/`resume` path; no new action.
