# Requirements — ST-35: `arbitre serve` and the local PWA (server, exposure, performance guard)

Sources: `.ctdd/cadre/04_plan.md` v4.1 § ST-35, § "Règles partagées", § Collisions (`arbitre/serve/`, `main.rs`, `gui.rs`, `crates/cli/Cargo.toml`), § A-1, A-2, A-7, § "Gestes réservés à Quentin" (CI-35); `.ctdd/cadre/01_story.md` US-3, US-4, US-25 (AC-25.10) and every "Arbitrages de Quentin" section; `.ctdd/cadre/02_specs.md` RG-25.12, RG-25.15 (INV-166), matrix US-25 rows 27 to 29; `.ctdd/cadre/03_archi.md` "Extension du 2026-12-05" (items 9, 10, 12; Q-A1, Q-A2 and their arbitrations); `.ctdd/spikes/S6.md` (idle cost, thresholds, dependencies, favicon routes); merged code (ST-A1 PR 1 and 2: `pilot_only`, `Author::UiUser`, `check_pilot`, `Forge`, workspace dependencies; ST-05 `arbitre-plan`; ST-22 `arbitre-diff`).

Names follow the `CONTRIBUTING.md` glossary. New terms:

| Spec term (French) | Code name |
|---|---|
| serveur local de l'interface | `serve` (`arbitre serve`) |
| adresse de bouclage | loopback address (`127.0.0.1`) |
| garde de performance | performance guard |
| agent launchd | launchd agent (`serve install`) |

## Context
The pilot's authorisation surface is the local interface (arbitration of 2026-12-05): the desktop PWA is a thin client of `arbitre serve`, which runs permanently on the user's Mac as a launchd agent. ST-35 builds that foundation and nothing on top of it: the server, the first screen, its exposure rules (a web page open in the same browser must not be able to drive it) and a performance guard (a permanent process that must never weigh on the machine). It has no value alone: the pilot's pile and actions arrive with ST-36.

## Target users
- **Solo user / pilot** (Quentin): installs the agent once, then opens the page in a browser, from the Dock or a tab.
- **A web page open in the pilot's browser** (hostile or just curious): must get nothing.
- **Lane U agents** (ST-36, ST-34): add routes and refresh loops on top of this server.
- **Lane A agent** (ST-38a): later adds one line in `serve/refresh.rs`.

## User Stories

### US-1: Reach the interface at a stable local address
**As a** pilot, **I want** to open one fixed local address and see the interface, **so that** I never start anything by hand (Q-A1, Q-A2).

**Acceptance Criteria:**
- [ ] AC-1.1: With the agent installed and the user logged in, opening `http://localhost:<port>` shows the first screen, without any command typed.
- [ ] AC-1.2: The address is fixed across restarts. The default port is the one S6 tested; one option changes it (recorded in the installed agent).
- [ ] AC-1.3: The server listens on `127.0.0.1` only. A connection to the Mac's network address is refused.
- [ ] AC-1.4: If the port is taken, `arbitre serve` stops with an explicit message naming the port; it never picks another one silently.
- [ ] AC-1.5: `arbitre serve` run by hand serves the same interface and stops on Ctrl+C.

**Nominal cases:**
- The user logs in; the agent starts; a browser tab on the address shows the first screen.

**Identified edge cases:**
- Store missing or unreadable at start: stops with the CLI's message and exit code (no half-started server).
- Interface files not installed: the server starts and the first screen says how to install them (never a blank page).

### US-2: See the catalogue's reads on the first screen
**As a** pilot, **I want** the first screen to list my items (the result of `arbitre item list`), **so that** I can see the interface works on my real data (AC-3.1).

**Acceptance Criteria:**
- [ ] AC-2.1: The first screen shows the same items as `arbitre item list` on the same store, with the same fields.
- [ ] AC-2.2: An empty store shows an empty-state sentence, not an empty table.
- [ ] AC-2.3: A read refused by the catalogue (module not enabled) shows the catalogue's message.
- [ ] AC-2.4: When another process (the CLI) changes the store, the open page shows it within 2 s, with no reload and no periodic request while nothing changes.
- [ ] AC-2.5: Every catalogue action is reachable through the server with the same result as the CLI (same code, same document): the GUI surface joins the generic parity test (A-2).

**Nominal cases:**
- The user runs `arbitre item list` in a terminal and sees the same lines as on the page; adds an item in the terminal; the page shows it.

**Identified edge cases:**
- Store busy (a writer holds the lock): the read waits within the existing wait, then answers with the CLI's error.
- Store file replaced or deleted while running: the page shows the error; the server keeps running.

### US-3: Be unreachable from web pages
**As a** pilot, **I want** the server to ignore every request not coming from its own page, **so that** no web page I visit can read or write through it (RG-25.15, INV-166).

**Acceptance Criteria:**
- [ ] AC-3.1: A request whose `Host` is not `localhost:<port>` or `127.0.0.1:<port>` is refused (DNS rebinding), whatever the method.
- [ ] AC-3.2: A write request whose `Origin` is not the interface's own origin, or is absent, is refused.
- [ ] AC-3.3: No `GET` writes: every mutating action is refused on `GET`, whatever its path or query.
- [ ] AC-3.4: Every page carries `frame-ancestors 'none'`: another origin cannot frame it.
- [ ] AC-3.5: Pilot-only actions are refused in ST-35 with a message saying the presence proof comes with ST-36; nothing is executed.
- [ ] AC-3.6: Each refusal is logged on one line (what, why, no request body) in a log that cannot grow without bound.
- [ ] AC-3.7: Cross-origin reads are not answered: no CORS header is ever sent.

**Nominal cases:**
- A page on another site runs `fetch("http://localhost:<port>/api/...", {method: "POST"})`: refused, logged.

**Identified edge cases:**
- `Host: localhost.evil.test:<port>`, `Host` with another port, upper-case `Host`, a missing `Host`: refuse unless it is an exact loopback form (case-insensitive).
- `Origin: null` (sandboxed frame): refused on writes.
- Oversized request or body, slow client: refused or cut within a bound; the server stays responsive for the others.

### US-4: Keep the Mac quiet
**As a** pilot, **I want** a permanent server that costs nothing at rest, **so that** it never slows the machine or the battery (Q-A2 arbitration).

**Acceptance Criteria:**
- [ ] AC-4.1: At rest (no request, no store change), the process owns no timer that fires: no polling loop, no heartbeat. Store changes are learned from file events.
- [ ] AC-4.2: Linux CI, 60 s at rest: voluntary context switches summed over all threads stay under the S6 threshold (at most 2 per second, tightened after the first CI run); a 100 ms loop added on purpose makes the check fail.
- [ ] AC-4.3: On the Mac, 10 min at rest: average CPU under 0.5 % and resident memory under 50 MiB, measured by a local script, result pasted in the PR (S6 measured 0 % and 8.5 MiB).
- [ ] AC-4.4: The launchd agent is declared `ProcessType = Background`, restarts after a crash, and is throttled so a persistent failure cannot loop at full speed.
- [ ] AC-4.5: Memory stays bounded under load: concurrent connections, request size and handling time are capped; at the cap the server answers a refusal.
- [ ] AC-4.6: No heavy work runs at rest; in ST-35 there is none, and `serve/refresh.rs` is born empty with the rule that a loop added later is bounded and event- or demand-driven.

### US-5: Install and remove the agent in one command
**As a** pilot, **I want** `arbitre serve install` and `uninstall`, **so that** setting up or undoing the permanent server is one command each (Q-A2).

**Acceptance Criteria:**
- [ ] AC-5.1: `serve install` copies the built interface into the data directory, writes the launchd agent file for the current user, loads it, and prints the address.
- [ ] AC-5.2: Running `install` twice leaves one working agent (idempotent); it reloads the new files and binary path.
- [ ] AC-5.3: `serve uninstall` unloads and removes the agent file and leaves the store and the interface files in place.
- [ ] AC-5.4: `install` refuses on a non-macOS system with a clear message (running by hand stays possible).
- [ ] AC-5.5: `install` writes nothing outside the user's own directories and never asks for administrator rights.

**Identified edge cases:**
- Interface not built: `install` refuses and says which command to run first.
- Binary moved after install: the next `install` repairs it; the agent file records the absolute path.

### US-6: Install the interface as an app
**As a** pilot, **I want** the page to be installable (Dock, own window, icon), **so that** it feels like an app and the browser stops asking for icons.

**Acceptance Criteria:**
- [ ] AC-6.1: The page declares a name, an icon and a standalone display; the favicon and touch-icon routes answer.
- [ ] AC-6.2: No offline mode: with the server stopped, the app shows the browser's own error (thin client; offline comes with the phone).

## Global business rules
- The server is a transport and a shell: all logic lives in the foundation and the modules; `serve` routes calls to the catalogue and holds no business rule (AGENTS.md).
- A write is only ever an explicit `POST` carrying a catalogue action name; reads are `GET`.
- A refusal is explicit and logged; nothing is silently dropped.
- The interface is the only surface that may carry `Author::UiUser`.

## Out of scope
- The pile view, the current gesture, the "go" screens, the presence window, WebAuthn, screen-lock detection (ST-36).
- The source-reading loop and every refresh loop (ST-34, ST-36, ST-38a): only the empty `serve/refresh.rs`.
- Offline mode, replica storage, relay, phone (after V1).
- Remote access, TLS, authentication of the page beyond RG-25.15 (a local process of the same account is the residual risk, RG-25.15).
- Embedding the interface in the binary (plan decision, `ponytail:`).
- Windows and Linux agents; Linux runs the server by hand and in CI.

## Assumptions
- [HYPOTHESIS] Default port is the S6 one (8406) (Q1).
- [HYPOTHESIS] Refusals are logged to the agent's standard error file, size-capped (AC-3.6); no new store record.
- [HYPOTHESIS] The first screen is a plain list, not the pile (ST-36 replaces it).

## Open questions
- Q1: the default port.
- Q2: whether the page is installable in V1 (US-6) or a plain tab only.
