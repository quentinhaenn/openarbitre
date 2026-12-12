# ST-165: Engine reads for the UI

Light cycle (size M, zone Std). Epic: `.ctdd/cadre/refonte-6-epics.md`, row ST-165.

## Need

The UI reads laws, blocked stories, quota mode and review requests from the engine, not from guesses.

## Acceptance criteria

- AC-1 `law.status {repo}` is read-only and lists, per domain of `<repo>/laws/*.law`: `domain`, `law` (source), `spec` (text, empty when absent), `diagnostics` (`line`, `col`, `code`, `kind` in syntax|sort|resolve|model_check, `message`) from a check-mode compile that writes nothing, `skeleton_lock` (`locked` when a `.ctdd/stories/*/state.json` lock holds the domain's files, else `free`) with `locked_by` story ids, and `verdicts` (`id`, `verdict`, `detail`, `at` unix seconds, `head`).
- AC-2 `law.verify` stores its result, pass or block, per repository (keyed by the repo path); `law.compile` and `law.verify` take an optional `repo` (default: the working directory).
- AC-3 `agents.session.launch` refuses `story_blocked` a story whose `after` stories (`agents.epic.open`) are not finished, naming the open ones.
- AC-4 `agents.limits.show` gains `mode` (`normal`|`economy`|`reserve`) from the router's own `mode` function.
- AC-5 each `prs.list` row gains `review_requested`.

## Tasks

- T-1 law.status, verdict record, `repo` input (`crates/cli/src/wiring/law.rs`).
- T-2 story_blocked (`agents_session.rs`).
- T-3 quota mode (`agents_limit.rs`).
- T-4 review_requested (`prs.rs`).
