# ST-44b: critical targets are read one way, and Settings never wipes them (security fix)

Fix of ST-44 (pilot actions on requests), from an independent audit on 2026-12-07. Light cycle (`docs/decisions/light-cycle.md`) with a security fix's care: the files touched are in zone Full (authorization and presence; not listed in any `zones.toml`), so mutation catch-up is owed (suspended in sprint v4.1).

## Threat

- Asset: the Touch ID proof a critical request needs even while the window is open (ST-36 gate).
- Actor: a corrupted or hand-edited `critical_targets` setting; a pilot who saves the Settings screen blind.
- Hole 1: three readers, two meanings. The executor treats an unreadable setting as critical (ST-37); the deposit and `gesture show` read it as empty. The gate takes `critical` from `show`, so a corrupted setting silently drops the proof.
- Hole 2: the Settings textarea starts empty (the list cannot be read) and Save replaces the whole list: one Save wipes the critical targets.
- Out of scope: the shape of the stored value, the gate's rules, `crates/agents/`.

## Need

One reading of `critical_targets`, used by the deposit, `gesture show` (and the waiting list) and the executor, where unreadable means critical. A read-only action gives the Settings screen the current list; Save stays off until that read succeeded.

## Acceptance criteria

- AC-1 `gesture show` says `critical: true` when the setting is unreadable, so the gate asks the proof.
- AC-2 A deposit with an unreadable setting is critical: a scope other than production is refused `gesture_scope_invalid`; production is accepted.
- AC-3 The executor still treats an unreadable setting as critical (unchanged), through the same reading.
- AC-4 `agents.settings.get` returns the stored list (empty when none) and refuses `settings_invalid` when unreadable; it writes nothing and is hidden from sessions (`pilot_only`, which core ties to `mutating`: RG-STA1-9.1).
- AC-5 Settings prefills the field from that read; Save is off before the read and after a failed read, on after a successful one (an empty list included).
- AC-6 Reading needs the Touch ID window like every pilot action; with the window open the page reads on its own.

## Tasks

- T-1 One reading `Critical` / `critical_targets` in `wiring/agents.rs`; deposit, show, waiting list and executor use it.
- T-2 `agents.settings.get` next to `agents.settings.set` (`agents_pilot.rs`).
- T-3 `settings.ts` (pure: prefill text, Save rule) with unit tests; `Settings.tsx` and `store.tsx` wire it; rebuild `crates/web/dist`.
- T-4 Tests with a corrupted setting on each path; wrong case tried for each.
- T-5 Phase 8 review (`07_review.md`), CI green, PR.
