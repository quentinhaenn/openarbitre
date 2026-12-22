# ST-225: Review stays responsive while reports are computed

P0 from the pilot's reception of 2026-12-22. Delivered in separate pull requests; this sheet covers PR 1 (light cycle: `serve/mod.rs`, `serve/routes.rs`, `anvil_test.rs` and the interface are `Gen`, `serve/compute.rs` is new and `Std`; no contract change). The engine (PR 2) touches Full files and has its own plan.

## Need

Opening five pull requests one after another made the whole application unavailable. Measured on `main` d28b009d, one report at a time, release build, real pull requests of this repository: a cold `diff.report` takes 6 to 226 s, a warm one 0.1 to 0.4 s. It runs on one of the four HTTP workers, so four cold reports stop every other request. The page also keeps one connection per pending report, and a browser opens at most six per origin.

## Acceptance criteria (PR 1)

- AC-1 `diff.report`, `diff.summary` and `diff.summarize` never run on an HTTP worker: with more of them pending than there are HTTP workers, another action answers at once. Known exception, unchanged: recording a verdict (`diff.review` through `/api/pilot/`) recomputes a summary that is not stored on its worker.
- AC-2 At most two reports or `diff.summarize` run at a time, whatever the number of requests. A third thread takes only `diff.summary`, so a stored summary is read while two reports compute.
- AC-3 The newest waiting request runs first: it is the pull request the pilot is looking at.
- AC-4 Two identical requests (same method, path, origin, presence and body) waiting together run once and both get the answer. A request identical to a **running** one waits for it to end and then runs: it never gets an answer computed before it was sent.
- AC-5 At most eight distinct requests wait; one more answers the oldest with 503 and the document `superseded` (it did not start). The page asks once more, then shows it.
- AC-6 Every rule of the HTTP surface (host, origin, presence, body size, schema) still applies: the compute threads run the same `routes::handle`, and what the host, fetch site, method, origin or size rules refuse is answered before the queue: it waits for nothing and takes nobody's place.
- AC-7 The page has at most one `diff.report` in flight. Selecting another pull request aborts it; the abandoned one goes back to "not read" and is read again when selected.
- AC-7b A request the page abandoned does not run if it had not started: the page names itself in the header `X-Anvil-Page`, and its newest `diff.report` pushes out its waiting ones (answered 503). A closed connection cannot be seen through `tiny_http`. A started one ends, at most two of them, and its comparison is stored for the next opening when every analyzer succeeded. What still runs unseen: at most one waiting report per page left by going back to the list, selecting a pull request already read, closing or reloading; and `diff.summary` or `diff.summarize`, which a page change never drops (all bounded by AC-2 and AC-5).
- AC-8 While a report is computed the page says so with the time elapsed and that the rest of Anvil can be used.

## Tasks

- T-1 `crates/cli/src/serve/compute.rs`: the pure queue and `computes`. Red tests in the file.
- T-2 `serve/mod.rs`: the two compute threads, handing over a request, answering its waiters. Red test in `crates/cli/tests/serve.rs`.
- T-3 `crates/web/ui/src/live.ts`, `api.ts`, `ReviewG3.tsx`: one report in flight, elapsed time. Red tests in `live.test.ts`.

## Left open by the review (low)

- Three summaries that are not stored can fill the three threads until one ends; limiting reads to two would keep one for a report.
- A wrong method on a queued route (`GET /api/diff.report`) gets its 405 from a compute thread, so it can wait.
