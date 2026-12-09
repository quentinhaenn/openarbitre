# ST-146: architecture

| From | To |
|---|---|
| `arbitre_environment.rs:487-492` show arm returns | mirrors after `bind_done`, like `connection` (`:364-369`) |
| `plan/src/draw.rs:125-160` `draw_day`, `DrawItem` | `DrawItem.environment: Option<String>` (filled in `calendarsync::run` from `envs` before `draw_days`); daily key `<date>/daily/<env>` |
| `plan/src/calendarsync.rs:140-160` | resolves the environment before drawing, passes it in the inputs |
| `plan/src/reconcile.rs:42-47` | key type `(Option<&str>, &str)` for groups and `wanted` |
| `cli/src/wiring/calendar.rs:92-112` `own_blocks`, `owner` map | key `(account, id)` |

Crates: plan, cli. `reconcile` stays pure.
