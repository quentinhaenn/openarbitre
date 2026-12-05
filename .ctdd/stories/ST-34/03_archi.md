# Architectural frame — ST-34: sources and reconciliation

Sources: `02_specs.md` (v1), `.ctdd/cadre/03_archi.md` (`arbitre-sources`, flow "Rapprochement", Q-A2), `04_plan.md` v4.1 § ST-34 and collisions, merged code read on `main` at 9c2a051.

## Codebase scope

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/core/src/source.rs` | does not exist | pure reconciliation, derived unknown for gestures, candidate set, question content, `arbitre/source` disposition | **new file** + one `mod` line at the end of `lib.rs` (frozen-contract rule) |
| `crates/sources/src/forge.rs` | does not exist | `Forge` by `gh` | **new file** |
| `crates/sources/src/refresh.rs` | does not exist | bounded reads: select, call `Forge::read` within budget and timeout, return readings | **new file** |
| `crates/sources/src/lib.rs` | `pub mod git` | two `pub mod` lines | edit |
| `crates/cli/src/wiring/sources.rs` | does not exist | glue: load items and agents objects, call `refresh`, call `reconcile_source`, apply, write facts; foundation action `source refresh` | **new file** (lane U) |
| `crates/cli/src/wiring/arbitre.rs` | foundation actions | register `source refresh` (non pilot_only) and read `source status` | edit, few lines (collision row: ST-A1 merged, no lane owns it now) |
| `crates/cli/src/serve/refresh.rs` | seam, 2 comment lines | in-flight guard (mutex) around `wiring::sources::run`; no thread | edit (lane U owns `serve/`) |
| `crates/cli/src/serve/routes.rs` | routes | not touched (the action is reached through the generic catalogue route) | none |
| `crates/agents/**` | gestures | **untouched** (plan: no `arbitre-agents` file) | none |
| `crates/core/src/item.rs`, `ports.rs`, `sim_ports.rs` | frozen | **untouched** | none |

```
crates/core/src/source.rs        pure: Citation, Reading, Facts, reconcile_source, gesture_status, flagged, candidates, question
crates/core/tests/source.rs      SimForge, SimClock tests
crates/sources/src/forge.rs      Gh: Forge by `gh api` (fixed argv, never a shell)
crates/sources/src/refresh.rs    refresh(forge, now, facts, citations, settings) -> Readings (bounded I/O)
crates/cli/src/wiring/sources.rs glue + foundation action
crates/cli/tests/source_*.rs     CLI tests with a fake `gh` executable on PATH
```

## Existing patterns to respect

| Pattern | Where | Respect | Note |
|---|---|---|---|
| Ports in core, adapters in `arbitre-sources`, injection in cli | `ports.rs`, `git.rs`, `modules.rs` | yes | `Gh` implements `Forge` like `Git` implements `Repo` |
| Pure function over data read beforehand, I/O outside any write | ST-33 `gesture::check`, `wiring/agents.rs` | yes | `reconcile_source` is pure; reads happen before the apply |
| `done()` ready futures, CLI polls once | `git.rs` | yes | `Gh::read` blocks on the `gh` child; the CLI polls once |
| One atomic `apply_items` per operation | `item::apply_items` | yes | one apply per run |
| Disposition names `arbitre/<x>`, new format in its story | A-5, F-4 | yes | `arbitre/source` declared in `source.rs` |
| Settings keys namespaced, validated by reader | RG-STA1-9.5 | yes | `sources.max_age`, `sources.budget`, `sources.timeout`, `sources.candidate_after` read in `source.rs`, defaults there |
| Idle guard: no timer, event or request wakes work | ST-35 | yes | no resident thread |

## Decisions (architecture level)

**D-1 Where reading and writing live.** `reconcile_source` (core) takes `(citations, readings, facts, now, settings)` and returns `Plan { ops, fact_changes, alerts, question, report }`, no I/O. `refresh` (sources) does only I/O and budget. The glue applies. So the plan's "`arbitre_sources::refresh`" is the I/O half; ST-36 calls the glue entry `wiring::sources::run`. Recorded deviation from plan wording: `arbitre-sources` must not know the agents module's records.

**D-2 Citations.** The main object is `Item.origin_object` (written by ST-33 as `kind:locator[@version]`), readable by the foundation alone. Secondary objects exist only in the agents extension field `objects` (ST-33 `encode`d list); the glue reads `agents/gesture` records and parses with `arbitre_agents::gesture::Object` (cli already depends on `arbitre-agents`). `core/source.rs` sees only `Citation { item, main, others }`. The foundation therefore never imports agents.

**D-3 Closing authority (resolves CONFLICT-ST34-2).** The frozen `may_set_status` refuses `Actor::Source` on a module-created item. Chosen: apply status changes as `Actor::Module("agents")` with `Author::System` (the glue is the agents module's reconciler by construction: `via` already shows the creator), and record "closed by source:github, reading version v, at t" in `arbitre/source` and in the alert. No frozen amendment. Rejected: amending `may_set_status` (opens every module item to every source). Consequence: item history shows `module:agents`, the source fact carries the truth; documented in the story's PR.

**D-4 Derived unknown for gestures.** `gesture_status(item, verifiable, facts, now)` in `source.rs` mirrors `item::status` for module-created items (CONFLICT-ST34-1). ST-36 and ST-06 call it; stored status never changes for unknown.

**D-5 When it runs (performance guard; amended by DA F-2, F-3).** No resident thread, timer, loop or change trigger is added, and no read starts a run. The only start is the action `source refresh` (CLI, GUI `POST`, MCP). The read `source status` returns `due` and the reading age; ST-36's page calls the action when `due`. `due` = some verifiable active gesture has a reading older than `A_source` (cheap: facts and items already read for the request). The in-flight guard is a mutex in `serve/refresh.rs`. Cost bounds: budget 20 calls, 5 s timeout, serial calls, one run in flight (mutex in serve; across processes writes are idempotent). A page open does not poll: ST-36 owns the periodic call while open. ST-35's idle bench must stay green; a test adds a gesture-less idle check.

**D-6 The grouped question (amended by DA F-1).** One `pending_decision` item, creator `Foundation`, deterministic id `source-already-done`, options `all_done`, `none`, `one_by_one`; the listed gestures live in the `arbitre/source` fact. It is answered by a new `pilot_only` foundation action `source answer` (not by the generic `Choose`): one `apply_items` with `Actor::Pilot` and the caller's author applies the effect (`all_done` closes the listed gestures, the others postpone), closes the question and updates the facts. Parity: absent from CLI and MCP, present in the GUI list. No change in `arbitre-agents`.

**D-7 Flags.** `arbitre/source` records per gesture `flags: Vec<object>`; `flagged(item_id, facts)` is the predicate for ST-06/ST-36 ordering (CONFLICT-ST34-4). ST-34 does not edit `arbitre-plan`.

**D-8 `gh` adapter.** `gh api repos/<owner>/<repo>/pulls/<n>` (state, merged, head sha, updated_at) and `.../actions/runs/<id>` (status, updated_at) with fixed argv, `Command` never a shell, `GH_PROMPT_DISABLED=1`, `GH_NO_UPDATE_NOTIFIER=1`, timeout by killing the child after `sources.timeout`. `version` = hash of `updated_at` so it changes with the object. Map: pulls merged → `Merged`, closed → `Closed`, open → `Open`; runs `completed` → `Closed`, else `Open` (Q2 limit). Spawn error → `Unreachable`; HTTP 404 → `NotFound`; 403/429 or other → `Failed(msg)`. `gh` honours `HTTPS_PROXY`, so the Observer sees the traffic (PROP-2). Locators are re-validated with the ST-33 grammar before building the path (no injection into the API path).

## Interfaces

New (core, pure): `Citation`, `Reading { object, result: Result<ForgeObject, PortError>, at }`, `Facts` (per source: `last_ok`, `last_attempt_failed`; per gesture: flags, closed-by), `Plan`, `reconcile_source`, `gesture_status`, `flagged`, `candidates`, `due`, `question_ops`. Settings keys read through the foundation settings reader.

Existing extended: foundation action list gains `source refresh` (mutating, not pilot_only, result: counts, age, failures) and a read `source status` (reading age per source, unknown count). Parity check `GUI \ pilot_only ⊆ CLI ⊆ MCP` is generic and covers both.

## DDD classification

| Component | Zone | C-TDD rigour |
|---|---|---|
| `core/source.rs` (reconcile, unknown, candidates) | Core | Full |
| `sources/refresh.rs` (budget, order, timeout) | Core logic over I/O | Full for the selection function (pure helper), Std for the loop |
| `sources/forge.rs` (`gh`) | Generic | Gen |
| `wiring/sources.rs` (glue, action) | Supporting | Std |
| `serve/refresh.rs`, `routes.rs` line | Generic | Gen |

## Dependencies

Internal: `arbitre-core` (ports, item ops, settings), `arbitre-agents` (object parsing, already a cli dependency), ST-35 serve (change signal, mutex). External: `gh` CLI (authenticated), no new crate (std `Command`, thread; JSON parse of `gh` output with `serde_json` already in `[workspace.dependencies]`, A-7). **No new dependency.**

## Constraints

- Frozen contract: no edit of `item.rs`, `ports.rs`, `sim_ports.rs`, `arbitre-agents`. New files plus one `mod` line.
- `source.rs` is `no_std + alloc`, wasm32 compatible (the PWA will call `gesture_status` through the API anyway).
- No polling at rest: verified by the ST-35 idle bench plus a unit test that `due` is false when nothing is stale.
- Performance: one list read adds no forge call to its own latency (stale-while-revalidate); the run itself is bounded to `Budget × timeout` = 100 s worst case, typically < 5 s.
- Security: read-only `gh` verbs; no token handled by the program; no write to the forge.
- Data: no migration; `arbitre/source` is a new disposition, absent = never read.
- Boundaries: `reconcile_source` never sees gesture signed fields except `origin_object`/`others`; command text is never parsed for citations.

## Anti-patterns and debt noticed

| Item | Where | Impact | Recommendation |
|---|---|---|---|
| Frozen `status` limited to source-created items | `item.rs` | gestures need a second derivation | D-4, contained in `source.rs` |
| `may_set_status` blocks sources on module items | `item.rs` | closing needs a module actor | D-3, recorded |
| `ForgeObject` has no outcome | `ports.rs` | cannot tell a failed run | Q2 |
| `wiring/agents.rs` is 400+ lines owned by lane A | cli | collision risk | all ST-34 glue in a new file |
| `ports.rs.bak` committed in `crates/core/src` | core | noise | boy-scout: delete in the first PR (verify unreferenced) |

## Contract tests

ST-33 objects → ST-34 parsing: one test feeding `arbitre-agents` encoded `objects` to the glue. `gh` output shapes: fixtures captured from a real `gh api` call, plus a fake `gh` script on `PATH` in CLI tests.
