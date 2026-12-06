# Devil's Advocate review: ST-38a (iterations 1 and 2)

(The `devil-advocate` skill returned instructions only; applied by hand against `01_story.md`, `02_specs.md` v1, `03_archi.md`, `04_plan.md` v1 and the code at `7d54ff7`. Mutation is suspended this sprint; no finding depends on it.)

## Iteration 1, on plan v1 and specs v1: **BLOCKED**
One blocking defect in the identity channel (F-1) and four majors on atomicity, an unspecified action, token files and the copy's base. Fixed in specs v2 and plan v2 (`history/` keeps v1).

### [BLOCKING] F-1 : The identity token would be written into the store
- **Axis**: Security and integrity. **Source**: SPEC RG-ST38a-1.4 (`ARBITRE_SESSION = <id>:<token>`), `crates/core/src/module.rs:66` (`Context.caller` = the opaque `ARBITRE_SESSION`), `wiring/agents.rs:350` (`("session", ctx.caller)` stored on each gesture). **Task**: T-5.
- **Description**: the core contract hands the raw variable to the module as the session name; the deposit stores it. With `id:token` the secret lands in every gesture's `session` field, readable by every session through the gesture rows, which defeats the verification (any session could read s1's token).
- **Proof**: the existing tests set `ARBITRE_SESSION=s1` and expect `session = s1` in the row; changing the variable's meaning also changes the frozen `Context` of `core`, a foundation amendment the story did not plan.

### [MAJOR] F-2 : "Count and insert in one transaction" has no mechanism
- **Axis**: Race conditions. **Source**: RG-ST38a-1.1(3), PROP-ST38a-2, plan R-4, ST-37 archi note ("field-level last-writer-wins, compare-and-set when it matters"). **Task**: T-4.
- **Description**: `apply_items` writes atomically but a count read before it is not part of that transaction; two CLI processes at `N-1` can both pass.
- **Proof**: the store offers no compare-and-set (ST-37 records it as a known ceiling); the plan names the property but no means to hold it.

### [MAJOR] F-3 : `stop` is planned but not specified
- **Axis**: Completeness. **Source**: T-4 (`agents.session.stop`), architecture port `stop`; no AC in `01_story.md`, no RG in the specs. **Task**: T-4.
- **Description**: who may stop a session (any session, the pilot only), what happens to its copy, to gestures it holds, to an authorized or running gesture in its copy (ST-37 AC-4.3).
- **Proof**: RG-25.12's closed list does not reserve it, so by default a session could stop another; no test row exists for it.

### [MAJOR] F-4 : Token files: place, count and lifetime unspecified
- **Axis**: Security and integrity. **Source**: RG-ST38a-1.1(5), architecture "Security". **Task**: T-4, T-7.
- **Description**: the identity must reach the tool server process (MCP config `env`) and the session's commands (`--settings` `env`): two files, not one; neither has a location outside the copy, nor a removal rule.
- **Proof**: a file inside the copy is readable by the session and swept up by `git add -A`; one left in the data directory outlives the session.

### [MAJOR] F-5 : The base revision of the new copy is not stated
- **Axis**: Edge cases. **Source**: RG-ST38a-1.1(4), RG-25.2 (a gesture's revision is the head of the copy). **Task**: T-3, T-4.
- **Description**: `worktree_add` needs a start point: the repository's current head, its default branch, or a chantier branch. Dirty or detached repositories, and a review session that must see a given branch, give different copies.
- **Proof**: nothing in specs or archi chooses; the same call can give different heads on different days.

### [MINOR] F-6 : T-3 text garbled; `remove` on a modified copy not stated
- **Task**: T-3. Plan v1 holds a half-sentence ("`remove --force`? no") and does not say whether removing a copy with changes is refused (ST-39 RG-28.3: never hand back unsaved work).

### [MINOR] F-7 : AC-1.5 and the "alone" server configuration are asserted only in T-7
- **Task**: T-4, T-7. Only the argument vector test checks them; T-4's acceptance with the simulator never checks the `LaunchSpec` content (identity, MCP, mode, sandbox).

### [MINOR] F-8 : Without `serve` running, states silently age to unknown
- **Task**: T-6, T-8. Correct by the rule, but not stated as expected behaviour, and no row tests "no poll for a while".

## Axes without flaw (iteration 1)
- Completeness of RG-26.1 to 26.6, 29.1, 21.8, 21.10 (verified branch): RAS, each rule has a task and a matrix row.
- Over-engineering: RAS (no hooks, no daemon, no resume or reply in the port).
- Regressions on ST-33 to ST-37: RAS beyond F-1 (field names unchanged, old deposits stay "unverified").
- Error cases of the tool (refusal, hang, garbage): RAS, rows 4, 5, 8, 9, 12.

## Iteration 2, on plan v2 and specs v2: **PASSE AVEC RÉSERVES**
- F-1: closed. Two variables (`ARBITRE_SESSION` = plain id for the core, `ARBITRE_SESSION_TOKEN` read by the wiring); `ARBITRE_*` is already stripped from executed commands (ST-37). Reserve: the wiring reads the environment itself (no `Context` amendment); to confirm (minor M3).
- F-2: closed by an exclusive lock file held from count to insert (std `File::lock`), not across the tool launch. Reserve: it holds among processes of one machine only, the V1 premise (RG-26.6).
- F-3: closed. RG-ST38a-1.6 added: stop is a launcher action by the pilot or a session of the same chantier; the copy is not removed; refused while the copy is referenced by a running gesture.
- F-4: closed. Files under `<data>/sessions/<id>/` (0600, outside the copy), removed by ST-39 with the copy; documented in the decision record.
- F-5: closed. Optional `base` input, default the repository's head at launch; stored on the session.
- F-6, F-7, F-8: folded into the done-when lines of T-3, T-4, T-6.
- Open reserves, none blocking: the cost of one `claude agents --json` call is unmeasured until the contract run (A6); a failing `refresh` loop is only logged, so the pilot sees `unknown`, not the cause.

**Verdict: PASSE AVEC RÉSERVES.** No iteration 3 (one Planner/DA round, as asked). Decisions remain in `arbitrations.md`.
