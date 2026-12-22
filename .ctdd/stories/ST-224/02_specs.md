# ST-224 specs

Vocabulary: a **result** is what the pilot asked for. The word "delivery" stays with messages to sessions (ST-221).

**RG-224-1 Record.** Category `result`, key `scoped(project, key)` (`anvil_agents::key`, as the work items). Fields: `project`, `key`, `what`, `chantier` (may be empty), `asked_by`, `asked_at`, `state`, `rev`, `result`, `where`, `decision`, `ready_at`, `ready_by`, `closed_at`. Times in ms. Never deleted.

**RG-224-2 Transitions.** Content is (`result`, `where`, `decision`). `rev` only grows. A new request takes a new key.

| From | `await` | `deliver` | `close` with `rev` |
|---|---|---|---|
| none | `awaited`, `rev` 0 | `result_not_awaited` | `result_unknown` |
| `awaited` | same `what`: unchanged; other: `what` and `asked_by` replaced, `rev`, `asked_at` and `chantier` kept | `ready`, `rev` + 1 | `closed`; another `rev`: `rev_stale` |
| `ready` | unchanged | same content: unchanged; other: `ready`, `rev` + 1, `ready_at` now | `closed`; another `rev`: `rev_stale` |
| `closed`, was ready | `result_closed` | same content: unchanged; other: `ready`, `rev` + 1 | unchanged |
| `closed`, never ready (`rev` 0) | `result_closed` | `result_not_awaited` | unchanged |

"Unchanged" answers `changed: false` and writes nothing. Each read, check and write runs under the results' own lock (`results.lock`), taken once: the sessions lock is held while a work item's containers stop, and a delivery does not wait for that.

**RG-224-3 Who.** `asked_by` and `ready_by` are `pilot` (the interface with its presence window open, `Principal::Pilot`) or `session:<id>` (proven by its token). `await`, `deliver`: these two only; any other caller (a command line without a name, a made-up name, an MCP server without a name, a request that only carries the page's headers) is `identity_mismatch`, before any result or project is read, and writes nothing (over HTTP without the page's headers, `principal_forbidden` as for every write). `close`: the pilot only. `list`: a proven session reads its own project, the others every project. (Pilot, 2026-12-22: before, such a caller wrote as `local`, so a session gained the right by dropping its identity.)

**RG-224-4 Project.** A proven session: the one project that owns its repository, else `project_required`; an input `project` that names another one is `result_invalid` (field `project`). Any other caller: `await` requires `project` (`project_required`) and it must be registered (`project_invalid`); a result of a project removed since stays listed and can be closed; `deliver` and `close` may omit it when one project holds the key, else `name_ambiguous`. A repository that moves to another project: its session then delivers in the new one, where the request is unknown (`result_not_awaited`); the old request stays awaited until the pilot closes it.

**RG-224-5 Texts.** `key`: `[a-z0-9-]`, 1 to 64. `what`: one line, 1 to 200 characters. `result`: 1 to 600 characters, at most three lines. `decision`: one line, 0 to 200. `where`: at most 500. A control or `key::invisible` character is refused, except the line breaks of `result`. A breach is `result_invalid`, its field one of `key`, `what`, `result`, `where`, `decision`, `chantier`, `project`. The interface shows the texts as text, never as markup.

**RG-224-6 Where.** `<kind>:<locator>`, `kind` closed: `review` (`owner/repo#n`, no leading zero, no `.` or `..` part, opens Review), `chantier` (a work item name, opens Work), `file` (an absolute path without `..`, shown to copy, never opened nor read). Anvil checks the shape, not the existence.

**RG-224-7 Bound.** At most 20 results not `closed` per project: an `await` that would add one, or a `deliver` that would reopen a closed one, is `result_limit` and writes nothing.

**RG-224-8 List.** `ready` (newest `ready_at` first), then `awaited` (oldest `asked_at` first). `closed` are not listed. A record that does not decode is named in `unreadable`: it hides no other one, and counts as open in its project, unless its `state` reads `closed`: then it is neither listed nor counted. Any other call on it is the tool error `result_record_invalid`, or finds no result when its project does not read: nothing frees its place yet.

**RG-224-9 Interface.** The bell of the header carries the number of `ready` results and leads to Needs you, where they have their own card, "Ready for you", below "Waiting for you" (pilot, 2026-12-22) and never in its count nor its natures. An entry: "Result ready", project and work item, `what`, the result, "Decision expected" when there is one, who delivered it and when, the place, and "Got it" (`close` with the `rev` read; it needs the Touch ID window like every pilot write, reading does not). "Still awaited 2, oldest 3 h" folds the others, each with "No longer awaited" (`close`). A `ready` result that appears while the page is open is spoken once in the live region, by (`project`, `key`, `rev`); a corrected one says so. A list that was not read, or not whole, is said in the card and by the bell (`!` unless a ready result is known). The page says "Nothing waits for you" only when the results were read whole and none is ready, else "No request waits for you". Neither the entry nor the bell uses the colour or the tick of a success. A server without the list: no bell.

**RG-224-10 No side effect.** `await`, `deliver` and `close` write this record only: no session, work item, gesture or push moves. A decision expected is a sentence; the decision itself stays a request or a phase to validate.

**RG-224-11 A refusal that repairs.** `result_not_awaited` says: "nobody recorded this request: call agents.result.await with this key, then deliver again".

**RG-224-12 What it says.** A result ready is a declaration of availability by the one who delivers it. It is never a proof of success, an approval, an authorization, nor the validation of a delivery; the card says so.

## Scenarios
- S-1 `await` by the pilot, `deliver` by a proven session of the project: `ready`, `rev` 1, first in `list`, `ready_by` `session:<id>`.
- S-2 the same `deliver` twice: one row, `changed: false`, `ready_at` unmoved.
- S-3 another content: `rev` 2; `close` with `rev` 1 is `rev_stale` and the row stays `ready`. The same race from `awaited`: a `close` read at `rev` 0 after a deliver is `rev_stale`.
- S-4 `deliver` on an unknown key: `result_not_awaited`, nothing written.
- S-5 closed after ready: the same content stays closed; another content is `ready` again; `await` is `result_closed`.
- S-6 projects `p` and `q` both await `bench`: a session of `q` delivers its own, the one of `p` stays `awaited`; the same session naming `p` is `result_invalid`; the pilot without `project` is `name_ambiguous`.
- S-7 an unregistered project: `project_invalid`, nothing written. A proven session whose repository has no project: `project_required`.
- S-8 a command line without a session, an unknown name, an agent without a name: `identity_mismatch` on `await` and `deliver`, nothing written nor replaced; `list` still answers. The same through the real binary: command line, MCP, HTTP with the page's headers.
- S-9 `close` by a session or a local call: `pilot_only`.
- S-10 the 21st open `await` of a project: `result_limit`; another project is not affected; a repeated `await` of an open key is not counted twice.
- S-13 twenty open results: a correction of a closed one is `result_limit`, nothing written; delivering one of the twenty is not limited.
- S-14 one record that does not decode: the others are listed, it is named, other projects are not blocked.
- S-15 a started session without its token: `identity_mismatch`, nothing written.
- S-16 a work item being ended holds the sessions lock: a delivery is written without waiting.
- S-17 nineteen open results and one unreadable: the next `await` is `result_limit`; an unreadable closed one is neither counted nor named.
- S-11 the store reopened: `list` is equal.
- S-12 four lines, 601 characters, an escape character, a right-to-left override: `result_invalid` with the field.
