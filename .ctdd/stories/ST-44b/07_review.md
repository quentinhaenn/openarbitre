# ST-44b review (phase 8)

`reviewer` and `ponytail:ponytail-review` were invoked; they return instructions, applied here.

## reviewer

Verdict after fixes: approved.

| Rule | Status | Evidence |
|---|---|---|
| AC-1 show critical when unreadable | covered | `agents_reply.rs` `show_says_critical_when_the_critical_targets_are_unreadable` |
| AC-2 deposit critical when unreadable | covered | `agents_deposit.rs` `unreadable_critical_targets_make_every_deposit_critical` (preprod refused, production accepted) |
| AC-3 executor unchanged | covered | `agents_exec.rs` `unreadable_settings_count_as_critical` |
| AC-4 `agents.settings.get` | covered | `agents_pilot.rs` `settings_get_reads_the_list_and_refuses_an_unreadable_one`, flags asserted in the pilot-only test |
| AC-5 prefill, Save rule | covered | `settings.test.ts` |
| AC-6 window needed | by construction | pilot route (`gate::go`); the page reads on its own only while the window is open |

The gate takes `critical` from `show` (`gate.rs`), so AC-1 is its test; no gate change.

Wrong case tried: `Critical::is` read `is_some_and` instead of `is_none_or`: the deposit, show and executor tests each failed. `settings_get` with `unwrap_or_default`: its test failed. `readTargets` accepting a failed answer, `canSave` always true, a different join: each failed a `settings.test.ts` test.

Notes kept:
- `agents.settings.get` is flagged `mutating` only because core requires `pilot_only` to be mutating (RG-STA1-9.1); it writes nothing. Chosen over a plain read action, which would list the pilot's critical targets to sessions (CLI, MCP).
- A corrupted stored value can no longer be repaired from the page (read fails, Save off): the pilot repairs it with a store write. Asked back in the PR.
- A deposit with an unreadable setting needs production scope (everything is critical): fail closed.

## ponytail-review

- `Settings.tsx`: an `eslint-disable` comment with no eslint in the project: deleted.
- `Critical.is` re-run after `check` in the deposit duplicates the scope rule for a readable setting; kept: one reading, one predicate (`yagni` to split).
net: -1 line applied.

Mutation testing is suspended during sprint v4.1 (AGENTS.md); not run.

## Independent review

Fresh adversarial read of the diff (`reviewer` and `ponytail:ponytail-review` invoked, applied here). Verdict: merge after the fix below (made, pushed).

- Readers of `critical_targets`: deposit, `gesture show`, waiting list and executor all go through `critical_targets()` / `Critical`; the only other `Settings::from_text` uses are `settings_get` (refuses on unreadable) and the record-validity check (reports it). No `unwrap_or_default` reading left in `crates/cli` or `crates/agents`.
- Finding, fixed: the pilot gate (`serve/gate.rs`) read `critical` as `matches!(.., Some(Bool(true)))`, so a `show` card without the flag was not critical (fail open). Now critical unless the card says `false`; test `a_card_without_the_critical_flag_asks_the_proof` fails on the old code.
- Deposit refusal: same rule and same inputs (`g.target`, `d.command`) as `scope_rules`; only non-production scopes under an unreadable setting are refused, production passes. No legitimate flow broken: the pilot repairs the setting through Settings (`settings.set` does not read the old value).
- `agents.settings.get`: `pilot_only`, returns the list only to the pilot route, writes nothing; no leak found.
- UI: Save is off before a read and after a failed read (`read` stays null); no retry loop (effect keyed on `open`).
- Wrong cases tried, each caught: `Critical::is` unreadable treated as not critical (agents_reply, agents_deposit); production condition inverted in the deposit (agents_deposit); `settings_get` returning empty on unreadable (settings_get test). All reverted.
- Left open: a Settings page loaded before another writer changes the list can save over that change (single pilot, accepted). Mutation catch-up owed on these Full-zone files.
