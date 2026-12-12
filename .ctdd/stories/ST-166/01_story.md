# ST-166: UI contracts and transport

Light cycle, zone Std. Epic: `.ctdd/cadre/refonte-6-epics.md` (row ST-166, rule R-UI-7). Earlier test ideas: ST-150 T-1..T-3, ST-151.

## Need
Since chantier 5 a write without the window secret is `LocalCli` and `pilot_only` actions are refused; `seen.version` is a decimal string; terminal `out` is a long poll. The page must follow, and every input it sends must be checkable against the action catalogue.

## Acceptance criteria
1. `callOf(url, init)` reads a call (action, input, route read|post|pilot) from a request; `observe(f)` sees every call.
2. `X-Arbitre-Presence` is sent on every call while the window is open (reads included).
3. `src/pilotWrites.ts` lists the pilot-only calls (reads included: `agents.settings.get`, `agents.orchestrator.thread`, `agents.session.send`, `agents.settings.tier`, `agents.role.unset`, `diff.review`, `prs.merge`, `plan.blocks.apply`); `read`/`post` of a listed action go through `/api/pilot/<action>` with body `{input}`.
4. `seen.version` is the canonical decimal string (up to u64::MAX), never a `Number`; a card without fingerprint sends nothing (no `?? ''`).
5. `validate` survives a throwing write or mark; `SetupPanel` opens the Touch ID window before writing and unlocks in `finally`.
6. `xtermCsp` can be undone (`restoreStyles`); a Google connection still running or finished when the page returns is resumed and reported once.
7. Terminal `out` sends `{from, wait: 25000}`; the loop keeps running when the dock is hidden.
8. The inputs of the UI builders, dumped sorted and deduplicated, equal the committed fixture `crates/web/ui/ui-inputs.json` (a Rust test reading it comes later).

## Tasks
T-1..T-8, see `04_plan.md`.
