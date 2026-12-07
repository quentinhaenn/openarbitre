# Architectural framing: ST-61, Execution outcome in the request

## Codebase perimeter

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/agents/src/pilot.rs` | `Outcome` codec (three keys) | `cause`, `code` read | Extend: two optional fields, lenient decode |
| `crates/agents/src/exec.rs` | writes `last_outcome` | none | Untouched (it already writes `cause`, `code`) |
| `crates/agents/src/reply.rs` | `reading`, `mark_lost` | none | Untouched; `agents.reply` descriptor keeps three keys |
| `crates/cli/src/wiring/agents_reply.rs` | `agents.gesture.show` | emits `outcome`, `run_lost` | Extend descriptor and body |
| `crates/web/ui/src/card.ts` | card model, status words | run state, words, actions | Extend (pure functions) |
| `crates/web/ui/src/store.tsx` | pilot calls | `checkLive` | Add one callback |
| `crates/web/ui/src/screens/{Panel,Needs}.tsx` | panel, rows | banner, row line and verb | Modify |
| `crates/web/ui/src/greyed.ts` | greyed parts | `askCheck` | Add one entry |

`crates/agents` touched: `src/pilot.rs` only (plus its tests). The parallel epic-2 work (ST-70 server, ST-52 PR 3) does not edit `pilot.rs` `Outcome` (checked at `origin/main`); a conflict would be a few lines.

## Patterns respected
- Rules pure in `arbitre-agents`, read-only wiring in `agents_reply.rs`: `show` already builds `Facts` and calls `mark_lost(is_lost)`; it keeps the `lost` boolean instead of discarding it.
- The page derives its words from the document (`toCard`); no new fetch, no new action. `checkLive` uses `post` like `recheck` does (`/api/<action>`, not the pilot route).
- Optional output keys pushed only when present (as `authorized_at`, `executing_since`).

## Interfaces
- `agents.gesture.show` output: new optional `outcome` object {`result`, `at`, `copy_changed`, `cause?`, `code?`}, new optional `run_lost` boolean (true only). Additive; the frozen contract list (CONTRIBUTING) is checked in T-1: the show descriptor is an interface of the session tools only if listed there.
- `card.ts`: `RunState = 'running'|'done'|'failed'|'unknown'`, `runOf(...)` pure, `Card.run`, `Card.outcome`, `causeWords`.

## DDD classification

| Component | Zone | Rigor |
|---|---|---|
| `Outcome` codec, `show` | Std | Standard |
| `runOf`, words, actions (page) | Gen (decides nothing, hides actions only) | Direct, tested because the rule is literal |
| Nothing writes an outcome or an authorization | n/a | Full not triggered |

Plan v4.3 gave this story the full cycle (it reads the executor's result); the files stay Std/Gen because nothing here authorizes or runs.

## Constraints
- Backward compatible: records with three keys decode; older pages ignore the new keys.
- No presence, no Touch ID, no new pilot action (A-1).
- "Check live state" cannot probe a deploy target: said in the UI.
- Mutation catch-up files (suspended gate): `crates/agents/src/pilot.rs`, `crates/cli/src/wiring/agents_reply.rs`.

## Anti-patterns seen
- `mark_lost` only edits the `next` sentence: a lost run is invisible to anything but a reading session. Used as is; the bool comes from the same `is_lost` call.
- `agents.reply` has its own `outcome` object without `cause`: left alone (session side, no need).
