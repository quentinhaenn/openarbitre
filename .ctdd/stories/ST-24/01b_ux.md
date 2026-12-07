# UX: ST-24, PR check in CI

Two surfaces: the command (`arbitre diff check --base <rev>`, human and `--json`) and the Action's annotations. Same vocabulary as ST-22 and ST-23.

## Command, human output (key: value lines, as ST-22)
A PR that removed the invariant it violates:
```
error: diff check failed: 1 violation, 1 invariant weakened
base: 4f2c9a1…            (full sha)
counts.weakened: 1
counts.changed_files: 3
weakened.invariant: core-no-std
weakened.kind: removed
weakened.detail: removed from .arbitre/invariants.toml; the base version still applies
weakened.violations: 1
violations.at: crates/core/src/money.rs:1:5
…
```
A passing PR with a weakening prints the same lines, exit 0, no `error:` line.

Refusals, one line each, with the fix:
- `base_unreadable` (tool error, exit 3): `cannot read base <rev>: no merge-base with the checked-out code; fetch the history (actions/checkout: fetch-depth: 0)`.
- `base_invalid` (tool error, exit 3; empty or starting with `-`): `base must be a revision, not an option`.

Notes (never failures), in the report `note`: `base invariants file refused (N problems): treated as none` (A-4).

## Alert kinds, in plain words (`weakened.detail`)
| kind | detail |
|---|---|
| `removed` | `removed from .arbitre/invariants.toml; the base version still applies` |
| `loosened` | `loosened (scope narrowed / forbidden entries dropped / rule changed); the base version still applies` |
| `scope_empty` | `matches no code any more (renamed or deleted?); the rule protects nothing` |
| `bypass_added` | `bypass added for <file>; check it by hand` |

The first two always say the base version still applies, so a reader understands why a violation names an invariant the PR deleted.

## Action annotations
- Violation: `::error file=<path>,line=<l>,col=<c>,title=<invariant name>::<description> (<rule>: <found>)`.
- Weakening: `::warning title=Invariant <kind>::<invariant>: <detail>`; the title keeps it distinct from violation errors in the checks tab.
- Tool error (exit 3): one `::error title=diff check::<message>`.
- All message and property text is escaped (`%`, CR, LF; and `:` `,` in properties). Descriptions come from the PR.
- The job log shows arbitre's own output below the annotations, readable without the UI.

## Documentation (`docs/diff-check.md`, new "In CI" section)
Order: a copy-paste workflow (checkout with `fetch-depth: 0`, `uses: <repo>@<sha>`, pinned to a commit, never to the PR head); what the exit codes mean for the job; what a weakening is and why it is a warning; the CONFLIT-17 paragraph first among the caveats; what is and is not network (the check: none; building the binary: crates.io).
