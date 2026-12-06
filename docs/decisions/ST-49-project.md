# Decision ST-49: the project of a request or a session is derived at reading

- Date: 2026-12-06 · Story: ST-49 · Sources: `.ctdd/stories/ST-49/` (specs, archi, plan, arbitrations A-1 to A-8, all accepted as recommended).
- Status: adopted. Foundation amendment by addition: command word `project`, action `arbitre.project.list`.

## Decision

`arbitre.project.list` computes, when it runs, the project of every waiting request and every started session from the repository each one carries, and returns buckets with counts, ids and the basis. No `project` field is written on requests, sessions or items. The rule is pure (`arbitre_memory::membership`: `owner`, `partition`); the wiring (`arbitre_project.rs`) reads the facts through two accessors that `gesture list` and `session list` also use, and passes the identity of two repositories (`same_dir`, canonical path, ST-42) as a closure.

## Why derived, not stored

A stored field needs either a port in the frozen core so a module can resolve a repository, or a resolver injected into `Agents`; it goes stale when the pilot moves a repository between projects; and requests and sessions created before the story would need a migration. Derived at reading costs one pass over the open requests and the sessions and none of that. What it gives up: "which project was this request in when asked" is not kept; no story needs it (ST-54 stores its own context as text at capture).

## Attribution rules

First rule that matches wins, even without an owner (no fall-through): a request of a verified session follows that session's repository (`proven`); a request that names an existing session (every report point) follows that session's repository (`declared`); otherwise the `repo` text the depositor wrote (`declared`). Two projects matching a repository give no owner; nothing is guessed from folder names. Attribution never feeds authorization: a depositor can choose where its request is listed, not what it may do.

## Cost

Constant number of store reads (projects, items, gesture records, session records, settings), repository identity checked once per distinct pair of texts. Measured in release on the developer machine, 2026-12-06: 300 waiting requests and 50 sessions, whole `arbitre project list` process with start-up, **50 ms** (threshold 100 ms). Run: `cargo test --release -p arbitre --test project -- --ignored --nocapture`.

## Known limits

- `memory project set` compares entries as text, so `/w/a` and `/w/a/` can sit in two projects; the reader then shows the repository as `unassigned`. A follow-up makes `project set` compare canonical paths and adds remove and rename (A-8).
- A work item the pilot adds by hand has no repository, so no project (A-7).
- An unlaunched caller reads every bucket, like `gesture list` and `memory project list` already allow (delivery, not secrecy).
