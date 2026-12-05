# Sheet: the harness's action strip (state as of 2026-12-05)

Goal: give another agent everything needed to understand, take over or
rewrite the "strip" (`bande`, the action banner under the Claude Code
conversation), with a view to turning it into a real application.

The text is generic: no project data, only the tool. Identifiers (JSON keys,
verdicts, kinds, paths) are the tool's real names and stay in French.

## 1. What it is

A Claude Code orchestrator drives several work sessions in parallel. These
sessions sometimes need the human. The strip shows, just above the
orchestrator's input field, **the queue of actions the human must take**, in
order, along with short commands to handle them.

There are three kinds of action:

| Kind | Symbol | Meaning | Who executes |
|---|---|---|---|
| `go` | `go` | a ready command; the human authorises it | the agent |
| `mains` | ✋ | to be done by hand (console, Slack, e-mail) | the human, who answers `fait #n` |
| `decision` | `?` | a question with options a/b/c | the human, who answers `#n <letter>` |

## 2. Architecture: 3 separate pieces

```
Claude Code task list                kanban.py --json <liste>         "bande" mod (TSX)
~/.claude/tasks/<liste>/*.json  ──►  JSON snapshot (the contract) ──►  display + ":" commands
+ `claude agents --json --all`       verdicts --geste <liste> <txt>
```

1. **Source of truth**: Claude Code's native task list (one JSON file per
   task). An action is a task with `owner = "quentin"` (the human), and its
   kind is in `metadata.kind`. Dependencies go through `blockedBy` and
   `blocks`. The session waiting on the action is found through
   `metadata.session` (its `sessionId`) or through the `owner` of the blocked
   tasks.
2. **`kanban.py`**: Python, standard library only, about 300 lines, tests in
   `test_kanban.py`. It is stateless and carries all the logic:
   - `--json <liste>`: the snapshot, see the contract in §3;
   - `--geste <liste> "<text>"`: the verdicts on what the human typed
     (`go #12`, `fait #12`, `#12 b`). Possible verdicts are `executer`,
     `relayer` (with the target session), `verifier`, `demander`, `rediger`
     and `refus` (with the reason). It only reads: the orchestrator is the
     one that acts;
   - `<liste>` alone: a kanban in the terminal.
3. **The `bande` mod**: a Claude Code plugin of type "mod", a single file
   `hooks/register.tsx` of about 250 lines. It holds no business rule: it
   displays the snapshot and turns `:` shortcuts into typed text.

This separation is the right base for an application: **the JSON of
`kanban.py` is the API**. A web or native interface can consume it as-is.

## 3. Snapshot contract (`kanban.py --json`)

```ts
type Snap = {
  liste: string; releve: number /* epoch s */; agents_ok: boolean; agents_age: number
  alertes: string[]            // orphan tasks, missing sessions, actions without kind, dependency cycle…
  file: Geste[]                // pending actions, in order: playable first, then those that unblock the most
  en_execution: Geste[]        // authorised actions in progress
  compte: { go, mains, decision, sans_sorte: number }
  colonnes: Record<string, Carte[]>   // kanban view of the whole list
  remplis: [avecOwner: number, total: number]
}
type Geste = {
  id; kind: 'go'|'mains'|'decision'|null; sujet; jouable: boolean
  apres: {id, owner}[]         // what still blocks it
  debloque: number             // number of tasks it unblocks, transitively
  age: number                  // seconds since last change
  cmd?; url?; domaine?         // URL accepted only as https://domain/path
  sessions: {[owner]: {sessionId, pid}}; executants: string[]
  // go       : portee 'staging'|'merge'|'brouillon'|'prod' (prod by default), empreinte (sha256 of cmd+scope, 6 chars), erreur
  // mains    : steps (2 to 4 steps), etapes_ok
  // decision : question, options[]
  problemes: string[]
}
```

Strings are stripped of control characters before output (no terminal
injection).

## 4. The mod: what it does

- **Activates only** if the session's folder contains `ETAT.md` (the marker
  of an orchestration instance).
- **Snapshot**: every second it checks the list's folder (file names, sizes
  and dates). It reruns `kanban.py` only if something changed, or every 60 s,
  and never two snapshots at once. The snapshot is stale after 30 s without a
  complete run. On failure, it keeps the last snapshot and shows the error.
- **Strip** (above the prompt, 4 lines at most):
  1. the first alert, if any (`! … (+n)`);
  2. the current action: `▶ #id sym subject → unblocks n (+k actions)`, or
     "n actions waiting on #x (owner)" if none is playable;
  3. the detail by kind: scope, fingerprint and command (`go`); question and
     options (`decision`); domain and steps (`mains`);
  4. the available commands.
- **Status line**: `<instance> · N actions (x go, y ✋, z ?) · ! alerts ·
  snapshot HH:MM`.
- **`:` commands**, intercepted on `prompt.submit`:
  - `:o` opens the URL;
  - `:c` copies the command;
  - `:f` becomes "fait #n";
  - `:g <n>` becomes "go #n";
  - `:n` moves to the next action;
  - `:l` opens a pane with the full queue.

  Refusals are explicit: a prod go must be typed "go #n" in full; `:c` is
  refused on a go (the agent executes it); a blocked action shows what it is
  waiting for.
- **System notification** on each new ✋ action (toast if the notification
  fails).
- **Persistent state** (atoms): `snapshot`, `dernierOk`, `erreur`,
  `courant`, `vus`.

## 5. Security invariants to keep in any rewrite

- Only the human authorises; the agent executes. A `go` carries a
  **fingerprint** (hash of the command and scope), so that exactly what was
  shown is what gets authorised.
- A `prod` scope requires the full text "go #n", is refused if the action
  changed less than 30 s ago, and its full command is visible only in the
  pane.
- No `go` without a command, no control characters, https URLs only, with a
  strict form.
- Verdicts are computed read-only, from a fresh snapshot.
- An empty queue or a stale snapshot never shows false safety: the
  snapshot's age is always visible.

## 6. Existing C-TDD specs

The harness's `.ctdd/` folder holds the whole cycle that produced the strip:

| File | Content |
|---|---|
| `01_story.md` | the need |
| `02_specs.md` | rules RG-x.y, constraints C-n, risks R-n, referenced in the code |
| `03_archi.md` | the architecture |
| `04_plan.md` | the plan |
| `05_da_review.md` | the devil's advocate review |
| `07_review.md` | the review |
| `07b_ux_review.md` | the UX review |
| `08_essai.md` | the keyboard trial |
| `09_retours_ux.md` | the UX feedback |

It is the best source for rewriting the strip as an application without
losing the rules.

## 7. Where the files are (original machine)

| What | Path |
|---|---|
| Mod source | `~/Orchestration/harnais/bande/` (`hooks/register.tsx`, `hooks/bande.test.tsx`, `types/index.d.ts`, `.claude-plugin/plugin.json`, `hooks/hooks.json`) |
| Logic | `~/Orchestration/harnais/kanban.py`, `test_kanban.py` |
| C-TDD specs | `~/Orchestration/harnais/.ctdd/` |
| Instance model doc | `~/Orchestration/harnais/README.md` |
| Copy loaded by Claude Code (do not edit) | `~/.claude/plugins/cache/harnais/bande/0.1.0/` |
| Local marketplace | `harnais` → `~/Orchestration/harnais` (`~/.claude/plugins/known_marketplaces.json`) |
| Unrelated to the strip | `~/.claude/statusline.sh` (status line: folder, branch, cost); `~/.config/starship.toml` (shell prompt) |

## 8. Leads for an application (to discuss, nothing decided)

- Keep `kanban.py --json` and `--geste` as the API (or port them as-is), and
  make the interface a plain client.
- Add an event stream, by watching the tasks folder, rather than periodic
  snapshots.
- Turn the C-TDD invariants (§5) into contract tests shared between the API
  and every interface.

## 9. Pain points in use (from 2 months of real use)

Taken from the user's feedback, recorded as it came. Each one cost trust in
the tool; a rewrite must make them impossible by construction, not by an
instruction given to the agent.

**Information flow**
1. **Everything arrives at once.** Several sessions report in parallel; a
   pending question vanishes under the next report. Need: one action and one
   question at a time, the pending question stays pinned.
2. **But the stack must not be hidden.** The human reprioritises: they want
   to see the whole sorted queue on demand (customer blocked > cutover >
   compliance > background), never jumbled in the conversation. "Urgent, it
   jumps the queue" exists but must be announced.
3. **Only what remains.** During the day, nothing that is done: done work
   goes to the evening recap. A session report = one line if something
   remains or blocks, otherwise nothing.
4. **Unreadable codes and numbers.** "#1094", "L1-L5", "PR #33 to #36" say
   nothing: name things in plain words (repo + object in one line). Numbers
   stay in files.
5. **Scoping questions:** those a session returns go out as a batch; those
   the agent asks live, one per message.

**Queue accuracy**
6. **The queue grows and never closes.** Half the displayed actions were
   already done (PR merged, secret set). Before any display: reconcile each
   action with the tool (PR, run, IAM, database) and close what is done; the
   unverifiable in a single grouped "done?" question.
7. **Stale action coming back on top.** A merged PR stayed cited in an
   action's command and came out first. On merge, purge every reference.
8. **"Done" on a manual action = done.** No caveat ("I can't verify"), no
   counter-check: the human's word is enough when the tool cannot read.
9. **Invisible blocking.** A background session blocked on a permission
   prompt stays "busy": the idle notice never fires, the human finds out by
   themselves. The only reliable signal is the real state
   (`claude agents --json --all`: `waitingFor: permission prompt`).

**Who does what**
10. **Too many actions sent back to the human.** Out of caution, sessions put
    on them everything sensitive, including what an agent can run (SQL
    query, closing a PR, commenting, conflicting rebase). A sharp criterion
    is needed: the human gets only what they alone can do (third-party
    console, MFA, secret value, approval that commits them, a real decision).
11. **Go already given but the agent is blocked** (auto mode, tool bug):
    another agent runs the same command, without asking for a go again.
    Three bounces for a single merge have happened.
12. **"Done" announced → notify the session that owns the subject**, do not
    verify in its place. The orchestrator decides and relays, the sessions
    execute.
13. **Ambiguous go.** "Go for 2" on a numbered list nearly approved a PR
    still in development. An approval on the human's behalf is confirmed
    object by object, and only if the head has not moved since the review.

**Shape of actions**
14. **No padding.** An action = the command or step + one line on what it
    unblocks. Never "how I will interpret the result", never a justification
    of the rule ("it's you because it's prod").
15. **Console actions had no shape.** A single `cmd` field cannot describe
    "open this URL, this screen, enter this value": hence the `mains` kind
    (URL + 2 to 4 steps). Keep it.
16. **Act from the view.** Copying a command from one terminal to another is
    a deal-breaker; the original kanban in a separate terminal (cleared
    screen polluting history, one colour, read-only) was abandoned for that.
17. **Short commands to paste**: pasting cuts long lines; a long command
    becomes a script.

**Robustness**
18. **Frequent restarts** (machine, outage, cleared context): all state must
    live in files, and resuming happens on "where were we"; resuming a
    session creates a new identifier that must be carried over.
19. **Parallel sessions on the same repository**: one worktree per session,
    otherwise HEAD and the index trample each other. Worktrees then pile up
    (tens of GB): cleanup must be part of the tool.
20. **A single writer per shared resource** (explicit lock: who, what, since
    when, why still held).

## 10. Application scoping (in progress, needs first)

The user's answers, one question at a time.

- **B1 — Audience.** Eventually for others than them, and not necessarily
  with Claude: the app must not depend on Claude Code (neither its task list
  nor its mod system). Consequence: the source of truth and the contract
  (snapshot, verdicts) become agent-independent; Claude Code is only one
  connector among others.
- **B2 — Users, for now.** People who themselves drive several agents in
  parallel. Not yet action recipients who drive nothing.
- **B3 — Artifact lifecycle and machine load.** Each work item leaves behind
  worktrees, Docker images and volumes, compose projects, build caches and
  agent sessions that are stopped but still present (about thirty at one
  point). Cleanup is manual and periodic today, and pressure rises on disk,
  CPU and the LLM subscription. Example of 2026-12-05: 44 worktrees (5 GB)
  and 72 GB of Docker freed by hand, 47 worktrees left to sort. Need: the
  tool knows what each work item created and returns it at its end, without
  manual sorting.
- **B4 — Usage limits and LLM cost, linked.** Both weigh, and together: more
  sessions = more cost and limits hit that block sessions. The user's
  current answer: hooks and agents per role (reader, coder…) on very low-cost
  models, the expensive model kept for deciding and reasoning on the spec,
  with a thinking level that can vary by task. Need: the tool carries this
  per-role split as a base principle, not as a setting hidden in each
  session.
- **B5 — When a limit hits.** Priority: (a) see it coming before it hits;
  (c) work continues without the human (switch to another model, or wait
  then resume automatically). Secondary, for later: (b) know which work item
  consumed, useful for improving.
- **B6 — C-TDD built in, both sides.** (a) A work item's cycle enforced and
  tracked by the app (need → specs → devil's advocate → plan → code →
  review, a phase opens only after the previous one is validated). (b) Spec
  rules checked for real: a **C-TDD compiler**, already started by the user,
  turns rules (invariants, properties, etc.) into executable constraints,
  not mere instructions given to the agent. It lives in the user's personal
  repository (not on this sheet's original machine): start from it, do not
  rewrite it.
- **B7 — Answer from anywhere.** From any device the user is logged into
  (work computer, personal computer, phone), to give a go or settle a
  decision. Each device keeps a local database (data security) and syncs
  with the others from time to time. This model is already described in
  OpenArbitre's scoping (the user's personal project, `CADRAGE.md`,
  decisions of 2026-11-02): local-first Rust foundation, local SQLite,
  self-hosted sync server, all logic in the foundation, PWA / CLI / MCP
  server interfaces that reuse it.
- **B8 — The app is OpenArbitre.** The strip is a first draft, a first step,
  of the agentic management app the user has in mind, and that app is
  OpenArbitre (its scoping of 2026-11-02 is the base). It comes close to the
  new "project" interface of the Claude Code app.
- **B9 — Scope.** The app manages: work items and their C-TDD cycle; agents
  and sessions (real state, assigned model); pending actions and decisions;
  resources created by each work item, returned at the end; LLM consumption
  and approaching limits. And also: planning, delivery of deliverables,
  organising the day, handling interruptions, prioritisation.
- **B10 — Existing tools.** The capture and ritual tools already in place
  (interruption, idea and priority capture; daily plan, weekly plan, evening
  recap, weekly retrospective) are first drafts too: the app integrates and
  improves them, it does not just read them.
- **B11 — Context isolation (V2).** Separate employer, personal and future
  clients so that no data passes from one to another, sync included.
  Wanted, but the management difficulty is uncertain: a V2 improvement, not
  a V1 prerequisite.
- **B12 — Shared memory per project (added 2026-12-05).** A knowledge graph
  per project and environment that every agent session reads and feeds
  while it works, so that parallel sessions (e.g. 35 audits) cross their
  findings continuously instead of only in a transverse review done by
  hand. It holds both in-flight findings (a problem, a fact on the code, a
  decision) and durable project knowledge (conventions, past decisions,
  known pitfalls). Carried by US-35 (foundation) and AC-26.6 (agents
  module) in `01_story.md`.

### Against OpenArbitre's existing plan (read on 2026-12-05 on `main`)

Order already decided (`CADRAGE.md`, `.ctdd/cadre/04_plan.md` v3):
foundation → planning module → decision diff module. Guard: no new module
before 10 design-partner interviews.

| Need | Already planned | Where |
|---|---|---|
| Pending actions and decisions, sorted stack on demand, question rather than lone arbitration (B9, pain points 1-2) | yes | planning module, needs 1, 4, 8 |
| Day, load, capacity, priorities (B9) | yes | planning module |
| Answer from anywhere, local database, sync (B7) | yes | foundation (SQLite, relay, PWA) |
| Independent of Claude (B1) | yes | "independent of any AI" principle (MCP + multi-model adapter) |
| Rules compiled into constraints (B6 b) | yes | decision diff module (invariant compiler without LLM) |
| PR graph sorted by measured priority | backlog | BL-1 (planning) |
| C-TDD cycle enforced per work item (B6 a) | **no** | — |
| Agents and sessions: real state, blocking, model per role (B4, pain point 9) | **no** | — |
| Resources created by a work item, returned at its end (B3) | **no** | — |
| LLM consumption, limit seen in advance, resume without the human (B5) | **no** | — |
| Integrate interrupt / idea / prio / rituals (B10) | partial | planning (actions, commitments); captures and rituals not named |
| Deliverables (B9) | **no** | — |

**Decision of 2026-12-05:** the "no new module before 10 design-partner
interviews" guard is withdrawn: the app serves its author first, others
next. To carry into OpenArbitre's `CADRAGE.md` ("Decision diff module"
section) and into RG-G8 / R-6 of the plan.

**Decision of 2026-12-05: a separate "agents" module.**
- **Foundation**: the generic item (action, decision, commitment), the
  "blocks" relation (already wanted by BL-1) and the source adapters. That
  way no module depends on another (scoping rule).
- **Agents module**: execution. Work items and their C-TDD cycle, real
  session state (active, blocked on permission, stopped), model per role,
  resources created and returned at the end of the work item, LLM
  consumption and limits. It produces actions, it does not order them.
- **Planning module**: the decision. It sorts actions with everything else,
  manages the day's load, asks questions rather than arbitrating alone.
- **Order within the agents module**: 1) an adapter that reads the agents'
  tasks (equivalent of `kanban.py --json`) and feeds them into the planning
  stack, i.e. the strip rebuilt in OpenArbitre; then one story each for
  resources, consumption, enforced C-TDD cycle.

Next in the scoping: options for the first story (adapter shape, supported
sources), then devil's advocate, then decision. To be run in the personal
session, on the OpenArbitre repository.
