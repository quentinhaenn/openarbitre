# UX: ST-33, CLI surface of gesture deposit

Surface = CLI only (MCP derives the same actions, ST-07). Conventions kept: command path = action name minus `arbitre` (`agents.gesture.deposit` is `arbitre agents gesture deposit`), `--json` result document, exit codes by category (refusal 1-class, usage 2, see `CONTRIBUTING.md`), signals shown before the next command.

## Context of use

- Reader of the output: **an agent** (reads stdout/stderr and exit code, often via `--json`), occasionally the pilot at a terminal. The pilot's real reading surface is the stack (ST-06) and the alert list; here only `arbitre item list` and signals.
- Frequency: several deposits per session; refusals must be cheap for an agent to fix in one retry: the message names the field and the rule, never just "invalid".

## Journeys

1. **Deposit a gesture** (agent): one command with flags; prints one line `deposited <id>  <form>  <title>`; exit 0.
2. **Deposit refused** (agent): exit refusal; stderr `refused (<error id>): <field>: <rule>`; the same text is written as a pilot-visible signal `deposit refused: <session or depositor> / <title>: <reason>`. No context switch for the agent: it fixes and retries.
3. **End-of-phase report** (agent): `arbitre agents report` with `--chantier`, repeated `--point "<key>=<title>"` (key optional) and an optional `--framing` list; prints `reported <n> new, <m> already known`; nothing remaining is `reported 0 new, 0 already known`, exit 0.
4. **Pilot checks** : `arbitre item list` shows gestures like other items, with form, category and an unverified marker; `arbitre signals` (existing next-command signal line) shows refusals.

## Commands

```
arbitre agents gesture authorize --title T --command C [--scope draft|preprod|merge|production] [--target X]
                                  [--object kind:locator[@version]]... --category engaging_approval
arbitre agents gesture by-hand   --title T --address https://... --step S --step S [--step S] [--step S] --category <cat>
arbitre agents gesture decide    --title T --question Q --option "a=..." --option "b=..." 
common: --chantier ID | (--repo R --copy PATH)   --unblocks ITEM_ID  --recipient pilot|agent  --session-tool NAME
arbitre agents report --chantier ID [--point KEY=TITLE]... [--framing-question Q]...
```

Option 1 (recommended): three action words as above, each with only its own flags, so a wrong flag is a usage error (exit 2) before any rule runs. Cost: three descriptors. Option 2: one `deposit --form ...` with all flags: fewer actions, but every flag is valid-looking for every form and errors move to rule level. Rejected: noisier refusals.

`--category` is required whenever the recipient is the pilot (the default for deposit); it defaults to the only coherent one for `authorize` (`approval`) and `decide` (`decision`), so agents write less. Category values: `console`, `strong_auth`, `secret`, `approval`, `decision`.

## Information hierarchy

- Success: one line, id first (agents copy it for `--unblocks`).
- `--json`: result document `{"id","form","recipient","category","verified":false,"chantier"}`; refusals use the standard error document (`error.id`, `error.message`, `error.data.field`).
- `arbitre item list` row for a gesture: `<id>  gesture  <title>  [form category]  [unverified depositor]  unblocks N`. Text markers, no colour needed. The unverified marker is always present for unverified deposits.

## Refusal wording (stable error ids, one per rule family)

| Error id | Message shape |
|---|---|
| `gesture_title_unclear` | `title: reduced to an identifier; say what it is (e.g. "merge PR #33 of repo X")` |
| `gesture_form_invalid` | `<field>: <rule>` (command empty, over 200 characters, several lines, control character, steps not 2 to 4, fewer than 2 options, option letters not consecutive) |
| `gesture_scope_invalid` | `scope: unknown "<v>"; one of draft, preprod, merge, production` / `scope: draft only for engaging operations` / `scope: critical target needs production` / `scope: merge needs a code review as first object` |
| `gesture_category_invalid` | `category: missing or not one of ...` / `category: <form> cannot be <cat>` |
| `gesture_object_invalid` | `object: malformed locator for <kind>` / `object: required for <scope>` |
| `gesture_copy_invalid` | `copy: absent` / `copy: tracked files modified` / `revision: <declared> is not the head <head>` |
| `gesture_route_invalid` | `recipient: not for the pilot (<reason>), returned to an agent` |

A refusal for an address (http, malformed) is **not** a refusal: success line gets a second line `warning: address dropped (not https)` and a signal.

## States

- Empty report: succeeds quietly. Replay: `reported 0 new, N already known`. Duplicate deposit: same id, `already deposited <id>`, exit 0.
- Git tool absent or unreachable: tool error (not refusal) `copy: cannot read (<reason>)`, so an agent does not rewrite its gesture for an environment fault.
- Many gestures: `item list` already ordered by creation; no paging added here.

## Verifiable criteria

- UX-1 : each form's command rejects another form's flag with a usage error (exit 2) naming the flag.
- UX-2 : every refusal message contains the field name and the violated rule; none is a bare "invalid".
- UX-3 : every refusal also appears as a signal on the next command, with the title and reason.
- UX-4 : a successful deposit prints exactly one line starting with the item id's word `deposited`; `--json` has the same facts.
- UX-5 : `arbitre item list` shows form, category and the unverified marker for each gesture with no colour dependency.
- UX-6 : replaying a deposit or a report prints `already` and exits 0.
