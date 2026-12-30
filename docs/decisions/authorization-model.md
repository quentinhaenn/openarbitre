# One model of identity and authorisation, for the command line, MCP and HTTP

**Date**: 2026-12-22. **Story**: ST-243. **Status**: proposal, nothing is built. The pilot decides the four points of "Asked of the pilot". Map and experiments: `.ctdd/stories/ST-243/`.

## The problem

Anvil checks a name when a caller gives one. It asks nothing of a caller that gives none. So a session that is refused an action gets it by removing two environment variables.

- 197 actions: 70 reserved to the pilot, 58 other writes, 69 reads.
- **52 of the 58 other writes open, or open wider, to a session that drops its name.** The six others already ask for a proven session.
- The surfaces disagree on 9 of the 58.
- The door (`crates/cli/src/dispatch.rs`) knows the pilot and the role cards. About twenty handlers then decide again, each with its own idea of a caller without a name: "the pilot", "every project", or "refused".

Four pairs show it best: the action is reserved to the pilot, and another way to the same effect is open.

| Reserved to the pilot | Open to anyone on this machine |
|---|---|
| `anvil.module.switch` | `anvil.module.enable`, `anvil.module.disable` |
| `agents.session.send` | `agents.session.resume` with a prompt |
| `agents.chantier.abandon`, `.settle` | `agents.chantier.end` (ST-240 closes it) |
| `anvil.calendar.connect`, `.disconnect` | the commands `anvil calendar connect`, `disconnect`, which never pass the door |

## What was tried

On a throwaway store with a release build, as a started session and then as the same process without its name. Full list: `01_story.md`.

| Tried | With its name | Without it |
|---|---|---|
| turn the `diff` module off | refused | done, from the terminal, MCP and HTTP |
| stop, then resume with a message, the session of another project | refused | done |
| write in the memory of another project | refused | done from the terminal and HTTP, refused over MCP |
| launch while the quota stop is on | not tried | refused over MCP; the same caller then reported 2% used, and the launch passed |
| report the real use of the quota (the status line Anvil itself installs) | **refused**: on no role card | accepted, whatever the number |
| write with a wrong presence secret | | accepted, as a terminal |
| launch a session in another project | **done**, by the orchestrator of `p` in `q` | done |
| write after the work item was abandoned | **done**: a session keeps its rights when its work ends | |

The quota line is a defect today: the sessions Anvil starts cannot feed the gauge, and anyone else can.

**A copy of a store acts on the original's sessions.** Tried on throwaway stores, with a stub for `claude`:

- **serving a copy is enough**: with no click, its background work stopped a session of the original and resumed it with a message that was waiting, and stopped two more;
- a sandbox made by `anvil sandbox init --copy-from` also gives simulated presence. From it, with no touch: sessions of the original stopped and resumed with any text, and a command waiting for the pilot's go approved and run;
- out of its reach: a command already running, and the sessions' working copies.

`docs/journeys/README.md` advises such a copy of the real store. A sandbox is cut from GitHub and Google (`crates/cli/src/call.rs`), not from sessions, gestures or hooks.

**The merge check** (read in the code, not tried): with the `diff` module off, a merge goes on with "decision check not available" (`crates/prs/src/rules.rs`, `serve/gate.rs`). The pilot still merges by his own hand. But any process can switch that check off first.

## What the model can and cannot do

| Who | Prevented | Seen afterwards | Needs the operating system |
|---|---|---|---|
| **A careless agent**: wrong project, wrong command, or a refused one that it tries again without its name | yes | yes | |
| **An agent that lies**, but has no shell: `setup` and `inbox-triager` today | yes, for every closed write | yes | |
| **An agent that lies and has a shell**: the ten other roles, and any agent started by hand | only while it uses Anvil's own commands | partly: calls recorded as unproven, with the folder they came from | yes |
| **A program under the pilot's Unix user** | no | no: it can rewrite the record too | yes |
| **A restored backup** | revoked accesses, old approvals and old sessions stay dead | yes, at the first opening | a whole disk put back from a snapshot is not seen |

Three facts set that limit. The command line and the MCP server check the caller **inside the caller's own process**, on a file that process can open. Tokens lie in files the same Unix user can read. And **the caller chooses the store**: rights protect what a store holds, so an action that acts outside it (a session, a repository, a git hook) needs its own rule (rules 5 and 6).

So this model stops mistakes and shortcuts, and makes them visible. It is not a wall. A wall is a store that agents cannot read: another Unix user, or a sandbox around their shell with MCP as the only way in. That is a separate subject, and it needs this model first: a wall around doors that ask nothing protects nothing.

## The model

**Five callers.** The door names the caller once. No handler does it again.

| Caller | Proof | Rights |
|---|---|---|
| **Pilot** | the secret of an open presence window (Touch ID), on the page | everything |
| **Session** (started by Anvil) | its name and its token | its role card, in its project; for a work item, its own. Writes end when it is stopped or released, or when its work item ends; reads stay, as in ST-134 |
| **Access** (registered by the pilot, ST-241) | an `ext-` name and its token | its stored list, in its project |
| **System** (Anvil's own background work) | made inside the server; no variable, option or header gives it | reads, and four writes: `agents.reconcile`, `agents.exec.recover`, `agents.session.refresh`, `anvil.source.refresh`. The executor (`exec-envelope`) is System too, held to the one run of its ticket. Anyone who starts a second server on a store makes these four run sooner; they take no input |
| **Unproven** (a terminal, MCP without a name, the page without a window, a made-up name) | none | reads, and a short list of writes, the same on every surface. Where the surfaces differ today, the stricter one wins at step 3 |

System is new. Today the background work and a nameless MCP server are the same caller, so closing one would stop the other.

**A delegated decision is not a sixth caller** (ST-252). On a work item the pilot delegated, a session's hand-over makes the system write the decision of an intermediate phase, by a closed table. The entry says `system`, never `pilot`; the grant is `Pilot` only. See [`delegated-decisions.md`](delegated-decisions.md).

**Three kinds of action.** `access` replaces `pilot_only` in the action's descriptor and has no default, so a new action does not compile until someone chooses.

- `Pilot`: the pilot, and System for its four writes. The 70 of today, the take-over (step 0), and 14 more at step 3.
- `Named`: the pilot, or a session or access whose card or list holds it.
- `Open`: anyone. A test holds the list of open writes in full; making it longer is a pilot decision.

The catalogue still shows `pilot_only`: the page depends on it.

**Rules.**

1. **One door, before the input is read**, for the three surfaces and for `calendar`, `sandbox` and `serve`. Nothing is shown or marked as seen before it answers. (Today a refused command still uses up the pilot's unread notices.)
2. **A handler may only narrow** (this work item, this project). It receives the caller from the door and never widens. A `Named` action that takes a project, a repository or a session compares it with the caller's; `agents.session.launch` does not today.
3. **A claim that fails is refused, never downgraded**: a wrong token, an unknown name with a token, an `ext-` name that does not match, a stopped session that writes, a stale presence secret on a write. A made-up name without a token stays what it is: a label, unproven.
4. **A caller without proof is written down as `unproven`**, never as `pilot`. Three places write `pilot` today: `inbox.propose`, the origin of a resumed message, `stopped_by`.
5. **A new store is recorded as new, never guessed.** Beside the store, `.home` says whether a Touch ID key was ever enrolled. Only a store at its place that never had one leaves the terminal the calls step 3 takes from it, when they write only in that store. An action that acts outside it (session, gesture, law, hook) is not part of this, except on a repository whose working tree and common git folder both lie in the temporary folder: that is what the tests and the CI use. **A store that was ever owned, or that holds a key record, and whose keys cannot be read, is closed, never open:** no window, no new key, and from step 3 no write from the terminal either.
6. **A store acts only at its own place.** `.home` records the path, the file's number on the disk and the store's own number. Opened anywhere else, by hand, as a backup or as a sandbox, a store only reads, for System too, until the pilot takes it over with Touch ID (step 0).

Rules 5 and 6 have a limit: they do not stop a program written to get round them. It can write a `.home` file, change `HOME` or `TMPDIR`, or edit the store. Such a program can also call `claude` and `git` itself; it is in the last rows of the table above. What a launched session or a gesture does is not contained either.

**The record.** One line for each write and each refusal, in a private file beside the store: time, surface, caller, action, project, result, and the session whose copy the call came from, if any. Never the input. It is no proof against a program of the same Unix user. It shows a dropped name when the call comes from a session's copy. It cannot tell the pilot's terminal from an agent's elsewhere.

**After a restore.** The highest write stamp seen is kept in a file beside the store, with that file's number on the disk, as ST-241 does for its own. A store older than the stamp, or a file whose number changed (the whole folder copied back), was put back: sessions, accesses and approvals recorded before that moment are void until the pilot reviews them on the page. Moving to another Mac asks for that review once. ST-241's own mark stays: it is finer, and comes first.

## The pilot's terminal: two options

Common to both: 23 writes leave the unproven terminal in step 3 (14 become `Pilot`, 9 `Named`), and `agents.gesture.run` in step 5. His plan, his inbox and the refresh commands stay open.

| | **A. The page is the pilot's place** (recommended) | **B. A, plus a pass for his terminal** |
|---|---|---|
| A closed command | done on the page | `anvil unlock`, one touch in the browser, then commands work in that shell while the window lasts |
| Gestures | one touch per 15-minute window, then the click; from the terminal, opening the page first | one command and one touch per shell and per window, then none |
| What he loses | nothing before its button exists (see below); in the end, the habit of typing 23 commands | nothing |
| New risk | none | **an agent started from that shell inherits his rights**; a tool that prints its environment prints the pass |
| Cost | small: six screens must ask for the window first | medium, and it changes presence: pilot stop, full cycle |

**Agreed in principle by the pilot on 2026-12-22: option A**, as relayed by the orchestrator, with three conditions. Each step comes back for signature.

**Condition 1: no command leaves the terminal before the page does the same.** Read in the page's code, not tried:

| Commands | On the page today | Leaves the terminal |
|---|---|---|
| `anvil.module.enable`, `.disable` | Settings, the module's switch | step 3 |
| `agents.reconcile` | the work item's row; the general pass runs by itself | step 3 |
| `agents.chantier.end` | the work item's row, but only when its pull request can be read | step 3, once the page also offers it without the forge |
| `agents.exec.recover` | "Check live state" of a request; also by itself when the service starts | step 3 |
| `agents.session.launch`, `.stop` | Sessions; launch also in the agent panel | step 3 |
| `anvil.kg.node.add`, `.link`, `.unlink`, `.supersede`, `.withdraw`, `.restore` | Knowledge | step 3 |
| `law.verify` | Laws | step 3 |
| `agents.session.refresh`, `agents.usage.ingest` | no button needed: the service refreshes by itself, a session reports its own quota | step 3 |
| `agents.session.resume` | **half**: a message wakes the session, but nothing resumes it with a chosen text | with its button |
| `law.compile` | **half**: the page checks, it does not write | with its button |
| `agents.epic.open` | **half**: only while a project is set up | with its button |
| `agents.chantier.review`, `anvil.item.edge.retire`, `.restore`, `diff.hook.install` | **none** | with its button |

16 can go at step 3. The other 7 stay open to every program until their button exists, agents that drop their name included. Two of them matter: `agents.session.resume` gives a session any text, and `diff.hook.install` writes in a real repository. Their buttons come first.

**Condition 2: when Touch ID is not available.**

| Case | What he does | What proves it is him | State |
|---|---|---|---|
| closed lid, broken sensor | the same button. macOS should ask for the Mac's password instead: the page requires that the user is verified, not a finger | the Mac's password | no code. **To try once on his Mac**: the behaviour is reported for Safari and other tools; reports on Chrome with the lid closed are mixed |
| one key lost, another enrolled | open the window with the other one, remove the lost one in Settings | the other key | exists, up to 8 keys. But the page only offers this Mac's own keys: accepting an outside key (USB, phone) is one line in `presence.ts`; the server's side was not checked |
| new Mac, key in iCloud Keychain | the take-over (step 0) | the key that followed | with step 0; to try |
| new Mac, key in the Chrome profile; or every key lost | **the recovery code** | a code only he has | to build, step 2 |

**The recovery code.** 128 random bits, shown once; he keeps it off this Mac (on paper, on his phone), with the page's exact address, so that he does not type it in a look-alike page. The store keeps only its digest.

- **Creating or replacing it** takes a fresh touch made for that, not only an open window.
- **Using it** does one thing: enrol a new key. It works on a store closed because its keys cannot be read; on a copy, only as part of a take-over; never in a sandbox.
- **A new code** is then shown. The old one works until he types part of the new one back, so a page closed too early leaves him a valid code.
- **An older backup** still holds the old digest: he destroys the old paper.
- **Each use** is written in the record and shown at the next openings.

Kept in a file on this Mac, the code proves nothing, since any program could read it.

If he has neither a key nor the code, nothing opens the store as pilot, and that is meant: reading still works, and a new store can be started.

**Condition 3: a new store and a store whose keys cannot be read are told apart** by what was written at creation, not by what is missing: rule 5. Today an unreadable key counts as no key, and the next one is enrolled without a touch. Closed by step 0.

**What agents started by hand lose at step 3**, on either option: launching, laws, and knowledge written from a terminal. ST-241's list does not hold these. They keep asking the pilot for things (reports, gestures) until step 5.

Rejected: a machine-wide "terminal unlocked" state, because any process would profit from it, agents first. A password typed in the terminal, or a file on this Mac: the same Unix user reads them.

## The way there

Each step is one PR, full cycle, and leaves `main` usable.

| Step | Content | Size | What the pilot sees |
|---|---|---|---|
| **0. A store acts only at its own place** | rules 5 (new or not) and 6, the take-over; the default store is never a sandbox | M to L | one touch after the update, or after moving the store |
| **1. Name the callers** | the five callers, `access` with today's values, the pinned list, the record, no more false `pilot`. The surface stays beside the caller; no right changes | M | the record only |
| **2. Recovery** | the recovery code; outside keys accepted; the procedure in the README, each case tried | S to M | a code to keep |
| **3. Close the dangerous writes** | the 16 commands whose page exists, then the 7 others, each in the PR that brings its button. In all, 14 become `Pilot`: modules (2), `agents.chantier.end`, `.reconcile`, `.exec.recover`, `.epic.open`, `.session.refresh`, links between items (2), knowledge `supersede`, `unlink`, `withdraw`, `restore`, `diff.hook.install`. 9 become `Named`: launch, stop, resume, `agents.chantier.review`, knowledge `node.add` and `link`, laws (2), the quota report. A launch stays in the caller's project; a session's writes end with its work; the terminal's rights on a store never owned (rule 5). Every started session may report its quota use: the reset time must fit the window (5 hours, 7 days), and the number goes down only once the stored window is over. Sessions, Project, Knowledge, Inbox, Setup and the request panel ("Check live state") ask for the window first | M | one touch in more places |
| **4. Failed claims and side doors** | rules 1 and 3; `calendar connect` and `disconnect` become the pilot's, on the page; `sandbox` and `serve` stay open to a terminal and are refused to a session or an access | S | the page drops a stale secret by itself |
| **5. Requests to the pilot** | deposits, their settling and `agents.gesture.run` become `Named`, **after** ST-241 is in use and its list can hold them: an agent he starts by hand needs an access first | S | he registers his own agents |
| **6. Restore** | the mark, and the review on the page | M | a banner after a restore |

After step 5 the open writes are 23: 17 for his plan and inbox, 6 that only recompute from sources. They stay open and unproven: an agent can still move his day around. That is the gap that remains, visible in the record.

Step 0 comes first: it closes what a copy can do today, and waits for nothing. Step 3 is the one that matters. Step 1 cannot be skipped: without `System`, step 3 stops the background work.

### What the other stories keep

None has to wait. One signed row changes later, at step 5 (ST-37), and needs a new signature then.

| Story | Keep | Later |
|---|---|---|
| ST-224, awaited results | all | its check for a proven session moves to the door as `Named`, same error id |
| ST-238, background Verify | reserved to the pilot, as he signed | nothing. `law.verify` itself is closed by step 3, which removes its special case over HTTP |
| ST-240, end at merge | `agents.chantier.end` reserved to the pilot | nothing: step 3 finds it done |
| ST-241, registered accesses | all of the contract, (a) and (b) included | its list becomes the general one; the requests to the pilot are added to it at step 5, for him to sign |
| ST-37 (#618), who runs a gesture | all | step 5 refuses an unproven caller, also for a gesture tied to no work item, which its signed table opens to "any caller that designates none" |
| ST-134 (#632), project of a session | all | that project is what the door gives the handlers |

## Open point, not for now: a merge an agent asks for

The decision check runs for the page's own merge (`prs.merge`) only. When an agent asks for a merge, the pilot authorises a command (`agents.gesture.grant`, scope `merge`) and that command merges: the check is never made and the card does not say so, with the module `diff` on or off. By reading (`gate::go`, `serve/gate.rs`); not tried.

Calling the check when he authorises would cost:

- **In the gate:** one call to `with_decision` for scope `merge`, on the first object of the request, which is already a pull request. Its commit is optional today: without it there is nothing to check, so it becomes required for this scope. Agents that leave it out are refused until they give it.
- **In the contract, to sign:** the two refusals `pr_decision_failed` and `pr_decision_unreadable` on `grant`, and a field for the written reason, kept with the approval.
- **On the page:** "Authorise anyway" with a reason, as for "Merge anyway".
- **For him:** the check is computed at his click, so it is slower; the time was not measured.

**What it would not close.** The scope is what the agent declares: a merge asked as `draft` meets no check. And the branch can move between the approval and the run, unless the command names the commit. A sure answer is another one: agents ask for a merge, and Anvil makes it through `prs.merge`. That belongs with the requests to the pilot (step 5).

## Asked of the pilot

1. **Step 0**, as its own fix. Its rows are in `.ctdd/stories/ST-243/step-0.md`. Recommended: **sign them**. Cost: one touch after the update and after moving the store; a copy shows and does nothing, so a trial of an action needs an ordinary throwaway store. Until it is in, no command is run on a copy of the real store, a `.bak` included.
2. **Option A: agreed in principle on 2026-12-22**, with the three conditions above. The limit accepted with it: without a name, a caller still reads every project (work items, waiting messages; the memory from the terminal and HTTP). Closing reads would cost a touch to look at the page. Steps 2 and 3 come back with their own rows.
3. **A merge when the check was not made** (module `diff` off): **agreed on 2026-12-22**, with a reason that is mandatory, recorded and shown before the confirmation, and reserved to the pilot. Its own PR, #653.
4. **The store no one owns yet** (rule 5). Recommended: **yes**. Cost: until the first key, a terminal keeps the rights it has today inside that store, and any local program can become its pilot. Unblocks step 3 without changing how Anvil is installed.
