# ST-209: `law.compile` keeps to declared repositories, `law.status` refuses a partial checkout

Light sheet. Two follow-ups of #510. The fix of `law.compile` is authorised by the pilot; its contract line and that of `law.status` are to be signed before the merge.

## Need

- `law.compile` writes `laws/*.spec` in any directory it is given, whoever calls. `law.verify`, which only runs tests there, is held to declared repositories.
- `law.status` reads what is on disk. With a sparse checkout, a hidden law disappears from the answer and hidden code makes its names look unresolved. `law.verify`, `law.check` and `law.compile` refuse such a checkout.

## Acceptance criteria

- AC-1 `law.compile` follows the repository rule of `law.verify` for every caller, with or without `check`. A refusal is `repo_not_declared` and nothing is written.
- AC-2 It runs on the top level that was checked. Without `repo`, the current directory is held to the same rule.
- AC-3 The local command line keeps no limit.
- AC-4 `law.status` refuses `repository_unreadable` when a sparse checkout hides a file the law compiler reads, and names it. A hidden document changes nothing, nor does hidden code in a repository without a law.
- AC-5 `law.compile` writes through no symbolic link: `laws/` or a `.spec` that is one is refused `law_unwritable`, and nothing is written.

## Tasks

- T-1 `repo::declared`: the rule covers both actions. Existing helper: `verifiable`.
- T-2 `status` in `law.rs` lists the files with `listed`, like the three others.

## Known consequence

Conformance check 7 calls `law.compile` from this checkout through the command line and through MCP, and expects the same answer. With AC-1 and AC-3 the two differ, as they already do for `law.verify`, which the check leaves out (`runs_tests`). `crates/cli/tests/conformance.rs` is frozen test tooling: the exception is the pilot's.
