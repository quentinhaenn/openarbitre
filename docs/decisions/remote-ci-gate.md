# Decision: GitHub CI is the gate, local checks are scoped

- Date: 2026-12-07 · Decided by Quentin · Rule: `AGENTS.md`, "Git and PRs".

## Context

The rule "push only a state green under `scripts/ci.sh` locally" was written for one session. On 2026-12-07 four background sessions and their subagents ran it at once on one Mac: load average 13.8 on 12 cores, 26 `cargo`/`rustc` processes, about 50 `scripts/ci.sh` processes. Each local run slowed every other one; local CI became the bottleneck of the sprint.

## Decision

- Locally, before a push: only the checks of what the change touches (format, clippy and tests of the touched crates; `npm test` and the dist rebuild for the interface).
- The full `scripts/ci.sh` runs as the GitHub `ci` check, off the machine and in parallel. It gates the merge: nothing merges red.
- Local `scripts/ci.sh` stays for what GitHub cannot run (local measures such as the `serve` footprint, live runs) or when a session is alone on the machine.

## Consequences

More PRs may go red on GitHub before turning green; harmless, since merges wait for green. The judge and its labels are unchanged.
