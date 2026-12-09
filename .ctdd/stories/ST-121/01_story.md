# ST-121: confirm and repository identity across several repositories (chantier 3, epic 3A)

Audit 2026-12-09 ch.3.2 points 3 and 4. Light cycle does not apply (touches `ops.rs`, a Full zone, and the freshness contract): short full cycle, no 02/03 (one crate pair, memory and its own wiring).

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| 3.2.3 `evidence()` empty map outside the cwd repo | confirmed for multi-repo, partly false for `serve` | `arbitre_memory.rs:501-519`: `cited` keeps only locators of the one repo found (`r == repo`), so a note citing repo B while the cwd is repo A gives `Some(BTreeMap::new())` (`:514` maps `Some`), `confirm` (`arbitre_memory_vocab.rs:~445-461`) sees no absent path and writes an attestation with no print: every path then reads `Missing` in `fresh::to_recheck` (`fresh.rs:79-82`). From `serve` (cwd in no project repo) `here()` gives `(None,None)` so fingerprints are `None` and `confirm` refuses `memory_no_copy`: no corruption, but confirm is unusable there |
| 3.2.4 `set_project` compares by text | confirmed | `ops.rs:124-125` `other.repos.contains(r)` on the stored strings; `/a/x` and `/a/x/` or a symlink get into two projects; `membership::owner` (`membership.rs:20-24`) then finds two owners and returns `None`: every session of that repo becomes unassigned. The canonical test `same_dir` exists only in the wiring (`arbitre_memory.rs:475`) |

## Acceptance criteria
- AC-1 `evidence` returns fingerprints for **every** cited file locator of the project, each read in its own repository (the session's copy for its repo, the cwd copy when it is that repo, the default branch otherwise); when any cited repository cannot be read, `fingerprints` is `None`, never a partial map; so `confirm` refuses `memory_no_copy` instead of writing an empty attestation.
- AC-2 `confirm` from a process whose cwd is outside every repository (`serve`) works when the project's repositories are readable paths (default branch), and says which repository is unreadable when not.
- AC-3 `ops::set_project` takes the repository identity as an injected `same(&str,&str)->bool` (the `membership` pattern); the wiring injects `same_dir` and stores the canonical path of each existing directory. A repository already in another project by identity is refused `memory_repo_taken`, also within one call (`["/a/x", "/a/x/"]` is refused `memory_invalid`).
