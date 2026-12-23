# ST-238: the rule, simplified after the independent review

Decided by the orchestrator on 2026-12-23. Prevails over "The rule" of `02_study.md` and over `verify-stale-build.md` where they differ.

The review found four ways to a wrong result in the first version: a symbolic link pointed at another file, a clock set back, two checkouts sharing a folder, and a refusal for ever when a test writes in its own crate. The first two come from one shortcut: letting cargo decide after an "ordinary edit". It saved 1 to 3 s out of 10 to 14. It goes.

## Rule

1. **Nothing changed: nothing is built.** Nothing changed means: the record exists and reads, it names this checkout (canonical root), nothing was compiled in the folder since, and every watched file has the recorded content, the recorded canonical path, and a date (its target's, for a link) not earlier than the recorded one.
2. **Anything else: every artefact is aged**, whatever the reason and the dates, so all our crates are built again with rustc's cache kept. No case is left to cargo's judgement.
3. **The folder is removed and built again** only for a changed vendored package or a source, present, dated at or before the aged date (1970-01-01 plus one second). A file deleted or renamed is a change like any other (rule 2): aged, never removed; and the run after it builds nothing.
4. **Only our folder.** A non-empty `law-verify` without cargo's `CACHEDIR.TAG`, or that is a link, is refused `law_unwritable`, untouched. The lock file is opened without emptying it.
5. **After the tests**, two outcomes. A file **the compiler read** whose content or resolved path is another one, or that cannot be checked: `revision_moved`, nothing recorded. **Anything else touched** (a file the compiler does not read; the same bytes with a new date): this check lets the verdict stand, leaves the file out of the record, and the next run builds again. The older check of the revision still applies: a file git lists or does not ignore that changes during the run gives `revision_moved`, whatever the compiler read. A file the compiler read that was not watched before the build, and that changed since the build began (its own change time, or its link's), is `revision_moved` too.
6. **`<folder>/tmp`**, where tests write, is neither read nor aged.
7. A watched path that cannot be resolved counts as a change (rule 2). Links are followed as the system does, never by removing `..` from the text.
8. One Verify at a time holds the folder; another takes the next. Cargo inherits the lock, so that a Verify that dies does not free it while its cargo still builds.

## Limits, stated

A file or a folder changed and put back during the run; `target/` deleted during a run; a disk whose clock is behind; a program left running by a test, which keeps the folder held (the next Verify then takes another one); a rustc that outlives its cargo; a file read by a macro of the registry that does not declare it, or by a build script, outside what git lists; the registry sources; a cargo started by a test, which uses its own build folder. The first simultaneous Verify pays one full build (about a minute).
