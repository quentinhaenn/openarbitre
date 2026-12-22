# Decision ST-35: `arbitre serve`

- Date: 2026-12-05 · Story: ST-35 · Sources: `.ctdd/stories/ST-35/` (specs v3, archi, plan v2), spike S6.
- Status: adopted. Code comments point here; this file holds the *why*.

## Shape

`arbitre serve` is a small blocking HTTP server on `127.0.0.1`, no async runtime. Pure rules (`serve/expose.rs`, `log.rs`, `changes.rs`) and a thin shell (`mod.rs`, `routes.rs`, `watch.rs`). Every call goes through `call::call`, the dispatch the CLI also uses, with `Author::UiUser`, so the result document equals the CLI's `--json` (generic conformance, surface `gui`).

## Why it is built this way

- **Fixed port 8406** (arbitration Q1): bookmarks and the installed app stay valid. `--port 0` exists for tests (any free port, printed on the first line).
- **Store opened per call, never created** (P-12, P-13): the catalogue (enabled modules) is rebuilt from the store on every request, like the CLI does, so a module enabled in a terminal is seen without a restart. A deleted store is an error document, not a crash.
- **Parked requests, not an event stream** (archi 3.3): `GET /api/changes?since=n` is answered when the store's write position moves. `tiny_http` streams only through a blocking `Read`; a parked request is plain data, holds no timer, and at most 8 are kept (the oldest answers `204`, so reloaded tabs cannot lock the live page out).
- **Watcher compares positions** (archi 3.4): a kernel event only wakes a check of `writes_since`. The watcher keeps one connection open for its whole life, so the server's own reads never create or delete `-wal`/`-shm` and cannot signal themselves. Wrong case tried: signalling on any event made `reads_never_signal` fail (reads do touch the store files).
- **Start-up reads the journal once** to learn the head position (P-19). Measured on 1,000 items: see the PR 2 body. A head-position query in `arbitre-sqlite` is the upgrade if a real store makes it too costly (gate G-5).
- **Exposure** (RG-25.15): host check first (DNS rebinding), own `Origin` for writes and for any `/api/` request that carries one, `Sec-Fetch-Site` `same-origin`/`none` only, no write by `GET`, `frame-ancestors 'none'`, `nosniff`, no CORS header ever. Absent `Origin`/`Sec-Fetch-Site` on a read is accepted (curl, old browsers): a local process is outside the threat model.
- **CSP `script-src 'unsafe-inline'`**: `trunk`'s loader is an inline module script; the page renders no markup built from data. Tightened by ST-46: the React build has no inline script, so the CSP is `default-src 'self'; img-src 'self' data:; frame-ancestors 'none'`.
- **`tiny_http` limits**: no header-size cap, connection cap or read timeout. A browser page cannot produce such requests; a local process can. Residual risk, documented, not tested.
- **Refusal log**: one stderr line per refusal (time, rule, method, path cut at 200 bytes, value cut at 100, control characters replaced), at most 1 per second after a burst of 10, at most 1 MiB per run, then one "log full" line. `serve` opens no log file: the agent's `StandardErrorPath` is the file, restarts are throttled to one per 30 s, so growth is bounded.
- **Pilot-only actions**: refused with `presence_required` until ST-36 adds the presence window.
- **Panics** in a handler answer `internal_error` (500) and the worker goes on.
- **Idle**: no timer anywhere; main thread parked on the signal thread (ST-36 may run a run loop on it); documented thread set checked by `idle_threads` (Linux). `serve/refresh.rs` holds only ST-34's in-flight guard (no thread).

## Long analyses (2026-12-22, ST-225)

`diff.report`, `diff.summary` and `diff.summarize` can take minutes on a cold pull request, so the workers only check the HTTP rules and queue them, and three `compute` threads run them, two at most on reports and `diff.summarize`, the third for `diff.summary` reads: newest first (the pull request being looked at), identical waiting requests joined into one run, at most 8 waiting. More workers would not do: four cold reports already held all four, any higher count is filled the same way, and it would not bound how many run at once, drop abandoned ones or choose what runs next.

### What a client sees of it

| | Meaning |
|---|---|
| Request header `X-Anvil-Page` | Optional, any text, read on `/api/diff.report`, `/api/diff.summary` and `/api/diff.summarize` only. A new request with the same value pushes out the ones waiting under it. The page draws a random one at each load and sends it with `diff.report`. It grants nothing: authority is judged on the other headers. |
| 503, JSON error document `superseded` | The request waited and was pushed out, by a newer one of the same page or as the oldest of nine. It never started; asking again is safe. |
| 503, plain text `stopping` | `GET /api/changes` only: the server is stopping or no longer watches the store, so it cannot announce changes. |

## Thresholds

CPU < 0.5 % and RSS < 50 MiB on the Mac (`scripts/local/serve-footprint.sh`, CI-35); 2 voluntary context switches per second on Linux in CI (S6; the first CI run decides whether to tighten).

## Running the server

`arbitre serve` runs it in the foreground; `arbitre serve install` installs it as a per-user launchd agent (macOS). The interface is built with `trunk build` in `crates/web` and installed by `serve install` into `<data>/web/`.
