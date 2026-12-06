# Devil's Advocate review: ST-37 (iteration 1, on plan v1)

## Overall verdict
**BLOCKED.** One blocking contradiction of the story's own out-of-scope (a request can relaunch a run whose outcome was lost, F-1) and three majors on the take and recovery design (F-2 to F-4). Checked against `01_story.md`, `02_specs.md` v1, `03_archi.md`, the ST-44 contract and the code at `c33ec50`.

## Flaws

### [BLOCKING] F-1 : A request relaunches the run whose outcome it just recovered
- **Axis**: Coherence
- **Source**: RG-ST37-1.1 step 2 ("close it as lost, then go on"), RG-ST37-3.2 (non-critical `unknown` keeps `authorized`), story "Out of scope" ("OpenArbitre never relaunches by itself; asked again means a session or the pilot asks"), frame matrix row 13/N-4 (c).
- **Task(s)**: T-1, T-3, T-4
- **Description**: after an envelope killed just after a successful command, the next request finds the lease free and `executing` set, settles it as `unknown`, and, on a non-critical target, the gesture is still authorized, so steps 3 to 7 run the command again in the same call. The requester asked about a run, not for a second one.
- **Proof**: PROP-ST37-3 and row 14 only assert the outcome; no row asserts that the recovering request itself does not launch. The double run N-4 (c) wanted to bound happens on the first touch, with nobody having read the `unknown`.

### [MAJOR] F-2 : Check-then-write window between the authorization check and `executing`
- **Axis**: Security and integrity (race)
- **Source**: RG-ST37-1.1 steps 4 to 7; ST-44 archi decision 6 ("no lock on grant", `apply` is field-level last-writer-wins) and its guards (`revoke`, `send-back`, redeposit refused only once `executing` is non-empty).
- **Task(s)**: T-1, T-3
- **Description**: `executing` is written at step 7, after the reads of steps 4 to 6. A revoke, send-back or redeposit between those reads and the write passes ST-44's guard (the field is still empty) and the envelope launches on an authorization that no longer exists.
- **Proof**: INV-ST37-4 only covers refusals while `executing` is set; no task orders write-then-recheck, and PROP-ST37-5 checks order of refusals, not this interleaving.

### [MAJOR] F-3 : Nothing triggers recovery in the product before ST-38a, and ST-44's guards freeze the gesture meanwhile
- **Axis**: Completeness / Error cases
- **Source**: RG-ST37-2.2 ("hook ... owned by ST-38a/ST-36"), story AC-2.3 and frame criterion "redémarrage ⇒ ... `unknown`"; ST-44 `done`/`withdraw` refuse while `executing` is non-empty (INV-ST37-4).
- **Task(s)**: T-4, T-5
- **Description**: a lost run is only closed by a take, the `recover` action, or a start-up hook that does not exist yet. Until then the gesture stays `executing` for ever: the pilot cannot declare it done, the session reads "running". Interrupt of a run whose envelope is dead (row 31) says "recovery writes unknown" but nobody calls it.
- **Proof**: no task wires `interrupt` to recovery; the only caller named is a story ST-37 may not touch.

### [MAJOR] F-4 : The command's environment depends on who asked, and carries the requester's session variables
- **Axis**: Security and integrity
- **Source**: RG-ST37-1.3 ("environment inherited plus ..."), `ARBITRE_SESSION` and `ARBITRE_STORE` set per session (`03_archi.md` process table), Q6 (a) of the frame ("l'environnement d'une cible vient des identifiants que l'exécuteur tient").
- **Task(s)**: T-2, T-3
- **Description**: the envelope is started by the requesting CLI or MCP process; the command inherits that process's environment. Two requests for the same authorized gesture can run with different variables, and the command sees the caller's session identity and store path.
- **Proof**: the fingerprint authorizes a command, a directory and a revision, never an environment; the outcome differs by requester with no trace.

### [MINOR] F-5 : Exit status 0 after a timeout stop
- **Axis**: Edge cases. **Source**: RG-ST37-3.1, 3.2. **Task**: T-3.
- **Description**: the shell may exit 0 while a descendant is stopped at `D_exec`; "stopped by us -> unknown" is stated only for the group, not for the exit status that arrives anyway.

### [MINOR] F-6 : `run` spawns a process before refusing an unknown gesture
- **Axis**: Regressions. **Source**: archi constraints ("deterministic refusal ... before any process"), ST-33 conformance (F-1 of its review), archi flow (spawn first). **Task**: T-3.
- **Description**: the conformance run calls `agents.gesture.run` with a minimal input; the flow spawns an envelope to learn the gesture does not exist.

### [MINOR] F-7 : Matrix rows without a named test
- **Axis**: Completeness. **Source**: matrix rows 4 (ignored file edited), 10 (stdin closed), 11 (command altered in store), 17 (daemonizing ceiling). **Task**: T-3, T-7.
- **Description**: T-3's list names none of them; row 17 is a documented ceiling with no place in the docs task.

### [MINOR] F-8 : Input of `run` unspecified
- **Axis**: Completeness. **Source**: RG-ST37-1.2 (`declared_chantier(caller)`), matrix row 7. **Task**: T-3.
- **Description**: no option names the gesture or the declared chantier; row 7 cannot be written.

### [MINOR] F-9 : The requester waits for the envelope's first line with no bound
- **Axis**: Error cases. **Source**: archi decision 6. **Task**: T-3.
- **Description**: a store lock held long, or a wedged `git status`, blocks the CLI and an agent session with it.

## Axes without flaw
- Regressions on ST-33/ST-44 files: RAS beyond F-6; the frozen contract is untouched, `main.rs` gets one appended line.
- Lease semantics: RAS on design, with the R-1 probe as first step of T-2 (real `sh`, SIGKILL of the parent) the right guard.
- Over-engineering: RAS, the typestate is three plain structs and no marker generic.

## Recommendation
Back to the Planner: F-1 to F-4 before the skeleton; F-5 to F-9 folded in the same pass.

---

# Iteration 2 (on plan v2, specs v2, archi amended)

## Overall verdict
**PASSE AVEC RÉSERVES.** F-1 to F-9 are folded: step 2 refuses after recovery (PROP-ST37-8), step 7 rechecks after the write (PROP-ST37-9), recovery has four triggers and the lane's gap is named as risk R-8 and a requirement on ST-36 and ST-38a, the environment strips `ARBITRE_*` and is put to Quentin (Q-ST37-3), F-5 to F-9 have a rule or a test row. The two reservations below do not touch the core and need no iteration 3.

## Remaining flaws

### [MINOR] F-10 : Interrupt then recover may find the lease still held
- **Axis**: Edge cases. **Source**: RG-ST37-5.1 (v2: recover after the stop), RG-ST37-3.1 (TERM, 5 s grace, KILL). **Task**: T-5.
- **Description**: `recover` is try-lock only; right after `SIGTERM` the group may still hold the lease, so no outcome is written and the gesture waits for the next trigger. The plan does not say that `interrupt` waits for the release (bounded by grace plus one second) before calling `recover`.

### [MINOR] F-11 : The live "lost" derivation must not create the lease file
- **Axis**: Regressions. **Source**: ST-44 `agents.reply` writes nothing (conformance checks 3 to 5); `probe(path)` opens the log. **Task**: T-2, T-4.
- **Description**: a probe that opens with create would add a file per read. T-2's tests do not name "probe of a missing file leaves no file and reports Free".

## Axes without flaw
- Completeness: every RG-ST37, INV and PROP maps to a task; rows 4, 10, 11, 11b, 11c, 17 now named.
- Coherence: the "never relaunch by itself" rule now holds at the take (F-1).
- Security: the remaining race of F-2 is ST-44's field-level last-writer-wins, named as a ceiling with an upgrade, not hidden.

## Recommendation
Fold F-10 and F-11 as one line each in T-5 and T-2 at skeleton time; no further iteration. Q-ST37-1 to 3 are product choices for Quentin.
