# ST-243 - One model of identity and authorisation

Study and proposal: documents only. The proposal is `docs/decisions/authorization-model.md`; this sheet holds the need, the evidence and its limits.

## Need

The pilot, 2026-12-22 (translated): "It is becoming time to treat identity and authorisations as a cross-cutting architectural subject. The same difficulties reappear in several independent stories." They came back in ST-37, ST-134, ST-224, ST-238, ST-240 and ST-241, each solved in its own handler.

His principles: a session gains no right by dropping its identity; rights are limited to a project and to the actions granted, revocable and traceable; no right is extended implicitly; the pilot's actions are checked on the server, with presence.

## Acceptance of this study

- AC-1 Every catalogue action and every command that is no action has a row: who may call it on each surface, and where that is decided (`map.md`).
- AC-2 The four threats are named, each with what is prevented, seen, or left to the operating system.
- AC-3 One model, at most two options, one recommendation, the pilot's gestures counted.
- AC-4 Steps from the most dangerous writes, and what each open story keeps.

## The map

`map.py <anvil binary>` writes `map.md`. It reads the catalogue and the role cards from the binary, on a throwaway store.

What it cannot see:

- **what a handler does with the caller.** That is `RULES` in the script, written by hand after reading. The script fails when a rule names an action or a function that is gone; it does not notice a handler whose behaviour changed;
- a file that looks at the caller without the words it searches for (`Principal::`, `.principal`, `is_pilot()`); the author alone, for instance, as in `calendarsync.rs` before it also used the principal;
- whether a file in its list with no rule widens anything: those were read by hand;
- on reads, mark D says that a card does not hold the action, not that its content is sensitive.

## Experiments

2026-12-22, macOS, a copy of the main checkout's release binary. `crates/` differs from `281a4b28` by one Rust file, `serve/refresh.rs`. Throwaway stores, an empty HOME, a stub in place of `claude`, two projects `p` and `q` with one started session each. Mutating actions were called one by one, by hand; only the 69 reads were looped over.

| # | Tried | Result |
|---|---|---|
| E-1 | the 69 reads with an empty input, on each surface | the four unproven ways answer alike (the same error id, wording of input errors aside); a planner session is refused 36 by its card |
| E-2 | `anvil.module.disable` for `diff` | session `role_forbidden`; its name without its token `identity_mismatch`; neither: done. MCP and page headers: accepted. HTTP without headers: `forbidden` |
| E-3 | `agents.usage.ingest` | session `role_forbidden`, and so is `anvil status-line` with a session's environment; no name: 96, then 1, both stored |
| E-4 | launch by a nameless MCP caller at 95% | `quota_reserved`; after its own report of 2%, launched |
| E-5 | session of `p` stops, then resumes with a prompt, the session of `q` | `role_forbidden` twice; without its name, both done, and the stub received the prompt |
| E-6 | `agents.session.send` without a name | `pilot_only` |
| E-7 | `anvil.kg.node.add` in `q` | session of `p` and nameless MCP `kg_scope_forbidden`; terminal and page headers: written |
| E-8 | search of that text | session of `p`, nameless MCP and HTTP without headers: 0; terminal and page headers: 2 |
| E-9 | `plan.add` with a wrong presence secret | written; the same secret on a pilot action: `presence_secret` |
| E-10 | `inbox.propose` by a nameless MCP caller | stored with `proposal_by: pilot` |
| E-11 | `submit` (phase, document, setup), `say`, `plan.set`, `task.set` without a name | refused on the three surfaces |
| E-12 | an ordinary store, then the same with a `sandbox` marker written beside it before `serve` | `sandbox_only`; then a secret is given, and a pilot action passes |
| E-13 | enrolment challenge on a store with no key | given without proof |
| E-14 | `sandbox init --copy-from` the first store, `serve` on the copy, simulated presence, then `agents.session.stop` | accepted for its three sessions; the stub received the three stops. `agents.session.send`: `pending`, delivery not observed |
| E-15 | the orchestrator of `p`, with its token, launches in the repository of `q` | launched |
| E-16 | the work item of a session is abandoned by the (simulated) pilot, then the session writes knowledge | written. `anvil agents` still shows it `running`; the released state was read in the code, not tried |

Read in the code, not tried: the merge with the `diff` module off; a restored backup; `law.verify` outside a declared repository; `agents.gesture.run` by a typed work item name; the unread notices used up by a refused command; `stopped_by`; the behaviour of a real `claude`.
| E-17 | a copy is served and nothing is asked of it for 45 s (three sessions of the original idle, one with a pending message, two of ended items) | the stub received a stop and a resume with the message, and stops for the two others, repeated |
| E-18 | on the copy: approve a gesture waiting in the original, then `agents.gesture.run` | run: the file it writes exists in the repository |
| E-19 | on the copy: `agents.session.stop` then `.resume` with a prompt, on the original's sessions | accepted for the four live ones |
| E-20 | on the copy: `agents.session.launch`, `diff.hook.install` in the original's repository | a new branch and worktree in the real clone; hook installed. Any other store does the same |
| E-21 | a command of the original is running; the copy starts, then interrupts it | the copy marks it lost **in its own records**, then answers `gesture_not_running`; the command goes on, and the original still shows it running |
| E-22 | on the copy: abandon a work item whose session is stopped | the original's working copy stays. By reading: `docker compose down` goes by session id, so it would reach the original's containers |

## Review

An independent Opus review (2026-12-22, by reading) tried to defeat the first version. Three blocking findings, reproduced here as E-14 to E-16, changed the model: rule 6 and step 0, the end of a session's rights, the project check of a launch. It also corrected the System list, the commands without a page button, the threat table, the quota rule, the restore mark, the reason to come back to option B, and three rows of the map. 

Second read by the same reviewer, on one question: do rule 5, rule 6 or `System` open something? Yes, as then written: rule 6 stopped at the first key, which any program can enrol; "the default store" follows `HOME`; "started by that store" cannot be read from copied records; a worktree in the temporary folder shares its clone's hooks; a second server runs the System writes. Rules 5 and 6 were rewritten on where a session's working copy lies, and the rest is named as a limit. That last rewrite was not read again.

It could not defeat: the page's terminal, the executor's tickets, a wrong token, knowledge written across projects by a proven session, calls from one action to another.

## Not done

No product code, no build, no cargo. The real store and the running service were not touched. The sizes of the steps are judgments, not measures.
