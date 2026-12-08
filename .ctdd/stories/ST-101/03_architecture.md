# ST-101: architecture (short)

No new crate, no dependency. Modules depend on the foundation only: `arbitre-plan` stores a name (text) and reads nothing of the memory or the agents; the join item to project to environment is made in `crates/cli/src/wiring/`, which already sees all (as ST-95's join is in the UI and `calendar.rs` is the ST-15b wiring). ST-15b injects the same function as its resolver (its Q-6 default); ST-86 PR 3 reads `arbitre.item.project`.

| File | Change |
|---|---|
| `crates/plan/src/item.rs` | `Extension.project: Option<String>`, decode and `own_changes` (add-only field) |
| `crates/plan/src/lib.rs` | inputs `project`, `remove_project`; output field `project`; `project_invalid` check |
| `crates/cli/src/wiring/item_project.rs` (new) | pure resolver + the read action; one line in the wiring list |
| `crates/web/ui/src/{model,projects}.ts`, `screens/{Today,Project}.tsx` | select, row label, page form |
| `docs/contract/ST-101.md`, `docs/glossary.md` | contract text |

Decisions: (1) stored in the plan extension, not in `Item`: no frozen type moves, precedent exists; (2) agent items derive from the repository, so a repo moved between projects moves its requests with no write; (3) the environment is never stored, always read from the project; (4) an edit action rather than creation-only, because most items are born on Today with no context; (5) `Edge` not reused: it is `blocks`, work to work.
Ceiling (`ponytail:` in the resolver): the stored value is a name, so a project rename (none exists today) would orphan it; an id would replace it then.
