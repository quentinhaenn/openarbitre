# UX: ST-44, what the session reads (CLI), and the pilot actions as the interface will call them

Surface = CLI (the tool server derives the same action, ST-07). The reader is **an agent**, through stdout, exit code and `--json`; the pilot's screens are ST-36. Conventions kept from ST-33: command path = action name minus `arbitre`, `key: value` text rendering, `--json` document, refusals as error ids with `field` and rule.

## Context of use

- **Reader**: an agent session, between two steps of its work, often just after a long wait or a context reset. It has no memory of the gesture beyond the id it printed. It reads the output as text; the first words decide what it does next.
- **Frequency**: a few reads per gesture, polled by the session when it wakes up. Not a stream.
- **Attention**: low; the answer must fit on the first line, and the instruction ("what to do now") must be explicit, because an agent follows the text it reads.

## Journeys

1. **Ask about one gesture** (session): `arbitre agents reply --gesture ID --tool T --copy PATH`. Output starts with `state: <word>`, then the facts of that state, then `next: <instruction>`. No context switch, no copy-paste by the pilot.
2. **Find my gestures again** (session after a reset): same command without `--gesture`: one line per gesture of this identity, id first (copyable), then state and title.
3. **Stale revision** (session): the read says `state: stale` and `next: deposit it again from your current head (same deposit command); the pilot will give a new go`. The session runs the same `agents gesture authorize ...` command; the result line says `redeposited <id>`.
4. **Close a sent-back gesture** (session): `arbitre agents gesture resolve --gesture ID --tool T --copy PATH`; one line `resolved <id>`.
5. **Pilot actions** (by the interface; named here so ST-36 and the tests use the same words): `agents.gesture.grant`, `.revoke`, `.send-back`, `.done`, `agents.settings.set`. On the command line each answers the standard refusal `pilot_only` (exit 1) and appears in no help.

## Commands (session side)

```
arbitre agents reply   [--gesture ID] --tool T --copy PATH       # reads; never writes
arbitre agents gesture resolve --gesture ID --tool T --copy PATH # sent-back gestures only
```
`--tool` and `--copy` are the identity declared at deposit (RG-21.10); the session id comes from `ARBITRE_SESSION` when it exists. Option 1 (recommended): `reply` as a new word, one action for one gesture or all. Option 2: `agents gesture show` and `agents gesture list` extended: rejected, `list` is the pilot-side view (all gestures, no identity check) and mixing the two would let a session list everyone's gestures by accident.

## Information hierarchy

First line, always: `state: <one word>`. The word set is closed: `waiting`, `authorized`, `stale`, `executing`, `answered`, `done`, `sent_back`, `withdrawn`.

| state | facts printed after it | `next:` |
|---|---|---|
| `waiting` | `to: pilot` (or `agent` for a gesture deposited for an agents), `blocked: yes/no`, `outcome:` line when a previous run failed | `the pilot has not answered; continue other work or end your turn` |
| `authorized` | `authorized_at`, `outcome:` (empty until ST-37 writes it) | `go given; request the execution` (command named by ST-37; until then `the executor is not available yet`) |
| `stale` | `reason: head_moved \| gesture_changed \| tracked_modified \| copy_missing`, `seen_head`, `deposited_head` | by reason (`02_specs.md` RG-ST44-3.2): head moved or gesture changed: `deposit it again from your current head (same deposit command); the pilot will give a new go`; tracked files modified: `commit or revert your changes to tracked files, then deposit it again from your current head; ...`; copy missing: `the working copy is missing: restore it, or deposit from another copy; ...` |
| `executing` | `started_at` | `running; read again later` |
| `answered` | `option: <key>`, `label: <text>` | `continue with option <key>` |
| `done` | `outcome:` if it was executed (`success`, with `copy_changed` when true) | `nothing to do` |
| `sent_back` | `note: <text>` if any | `the pilot sent this to you: do it, then run agents gesture resolve` |
| `withdrawn` | none | `the gesture is gone; deposit again if still needed` |

Every output ends with `depositor: unverified` (until ST-38a). `--json`: `{"id","state","to","form","title","depositor","blocked","answer":{"option","label"},"authorization":{"at"},"stale":{"reason","seen_head","deposited_head"},"outcome":{"result","at","copy_changed"},"sent_back":{"note"},"next"}`, keys absent when not applicable. No colour anywhere; the word is the code.

List form (journey 2), one line per gesture: `<id>  <state>  <form>  <title>`.

## States of the reading

- **Empty** (no gesture of this identity): `no gesture for this identity` on stdout, exit 0, so a session that lost its context does not read an error.
- **Not found or not yours**: one refusal for both, `gesture_unknown`: `no such gesture for this identity`; it never tells whether the id exists (PROP-33).
- **Copy unreadable** while the gesture is authorized (git missing, disk fault): the reading still succeeds with the stored state and an extra line `warning: copy not checked (<reason>)`; never a silent `authorized`.
- **Many gestures**: the list is in deposit order, no paging (a session has a handful).
- **Outdated reading**: not applicable, the reading is live (store plus the copy's head).

## Pilot-action refusals (what the interface shows, what the tests assert)

| Error id | Message shape |
|---|---|
| `gesture_unknown` | `gesture: no such gesture` (also the session read, see above) |
| `gesture_not_authorizable` | `gesture: <why>` (not a "to authorize" gesture; not addressed to the pilot; already done or deleted) |
| `gesture_not_playable` | `gesture: blocked by <ids>` (blockers named; an unknown blocker counts) |
| `gesture_changed` | `fingerprint: the gesture changed since it was displayed` |
| `gesture_revision_stale` | `revision: head <h> is not <r>` / `copy: tracked files modified` / `copy: missing`; the session is told |
| `gesture_executing` | `gesture: executing, interrupt it first` |
| `gesture_not_sent_back` | `gesture: still addressed to the pilot` (a session tried `resolve`) |
| `settings_invalid` | `critical_targets: <rule>` |

## Verifiable criteria

- UX-1 : the first line of every reading is `state: <word>` with a word of the closed set; `--json` has the same word.
- UX-2 : a `stale` reading contains its reason and the sentence for that reason (never "deposit it again" alone for `tracked_modified` or `copy_missing`); no other state contains "deposit it again".
- UX-3 : a reading by another identity and a reading of an unknown id give the same error id, the same message and the same exit code.
- UX-4 : every state prints one `next:` line; none is empty.
- UX-5 : `agents reply` writes nothing (record count unchanged after any number of reads).
- UX-6 : no pilot action appears in `--help` at any level; each, called, exits 1 with `pilot_only`.
- UX-7 : a redeposit after a stale reading prints `redeposited <id>` and the next reading is `waiting`.
- UX-8 : the reading is identical through the CLI and the tool server (conformance check 7).
