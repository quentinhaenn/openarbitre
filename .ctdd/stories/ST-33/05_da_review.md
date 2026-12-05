# Devil's Advocate review — ST-33 (iteration 1, on plan v1)

## Overall verdict
**BLOCKED.** One plan-level contradiction makes T-5 unexecutable as written (F-1), and four majors touch the Full-zone specs (F-2 to F-5). Everything else is solid enough to fold in one pass. Checked against the code at `cedf4dc`.

## Flaws

### [BLOCKING] F-1 : The conformance run and the real-git acceptance tests need two incompatible binaries
- **Axis**: Coherence
- **Source**: plan P-2 and T-5; `crates/cli/tests/conformance.rs` (`fresh`, `call`: every action of every module, minimal input, through the real binary, `ARBITRE_SESSION=conformance`); archi "Conformance".
- **Task(s)**: T-5
- **Description**: P-2 says acceptance tests use a real temporary git repository while "the conformance run uses `SimRepo` through a `test-actions` constructor". Both run the same `arbitre` binary (built once, `test-actions` on for the test suite): `modules.rs::all()` has one `Agents::new(...)`. A build cannot hold `Git` for the acceptance tests and `SimRepo` for conformance, and there is no per-process switch in the plan.
- **Proof**: conformance calls each action through `Cli.call` on the binary; a `cfg(feature)` constructor swap changes the binary for every test of the suite, including T-5's real-git tests.

### [MAJOR] F-2 : Redeposit of a closed gesture collides with itself
- **Axis**: Edge cases
- **Source**: SPEC RG-ST33-1.7 ("`done` or `deleted` → new key, key adds `revision`"); `item.rs::create` (id empty or taken → refusal `item_invalid`).
- **Task(s)**: T-2, T-5
- **Description**: after the first close the new id is `H(key + revision)`. If that second gesture is closed too and the head has not moved, the third redeposit computes the same `key + revision`, finds a `done` item, and appends the revision again: the same id, so `Create` refuses with `item_invalid`. Matrix row 6 covers one redeposit only.
- **Proof**: the rule is a fixed function of `(key, revision)`; a closed item at that id and an unchanged head loops.

### [MAJOR] F-3 : A repeated deposit with new `--unblocks` targets silently loses them
- **Axis**: Edge cases
- **Source**: RG-ST33-1.7 ("found and active → success, no write"), RG-ST33-4.3 (mixed gesture: the pilot part is deposited with `--unblocks <agent part id>`); key list of 1.7 does not contain `unblocks`.
- **Task(s)**: T-5
- **Description**: the second deposit of an active gesture with an extra `--unblocks` prints `already deposited` and writes no edge. No criterion or case covers it; the same holds for a changed `--category` or `--recipient`, which are not in the key either.
- **Proof**: AC-4.4 depends on the edge; the replay path returns before any op is planned.

### [MAJOR] F-4 : "By hand" copy handling contradicts between story and specs
- **Axis**: Coherence (specs)
- **Source**: Story AC-6.2 ("the working copy goes through the same checks as AC-5.1") vs RG-ST33-5.1 ("`by_hand`, `decision`, `point` skip the copy checks") vs archi sequence (`Repo` reads before validate, always) vs RG-ST33-5.2 (`revision = head(copy)` for every deposit).
- **Task(s)**: T-3, T-5
- **Description**: for a by-hand gesture with an absent or non-git copy, three readings exist: refuse (AC-6.2), accept with an empty revision, or fail with a tool error because `head` fails. The plan sequence calls `Repo` first for every form, so the choice is made by accident. US-6 matrix row 5 only covers `authorize`.
- **Proof**: T-5 criteria do not pin it; INV-ST33-12/PROP-ST33-2 stay silent.

### [MAJOR] F-5 : Control-character rule lets Unicode format characters through
- **Axis**: Security and integrity
- **Source**: RG-ST33-3.1 and 3.4 ("no control character", "one line"), RG-22.6 / CONFLIT-20 (a command is shown at the go and never rewritten).
- **Task(s)**: T-2 (`strip_control`), T-3
- **Description**: `strip_control` is defined on category Cc and ANSI sequences. U+202E (right-to-left override), U+200B and other format characters (Cf), and U+2028/2029 (line and paragraph separators, not Cc) pass the command check and the "one line" check, so a command can display differently from what runs. The plan's proptests only inject Cc characters.
- **Proof**: INV-ST33-9 and INV-ST33-6 as written hold for such a command; the pilot's reading surface (ST-36) is the only barrier.

### [MAJOR] F-6 : The cadre's completion criterion says "refusal as a signal"; the architecture drops signals
- **Axis**: Completeness (traceability)
- **Source**: `.ctdd/cadre/04_plan.md` § ST-33 completion ("refus à l'entrée en signal, jamais en silence"), RG-21.9 ("visible au pilote dans la liste des alertes"); archi decision 2; plan "Questions".
- **Task(s)**: T-5, T-7
- **Description**: the replacement (durable records plus `agents refusal list`) is reasoned and fits the code (a module cannot write the `arbitre` namespace; the next command of any caller consumes a signal), but it is a deviation from a written criterion and from the existing alert mechanism. No question to Quentin carries it, and nothing says where the pilot sees the list before ST-06.
- **Proof**: plan "Questions for Quentin" lists Q-ST33-1 to 4 only.

### [MAJOR] F-7 : Concurrent identical deposits: the loser's outcome is unspecified, so the test is flaky
- **Axis**: Error cases / races
- **Source**: archi decision 4, plan T-5 ("two simultaneous identical processes leave one item"); `apply_items` (read, plan, then `apply_local`: two processes pass the same read).
- **Task(s)**: T-5
- **Description**: a loser that starts after the winner committed sees `Create` refused as taken (or finds the item and prints `already deposited`); a loser that raced both reads writes the same fields again. Exit code and message differ by timing; the criterion asserts only the item count. If the second `Create` of the same id from the second process merges field-identical writes, `creator` and creation stamp are rewritten, which the plan does not state.
- **Proof**: PROP-ST33-3 needs a deterministic observable; the plan gives "one item" only.

### [MINOR] F-8 : Refusal record key when the input is malformed
- **Axis**: Completeness (specs)
- **Source**: RG-ST33-1.6 (`<key>` = deposit key of the refused call + `error_id`); RG-ST33-1.7 (key built from title, form content, objects...).
- **Task(s)**: T-3, T-5
- **Description**: for a refusal on the title or an object, the key tuple may be undefined (empty title, unparsable object). The order "strip then key" is also unstated: `x\x1b` and `x` give two refusal records and two ids.

### [MINOR] F-9 : Gesture key includes the session; report key does not
- **Axis**: Coherence
- **Source**: RG-ST33-1.7 (key starts with "session or tool") vs RG-ST33-2.2 and RG-21.5 (stable on resume under a new session id, RG-27.2).
- **Description**: a session resumed under a new id redeposits every gesture as a new item. Intended or not is not said.

### [MINOR] F-10 : `git status` runs repository-controlled configuration at deposit
- **Axis**: Security
- **Source**: plan P-5, RG-ST33-5.4; threat model (agents semi-trusted, same account).
- **Description**: `git -C <copy> status` honours the copy's `core.fsmonitor` and similar settings, so a copy chosen by the depositor can execute a command at deposit time, before any go. Accepted by the threat model, but the plan and PR body do not say so.

### [MINOR] F-11 : Later change to `ActionDescriptor` and PR sizing
- **Axis**: Regressions
- **Source**: ST-A1 PR 2 (adds `pilot_only` to `ActionDescriptor`); plan "Collisions".
- **Description**: `wiring/agents.rs` builds `ActionDescriptor` literals as `diff.rs` does; when PR 2 merges, every literal needs the new field and a rebase of PR 3 (or PR 2 for agents). Not in the collision list. Also PR 2 carries T-3 and T-5 (220 minutes, rules plus module plus tests): the heaviest single review of the story.

### [MINOR] F-12 : Uncovered or untested rows
- **Axis**: Completeness
- **Source**: RG-ST33-1.4 (list shows what it unblocks and the waiting session), 3.2 (`address_dropped` stored and warning line), 1.5 (form refused through a non-CLI path), UX-4 (`--json` facts), UX-6 (`already deposited` exit 0), RG-ST33-6.2 (flag missing → usage error), US-1 matrix row 10.
- **Description**: T-5's criteria do not mention any of them; T-3 covers the pure side of 3.2 only.

## Axes without a flaw
- **Over/under-engineering**: FNV plus stored key, no signal, no registry: proportionate. No task needs ST-A1 PR 2 (`ItemOp`, `Repo`, `caller` are in `main`); `ModuleStore::apply_items` passes `build = [agents]`, so `Create` by `agents` is accepted.
- **CI prerequisite**: `graph.py` `ALLOWED` indeed lacks both crates and `arbitre`'s set; the plan's Paths A/B/C are consistent with the frozen-CI rule. Rule (e) holds (both crates use only workspace dependencies).
- **Regression of existing tests**: `tests/docs.rs` pins only the README exit-code table; new error ids do not touch it.

## Recommendation
Return to the Planner and Specifier: F-1 (plan), F-2 to F-5, F-7 (specs and plan), F-6 (question for Quentin). F-8 to F-12 can fold in the same pass. A second iteration checks the folds.

---

# Iteration 2 (on plan v2, specs v2, archi amended)

## Overall verdict
**PASSE AVEC RÉSERVES.** F-1 to F-12 are folded; the remaining reserves touch neither the core rules nor the order of tasks.

## Check of the folds
- **F-1**: P-2 now one binary, real `Git`; conformance calls use a relative `--copy` refused before any git call. The claim that check 5 holds relies on refusal records being deterministic (pinned `ARBITRE_TEST_NOW`, key without session): consistent with the code.
- **F-2, F-3, F-7, F-9**: RG-ST33-1.7 v2 (generations, key without session/revision/unblocks, replay adds edges, both processes exit 0 after a re-read on `item_invalid`) is closed and testable; matrix rows 6 to 6d cover it.
- **F-4**: by-hand and decision need an existing git copy, skip dirty and revision; row 6b. Consistent with AC-6.2.
- **F-5**: fixed invisible set, `ponytail:` ceiling named; command refusal and title stripping cases exist (row 6e).
- **F-6**: Q-ST33-5 added with a default.
- **F-8, F-10, F-11, F-12**: folded (T-3 order, `-c core.fsmonitor=false`, P-8 helper, T-5 criteria).

## Remaining reserves
### [MINOR] F-13 : Re-read after `item_invalid` keys on an error id shared with other refusals
- **Source**: RG-ST33-1.7 v2; `item.rs` uses `item_invalid` for several refusals (empty title, taken id).
- **Description**: the module must tell "taken by the same key" from another `item_invalid`; the plan says "re-reads and finds the same key active", which suffices, but the test list has no case where `item_invalid` arises for another reason during a replay. Tests only.

### [MINOR] F-14 : Generation scan cost
- **Source**: plan P-7. Items are scanned by `records` of the whole category on each read (architecture "Dette"); fine for hundreds of gestures, to re-measure at ST-39. No action now.

## Axes without a flaw
Completeness, edge cases, error cases (git unreachable vs refusal), security within the threat model, regressions: RAS beyond the above.

## Recommendation
Proceed to the skeleton after Quentin's answers; Q-ST33-1, 2, 3, 4, 5 all have safe defaults, so a go on the plan covers them.
