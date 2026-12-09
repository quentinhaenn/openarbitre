# ST-145: architecture

| From | To |
|---|---|
| `plan/src/lib.rs:949-954` `capacity.show` with `vec![]` input | `vec![dayplan::environment_prop()]`; `dayplan.rs:250-263` output without the `environment` prop |
| `plan/src/lib.rs:1060-1069` one decoder for every settings record | decoder chosen by record id (`capacity-personal`) |
| `inbox/src/lib.rs:529-585` `accept` | adds the `status` change from `proposal_to` before `clear_proposal` |
| `cli/tests/serve.rs` | two real-catalogue cases through `routes::handle` and the gate |

Crates: plan, inbox, cli (tests). No new type.
