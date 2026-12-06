# Architectural framing: ST-39, End of work item (enforced cycle and cleanup)

Sources: `02_specs.md` (RG-ST39-*), frame `.ctdd/cadre/03_archi.md` (ports, simulators, pure rules plus thin wiring), plan v4.2 PL-16 (ST-52 reads the phase store), ST-38a `docs/decisions/ST-38a-launcher.md`, ST-37 `docs/decisions/ST-37-executor.md`, code at `ae8c29c`. Descriptive: the plan decides the how. Phase 3 applied by hand: the `architecte` skill returned instructions only.

## Codebase scope

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/agents` (`arbitre-agents`, deps: `arbitre-core`, `serde_json`) | pure rules and ports of sessions, gestures, pilot actions, executor | new pure files `chantier.rs` (phases, cycle, state machine, history, `ended`, gate predicate, codec) and `resource.rs` (markers, verdicts per kind, the `Kind` port, return planning, space); new `adapters/docker.rs` (port `Docker`, CLI adapter, simulator in the same file like `SimLauncher`); `refusal.rs` gets the new ids | extension (new files) |
| `crates/sources` `Git` | real `fingerprints`, worktrees; `is_ancestor`, `on_protected_branch`, `default_branch` answer "not implemented yet" | `is_ancestor` becomes `git merge-base --is-ancestor` (needed by RG-ST39-4.1 (c)); the other two stay stubs | modification (small) |
| `crates/core` | frozen contract: `Repo`, `Forge`, `SimRepo`, `SimForge`, `ItemOp`, `apply_items` | none. `Repo` has no "untracked", no force: untracked protection relies on `git worktree remove` without force | none |
| `crates/cli/src/wiring/agents.rs` | module `agents`: descriptors, dispatch, `Agents<R>` holds `repo` and the `Launcher` | `mod chantier` line, descriptors and dispatch of the new actions, `Agents` gains `forge` and `docker`; 961 lines already: nothing else is added to it | modification (small) |
| `crates/cli/src/wiring/agents_chantier.rs` (new child, `#[path]` like the others) | — | descriptors, load and store of chantier and cycle records, submit/decide/reopen/amend/cycle-set/review/abandon, `end`, `settle`, `resources`, the kinds `copy`, `session`, `compose` over a facts snapshot, the gate helper | creation |
| `crates/cli/src/wiring/agents_session.rs` | launch, list, stop, refresh | `reserve` (already under the lock) calls the chantier create-and-check before the cap; `Rec` gains `released`; `recs` skips released sessions in the cap count | modification (small) |
| `crates/cli/src/wiring/agents_pilot.rs` (`grant`), `agents_exec.rs` (`checks`) | go and take | one call of the gate helper in each, after the existing checks | modification (one call each) |
| `crates/cli/src/wiring/arbitre_pilot.rs` | foundation `item.done/reopen/choose`, guard of ST-42 for `mg-` items | `guard` also refuses ids starting `ph-` or `cl-` (`use_chantier_decide`) | modification (one condition) |
| `crates/cli/src/modules.rs` | `Agents::new(Git)` | `Agents::new(Git, Gh::new(..))` | modification (one line) |
| `crates/cli/src/serve/` | refresh loop | none (the end is started by an action, A-3) | none |

### Targeted tree
```
crates/agents/src/{chantier.rs, resource.rs, adapters/docker.rs}          new
crates/agents/src/{lib.rs, refusal.rs}                                     one line each
crates/agents/tests/{chantier.rs, resource.rs}                             new
crates/sources/src/git.rs                                                  is_ancestor
crates/sources/tests/git.rs                                                is_ancestor cases (real git, squash fixture)
crates/cli/src/wiring/agents_chantier.rs                                   new
crates/cli/src/wiring/{agents,agents_session,agents_pilot,agents_exec,arbitre_pilot}.rs   small edits
crates/cli/src/modules.rs                                                  one line
crates/cli/tests/agents_chantier.rs                                        new (store level, simulators)
docs/decisions/ST-39-chantier.md                                           the why (written with the code)
CONTRIBUTING.md                                                            glossary, error ids, actions
```

## Existing patterns to follow

| Pattern | Where | Follow? | Notes |
|---|---|---|---|
| Pure rules in `arbitre-agents`, wiring reads facts, sequences and writes | `pilot.rs` (`Facts`, `grant_checks`), `session.rs` | Yes | `chantier.rs` and `resource.rs` take plain values, no store |
| Field codecs: canonical JSON in a text field, empty = absent, unreadable = `Err` | `pilot.rs` (`Authorized`, `Extension::read`) | Yes | `Chantier::decode(get)` mirrors `Extension::read`; ST-52 reads through it |
| Ports in `LocalBoxFuture`, simulator beside the port | `launcher.rs` + `SimLauncher`, `Repo`/`Forge` in core | Yes | `Docker` port with `SimDocker`; kinds are polled once like `Repo` |
| One `apply_items` per write (records, items, edges atomically) | `agents.rs` `create`, `Plan` | Yes | every phase transition is one batch (record + decision item + withdrawals) |
| Launch lock around "read, check, record" | `agents_session.rs` `reserve` (`lock(data)`) | Yes | chantier creation, role check and `end` run under it |
| Proof of the caller by token, `caller()` / `proven()` | `agents_session.rs` | Yes | `submit` and `review` use it; no new identity mechanism |
| Reserved item ids closed by their module only | ST-42 `guard`, `use_memory_answer` | Yes | `ph-`, `cl-` ids |
| `pilot_only` actions, absent from sessions' catalogue | `arbitre_pilot.rs`, `agents_pilot.rs` | Yes | decide, reopen, amend, cycle-set, settle, abandon |
| Fake binary for adapter tests (`Gh::with_bin`) | `sources/tests/forge.rs` | Yes | `Docker::with_bin` |
| Error ids add-only, listed in CONTRIBUTING | `refusal.rs`, `CONTRIBUTING.md` | Yes | ids below |

## Interfaces to define

### New
```
// resource.rs
Kind (port; implemented in the wiring over a facts snapshot, and by a fake in tests):
    name() -> &'static str
    inventory(chantier) -> Result<Vec<Resource>, Unavailable>
    verdict(&Resource) -> Verdict            // facts read now; absent rule = Kept(NoRule)
    release(&Resource) -> Result<(), String> // idempotent: absent = Ok
Resource { kind, id, chantiers: Vec<String>, size: Option<u64> }
Verdict = Recoverable | Kept(Reason)
Reason = NotProven | Unreadable | Changes | GoAuthorized | GoRunning | SessionLive | Shared | NoRule
copy_verdict(CopyFacts) -> Verdict           // pure truth table (RG-ST39-4.1)
session_verdict(State, has_tool_ref) -> Verdict
shared(&Resource, ended: impl Fn(&str)->bool) -> bool
chantier_of_path(data, path) -> Option<&str> // the marker
// chantier.rs
Cycle, Phase, State, Event, Chantier  (+ encode/decode)
Chantier::{create, current, all_validated, launch_allowed, submit, validate, resume, reopen, amend, ended}
-> each transition returns the new Chantier and the history entry, or a typed refusal (id, field, reason)
gate(&Chantier) -> Result<(), Refusal>       // merge go (RG-ST39-2.2)
// adapters/docker.rs
Docker (port): projects() -> Result<Vec<Project{name}>, DockerError>; down(name) -> Result<(), DockerError>
```

### Existing, extended
- `Agents<R>`: gains `forge: Box<dyn Forge>` and `docker: Box<dyn Docker>`; `Agents::new(repo, forge)` (docker from `docker` on `PATH`). Existing tests that build `Agents` pass a `SimForge` and `SimDocker`.
- Session record: `released` field (empty or `1`); `copy_in_use` in `agents_session.rs` is reused by the copy verdict (same predicate: gesture active and holding `authorized` or `executing` for that copy).

## Store layout (the contract ST-52 reads, PL-16)

Records of module `agents` (namespace `agents/`, CONTRIBUTING adds them):

| Record | Id | Fields |
|---|---|---|
| `chantier` | the work item name | `repo`, `cycle_source` (`repo`, `default`, `builtin`), `phases` (canonical JSON list of `{name, roles[], pilot, state, round}`), `history` (list of `{at, kind, phase, by}`, append-only), `review`, `decision` (id of the open decision item, else empty), `end` (empty, `ended`, `outside_cycle`, `abandoned`), `alert` (empty or `cycle_bypassed`), `ended_at`, `freed` (bytes, integer text), `question` (id of the open end question, else empty), `created_at` |
| `cycle` | `default` or `r-<digest of repo path>` | `phases` (same shape without `state` and `round`) |

Items: `ph-<digest(chantier, phase, round)>` and `cl-<chantier>-<n>`, `pending_decision`, recipient the pilot, creator module `agents`.

ST-52 reads through the action `agents.chantier.show` (open, rows documented in its output schema) or `arbitre_agents::chantier::Chantier::decode`; never the raw fields. `state.json` of a repository stays the second source it reads for work OpenArbitre does not run. Fields are add-only.

## Actions (names follow `agents.<group>.<verb>`)

| Action | Access | Role |
|---|---|---|
| `agents.chantier.show` / `.list` | open | phases, current, history, review, end, alert, freed; stored facts only, no forge call, no lock |
| `agents.chantier.resources` | open | inventory per kind with space and verdict-if-ended, outside-any list |
| `agents.chantier.submit` | open, proven session of the work item, role in the current phase | hand over |
| `agents.chantier.review` | open (session: once; pilot: any) | main review |
| `agents.chantier.end` | open, idempotent | run the cleanup of an ended work item |
| `agents.chantier.decide`, `.reopen`, `.amend`, `.cycle-set`, `.settle`, `.abandon` | `pilot_only` | cycle control and the end question |

## DDD classification

| Component | Zone | Rigour |
|---|---|---|
| `chantier.rs` (state machine, gate, ended) | Core | Full C-TDD |
| `resource.rs` (markers, verdicts, return planning, shared rule) | Core (never return unsaved work, RG-28.3 blocking) | Full C-TDD |
| `agents_chantier.rs` (records, actions, kinds over facts, `end`) | Core | Full (by omission) |
| `Git::is_ancestor` (`sources/src/git.rs`) | Supporting | Standard (as ST-38a) |
| `adapters/docker.rs` (CLI adapter) | Generic | Classic, argument vector asserted with a fake binary |
| Edits to `agents_session/pilot/exec`, `arbitre_pilot` | as their file | existing zone |

## Dependencies

### Internal
| Dependency | Type | Coupling |
|---|---|---|
| `session.rs` (`State`, `valid_name`, `copy_path`), `agents_session.rs` (`caller`, `recs`, `lock`) | synchronous | medium: `chantier_of_path` must mirror `copy_path` (one test pins both) |
| `Repo` (`tracked_clean`, `head`, `is_ancestor`, `worktree_remove`) | port | low |
| `Forge` (`read(Review, locator)`) | port | low: gives `state` and `head` |
| `pilot.rs` `Extension` (needs `scope`, read from the gesture record's `scope`) | synchronous | low: one field added to `Extension` |

### External
| Dependency | Type | Risk |
|---|---|---|
| `docker compose` CLI | subprocess | absent or daemon down ⇒ `unavailable`, kept; `down -p <name>` without the compose file may not resolve every project (to confirm on the Mac, local `#[ignore]` test) |
| `gh` (forge) | subprocess | rate limit, offline ⇒ `unreadable`, kept |
| `git` | subprocess | `worktree remove` semantics for untracked files (asserted by a real-git test) |

## Constraints and limits

- **Frozen contract**: `Repo`, `Forge`, `Item`, `ItemOp`, `Module` are untouched. New record dispositions and error ids are add-only and go into CONTRIBUTING.
- **No new dependency.** Directory size by `std::fs`; Docker by `std::process`.
- **No new surface file**: the actions are derived into CLI and tool server by the catalogue; `pilot_only` ones get the parity treatment of ST-A1.
- **Performance**: `resources` walks each copy's files to sum sizes (a copy with a Rust `target/` has tens of thousands of files): seconds, on demand only, never on the refresh loop. `ponytail:` no cached size.
- **Concurrency**: the launch lock serialises every write of a chantier record (creation, role check, each transition, `end`, `settle`): a session's process and the pilot's process both do read-modify-write on a whole field; `end` holds it while it runs `docker down` (seconds): launches wait. Ceiling noted, per-work-item locks if it hurts.
- **Race on a revoked go**: gate at the go and at the take; a revoke racing the take's final recheck is ST-44's existing field-level last-writer-wins ceiling (ST-37).
- **Backward compatibility**: a work item with no record is not gated (assumption); existing session records are valid unchanged.
- **Untracked files** rely on git's refusal to remove a copy that has them; ignored files (build output) are deleted with a clean copy. Stated, not hidden.
- **Leftover branches**: a squash-merged copy leaves its local branch (`branch -d` refuses an unmerged one); out of scope.

## Decisions

1. **Phases are stored as one record per work item with the whole list in a field**, not one record per phase: transitions are one field write (atomic), the reader decodes once, ST-52 gets one row per work item.
2. **Decision items are plain items, not gestures**: they close through `decide` (effect and closing in one batch) and the foundation guard refuses the generic actions on them, the ST-42 mechanism. Deriving the effect from `item.choose` was rejected (the state would lag, gates would need a fold over items).
3. **A gesture is tied to every work item it can be linked to** (RG-ST39-2.1): the verified depositor's (token-proven, unforgeable), the copy marker's, the declared one. The deposit's `copy` and `chantier` are free text from the agent, so no single resolved name is trusted; the gate holds for each.
4. **`end` is an action, not a loop** (A-3): no change to `serve/`, the decision of when stays with the pilot or a later story.
5. **Verdicts are evaluated per resource at the return** (PROP-ST39-2): `end` is a loop of read, decide, release, never a precomputed list.
6. **Kinds are a port with a fake**: three real kinds and one test kind justify the trait; the end rules never name a kind.
7. **No force removal**: `Repo` frozen; a dirty copy stays (A-2).

## Anti-patterns detected (existing debt that touches the story)

| Anti-pattern | Where | Impact | Recommendation |
|---|---|---|---|
| Stub methods in a real adapter (`is_ancestor`, `on_protected_branch`, `default_branch`) | `sources/src/git.rs` | the copy rule depends on `is_ancestor` | implement `is_ancestor` only; leave the others |
| `tracked_clean` ignores untracked files | `Repo` (frozen) | a clean-looking copy may hold untracked work | rely on git's refusal at removal; do not widen the port |
| `agents.rs` at 961 lines, `agents_pilot.rs` at 1196 | wiring | more edits grow them | new logic in the new child file only |
| `Rec` private in `agents_session.rs` | wiring | the chantier file needs session facts | add a small `pub(super)` accessor like `proven`, no field exposure |
| ST-38a "ponytail: a crash between the record insert and the launch leaves a record and a copy (ST-39 cleans them)" | `agents_session.rs` | owed by this story | RG-ST39-4.2 handles the record; the copy is found by its path marker |
