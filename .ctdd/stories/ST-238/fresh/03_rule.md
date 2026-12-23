# ST-238: the rule, simplified after the independent review

Decided by the orchestrator on 2026-12-23. Prevails over "The rule" of `02_study.md` and over `verify-stale-build.md` where they differ.

The review found four ways to a wrong result in the first version: a symbolic link pointed at another file, a clock set back, two checkouts sharing a folder, and a refusal for ever when a test writes in its own crate. The first two come from one shortcut: letting cargo decide after an "ordinary edit". It saved 1 to 3 s out of 10 to 14. It goes.

## Rule

1. **Nothing changed: nothing is built.** Nothing changed means: the record exists and reads, it names this checkout (canonical root), nothing was compiled in the folder since, and every watched file has the recorded content, the recorded canonical path, and a date (its target's, for a link) not earlier than the recorded one.
2. **Anything else: every artefact is aged**, whatever the reason and the dates, so all our crates are built again with rustc's cache kept. No case is left to cargo's judgement.
3. **The folder is removed and built again** only for a changed vendored package or a source dated at or before the aged date (1970-01-01 plus one second).
4. **Only our folder.** A non-empty `law-verify` without cargo's `CACHEDIR.TAG`, or that is a link, is refused `law_unwritable`, untouched. The lock file is opened without emptying it.
5. **After the tests:** a watched file with another content, inode or change time gives `revision_moved`, nothing recorded. So does a check that cannot be done. The folders above a file are no longer compared: any test writing in its own crate changed them.
6. **`<folder>/tmp`**, where tests write, is neither read nor aged.
7. A watched path that cannot be resolved counts as a change (rule 2). Links are followed as the system does, never by removing `..` from the text.
8. One Verify at a time holds the folder; another takes the next. Cargo inherits the lock, so that a Verify that dies does not free it while its cargo still builds.

## Limits, stated

A folder swapped and put back during the run; a rustc that outlives its cargo; a file read by a macro of the registry that does not declare it, or by a build script, outside what git lists; the registry sources; a cargo started by a test, which uses its own build folder. The first simultaneous Verify pays one full build (about a minute).
