# UX — ST-35: the first screen and the launchd setup

Input: `01_story.md`. Taken as given: the single human renderer for the CLI (`path: value` lines, ST-03), the exit-code table, ST-36 will replace the first screen with the pile, so the screen is a **placeholder with a real job**: prove the server, the data and the live update. Native first: a plain HTML table styled by the browser's defaults plus a few lines of CSS (system font, `prefers-color-scheme`), no component library.

## 1. Context of use

| Who | Where | Attention |
|---|---|---|
| Quentin, once | terminal: `arbitre serve install` | high, one-off |
| Quentin, daily (from ST-36) | a pinned tab or Dock app next to the terminal and the editor | low, glance |
| Quentin, when something is wrong | the same tab | high, wants the cause and the fix without opening logs |

Frequency: install once per machine (and after each binary move); the page is opened or glanced at many times a day, so it must load instantly and never need a reload.

## 2. Journeys

**J1. Set up.** `cargo build --release` → `trunk build` (documented in the README) → `arbitre serve install` → prints the address → open it. *Context switch: copying the address; mitigated by printing it as a bare URL line.*

**J2. Look.** Open the tab (or Dock icon) → the list is there. Run `arbitre item add ...` in the terminal → the new line appears without touching the browser. *No context switch beyond looking.*

**J3. Something is wrong.** Tab shows "cannot reach the server" (browser error, server down) → `arbitre serve status`? Not built (YAGNI): the README one-liner is `launchctl print gui/$UID/<label>` and the log path is printed by `install`. The page itself can only help when the server is up (J4).

**J4. Server up, data problem.** The page shows the catalogue's own message in a banner (module not enabled, store unreadable) with the CLI fix it already contains (`run: arbitre module enable --module plan`).

**J5. Undo.** `arbitre serve uninstall` → "removed; the store is untouched".

## 3. `arbitre serve install` (human output)

Same renderer as every command: `key: value` lines, keys alphabetical, nothing printed that carries no information.

```
address: http://localhost:8406
agent: /Users/q/Library/LaunchAgents/dev.openarbitre.serve.plist
interface: /Users/q/Library/Application Support/arbitre/web
log: /Users/q/Library/Logs/arbitre-serve.log
```

Refusals say the fix: `error: the interface is not built: run trunk build in crates/web, then retry` (exit 1). `error: serve install needs macOS; run arbitre serve by hand` on other systems.

## 4. Information hierarchy of the first screen

1. **Items table** (what matters in under 2 s): one row per item, columns in the order the CLI prints them, title first, then type, status, due. Overdue due dates in the warning colour **and** the word "overdue" (colour is not alone).
2. Connection state, small, top right: "live" (dot plus word) or "reconnecting" (the page lost its server: shows within a few seconds of the server stopping).
3. Footer: server address and version (for bug reports). Can disappear later.

Nothing else: no menu, no settings, no dashboard.

## 5. States

| State | What the user sees | What they can do |
|---|---|---|
| Loading | table header and a single line "loading", under 300 ms in practice | nothing needed |
| Empty store | "No items yet. Add one: `arbitre item add ...`" | copy the command |
| Many items (1,000) | table scrolls inside the page; header sticks | browser find |
| Module not enabled / refused read | banner with the catalogue message verbatim | run the quoted command |
| Server unreachable | connection state "reconnecting", last data stays on screen, greyed | wait, or fix the agent |
| Stale | not applicable: the page updates on store change, so stale data only shows with "reconnecting" | |
| Interface files missing | plain page: "The interface is not installed. Run: arbitre serve install" | run it |

## 6. Design options for the first screen

- **A. Static table + live refresh (recommended).** Plain `<table>` from `item list`, refreshed when the server signals a store change. About 150 lines of Leptos plus a few of CSS. Resolves AC-2.1 to 2.4. Sacrifices: no sort, filter or detail.
- **B. Table with sort and filter.** Same plus client state. About 3 times the code; ST-36 replaces the screen anyway. Rejected: the work is thrown away.
- **C. A terminal-like raw dump of the CLI output.** Smallest, but proves nothing about the thin client's typed reads and gives ST-36 nothing to extend. Rejected.

Recommendation: A.

## 7. Verifiable criteria (for the specs)

- The first screen's rows equal `arbitre item list --json` on the same store (same ids, same order).
- After a store change by another process, the row appears within 2 s with no user action.
- An overdue item is marked by text, not only colour.
- An empty store, a refused read and a missing interface each show their distinct message (table above).
- The connection indicator reads "reconnecting" within 5 s of the server stopping and "live" again after it returns, with no reload.
- `serve install` prints exactly four keys (`address`, `agent`, `interface`, `log`), and a second run prints the same four.
- Light and dark colour schemes both keep text contrast at or above 4.5:1.
