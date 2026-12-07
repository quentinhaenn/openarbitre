# ST-42b review (phase 8)

`reviewer` and `ponytail:ponytail-review` were invoked; they return instructions, applied here.

## reviewer

Verdict after fixes: approved.

| Rule | Status | Evidence |
|---|---|---|
| AC-1 withdraw refused, note unchanged | covered | `memory_launch.rs` `a_session_cannot_withdraw_a_note_of_another_project` |
| AC-2 restore refused, note stays withdrawn | covered | `a_session_cannot_restore_a_note_of_another_project` |
| AC-3 withdraw-edge refused, edge stays active | covered | `a_session_cannot_withdraw_an_edge_of_another_project` |
| AC-4 own project still works | covered | `a_session_still_withdraws_restores_and_retires_in_its_own_project` |
| AC-5 unbound callers unchanged | covered | `memory.rs` tests unchanged and green |
| AC-6 refusal as `read` | covered | same code `memory_not_found`, same message shape |

Wrong case tried: the check skipped for one action at a time (`name != ...`); exactly that action's test failed each time. A record that does not exist gives a bound session the same refusal, so ids of other projects are not probed.

Note kept: a named `--project` on these actions is checked by `project_of` (`memory_scope_forbidden`) though the actions do not declare it; harmless.

## ponytail-review

- `memory_launch.rs`: `let _ = linked_to;` and a search to find the linked note: deleted; the fixture returns the linked id.
- `ops::in_scope` takes a `bool` for edge: kept, two callers by name, one place (`yagni` to split).
net: -4 lines applied.

Mutation testing is suspended during sprint v4.1 (AGENTS.md); not run.
