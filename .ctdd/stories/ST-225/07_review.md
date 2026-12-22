# ST-225 review (PR 1)

Independent Opus reviewer, read-only, correctness and over-engineering, 2026-12-22, commit `82dc99ee`. By reading only: no test, build or browser was run.

## Final verdict: APPROVED at `36f0e8f8` (see "Second pass")

## First pass (`82dc99ee`): CHANGES REQUESTED

The queue itself is correct. H1 and M1 to M3 are to be fixed before merge; the lows are at the author's choice.

## High

### H1 A request is queued before any authority check (AC-6)
`crates/cli/src/serve/mod.rs:324-340`; the checks are in `routes::handle` (`routes.rs:205` on), called only by the compute thread.

- **Case**: two cold reports run and the pilot's third one waits. Another site sends eight `fetch('http://localhost:8406/api/diff.report?n=1..8', {method: 'POST', mode: 'no-cors'})` (`localhost` and `127.0.0.1` each allow six connections). The keys are distinct, so the eighth pushes out the pilot's request, which gets 503. The refusals themselves are answered and logged only when a compute thread is free, minutes later. A browser that asks before a public site reaches the local network reduces this; the server must not rely on it.
- The same holds for a wrong `Host`, a method that is not allowed (`OPTIONS` and `DELETE` are queued too) and a declared body over the limit. That last one was refused with 413 without reading; now a worker first reads up to 1 MiB, or waits for bytes that never come.
- **Fix**: move the host, `Sec-Fetch-Site`, method and origin checks of `handle` into one function returning `Option<Reply>`; `handle` calls it, and `serve_one` calls it before reading the body and queueing. Refuse there too what `expose::body_ok` refuses.
- **Test**: with git held, two reports running and one waiting, send nine foreign requests: each gets 403 at once, and the waiting one is still answered 200.

## Medium

### M1 Reading a stored summary now waits for the cold reports
`compute.rs:20-25`; readers: `useGate` (`GateReads.tsx:22`, used at `ReviewG3.tsx:501`) and `Review.tsx:135`.

- **Case**: open #1 and #2 (cold, both run), then #3, already read. Its report shows, but its verdicts come from `diff.summary`, a store read when the summary is stored (`wiring/diff.rs`, `summary`), which waits until #1 or #2 ends: up to minutes. Likewise the re-read after a verdict is recorded: the old state stays on screen.
- These reads carry no page id and are not aborted (`alive = false` only), so each pull request visited leaves one waiting; they can also push out a waiting `diff.summarize`.
- **Fix**: a third compute thread that takes only `diff.summary`, or never let reports hold both threads. Taking `diff.summary` out of `computes` is the smallest diff, but a summary that is not stored would again hold a worker.

### M2 The 503 is shown as an answer the page does not understand
`mod.rs:338` sends plain text; `api.ts` `parse` turns it into `unexpected`.

- **Case**: the oldest of nine waiting requests is a `diff.summarize`: the pilot reads "The server answered something this page does not understand", not that nothing ran and it can be asked again.
- **Fix**: `document_reply(Kind::Write, 503, &Err(ActionError::tool_error("superseded", "...not started, ask again")))`.

### M3 Arrival order can drop the wanted report
`mod.rs:325-339`, `compute.rs` `push`.

- **Case**: the page aborts A and sends B at once. The requests are on two connections and handled by two workers; if B's worker takes the queue lock first, A arrives as "newest" and pushes out B. The pull request on screen gets the 503 and shows as refused until "Read again". The window is narrow; it widens when the workers are busy.
- **Fix**: in `loadReport`, on `superseded` while not aborted, ask once more. Or send an increasing number with the page id and ignore a lower one.

## Low

- **L1 Pipelined requests can block both compute threads for good.** `mod.rs:392-394`. In `tiny_http` a response waits for the earlier ones of its connection (`util/sequential.rs`). Five distinct reports pipelined on one connection: two run, then the newest, 5 and 4, each block on writing while 3 is still in the queue. Only a push-out of 3 frees them. Browsers do not pipeline, so this needs a raw local client. There is no write timeout either: a client that does not read holds its thread. Fix: a `ponytail:` comment naming it, or answer from a short-lived thread.
- **L2 A late `onDone` aborts the current report.** `ReviewG3.tsx:649`. Compute the summary of A, select B, A's summary ends: `loadReport(A)` aborts B, then the effect asks for B again and aborts A. The end state is right, but A may have started for nothing. Fix: call it only if `loc` is still selected.
- **L3 A read error passes a truncated body.** `mod.rs:330-334`. A chunked body holding a whole JSON object and then a broken chunk was refused with 413; it is now run. Fix: answer 413 on the error.
- **L4 "Its comparison is stored" (AC-7b) is not always true.** `diff_read.rs` `report` stores only when every analyzer is `Ok`. Otherwise coming back to an abandoned running report computes it cold twice. Correct the sentence.
- **L5 AC-1 has an exception.** `gate.rs:253,410`: a `diff.review` through the pilot route recomputes `diff.summarize` on an HTTP worker. Say so in the story.
- **L6** `state.json` still says `in_progress` for the three tasks.

## Tests

- `a_foreign_origin_is_refused_for_a_report_too` passes with H1 present: it runs with an idle queue.
- Nothing through HTTP covers the ninth request, 405 or 413 on a queued route, or `diff.summary` and `diff.summarize`. No test covers the `!ls` dependency (`ReviewG3.tsx:673`) or the elapsed time (AC-8).
- Timing: `reports_a_page_abandoned...` relies on 60 ms between sends for request 12 to be the newest; under load 11 can arrive after it and `!dropped[11]` fails. Wait for each send to have its effect (a 503 for the previous one) instead. The client's 10 s read timeout also runs while git is held.

## What remains computed after an abort

- **Started**: always ends; at most two at a time. Two abandoned cold reports therefore delay the wanted one until the first ends.
- **Waiting**: dropped only when the same page load sends another `diff.report`. It still runs when the pilot goes back to the list or to another screen, selects a pull request already read (no request is sent, and the page does not abort: AC-7 read literally is not met), closes the tab, or reloads (new page id).
- **No page id**: `diff.summary`, `diff.summarize` and other clients are never dropped, except as the oldest of nine.

So report requests from one page do not pile up: at most one waits, beside the two running. Everything together is bounded at eight waiting.

## Over-engineering

- `mod.rs:328`: shrink: the page sends the header with `diff.report` only; drop the `.filter(...)`.
- `ReviewG3.tsx:646`: delete: `key={ls.since}`; a negative elapsed time already shows nothing.

net: -2 lines possible.

## Checked and sound

- **Key**: holds everything `handle` reads (method, URL, hosts, origins, fetch sites, presence, length, body). An unauthorised caller cannot join an authorised answer. The presence secret is judged when the request runs: a window closed meanwhile only lowers the principal.
- **URLs**: a trailing slash, an encoded dot and `/api/pilot/...` are not queued and get the same answer as before; a query string is queued.
- **Panic**: `contain` wraps the action, so the thread survives, `finish` runs and the waiters get the 500. A panic outside it (`eprint!` on a closed standard error, for instance) would end the thread and leave its key running; `worker` has the same weakness.
- **Wake-ups**: `take` runs under the lock before each wait, and `finish` is followed by `notify_all`: none is lost. The queue lock is not held while computing or sending.
- **Starvation**: newest-first can delay an old request without limit in time, but only eight wait and the oldest is answered 503.
- **Exit**: `process::exit` during a computation, as before; waiting connections close without an answer.
- **Memory**: about 12 MiB of bodies at most (eight waiting, two running and their copies). Joined waiters are not bounded, as connections were not before.
- **Response headers**: same `Reply`, same `send`; a joined refusal is logged once.
- **Page**: an aborted call never writes its state, even when its answer arrives late; an old head is announced by the "head moved" note; coming back to an aborted pull request reads it again. `crypto.randomUUID` exists on `http://localhost` and `http://127.0.0.1`, the only hosts served.

## Not checked

Tests, clippy and build (another build was running); the real size of M3's window; a live browser, including its local network prompt; the measured durations of the story; the thread count test, which is Linux only.

## Second pass (`36f0e8f8`): APPROVED

Only the fixes were read; again by reading only, no test was run.

| Finding | Outcome |
|---|---|
| H1 | closed: `routes::refusal`, the declared size and the body read all come before `push`; the test holds git and sends nine foreign requests while a report waits |
| M1 | closed for a stored summary while reports compute (see R1 for the limit) |
| M2 | closed: `superseded` document, shown with its message by the report, the summary and `ComputeSummary` |
| M3 | closed: one more request, which in turn pushes out the late one; an abort between the two sends nothing |
| L1, L4, L5 | stated in the code or the story |
| L2 | closed; A then stays "refused" until "Read again", which is acceptable |
| L3 | closed: 413 |
| L6 | open: `state.json` is unchanged |
| Over-engineering, tests | done; the 60 ms order is replaced by waiting for each 503 |

Other routes: `refusal` keeps the order (host, fetch site, method, origin), statuses, texts, headers and logged values of the old code, and `too_large` those of the two 413; the answers are the same bytes. On the queued routes only, an oversized body is now refused before the action is looked up, and for a `GET` too.

Methods: `GET` on `diff.report` or `diff.summarize` and `POST` on `diff.summary` still get 405, from a compute thread (R2).

### Left, none blocking

- **R1 (low) Summaries can hold all three threads.** `compute.rs` `take` limits the analyses, not the reads. `diff.summary` does not store what it computes and the page does not abort it, so visiting three read pull requests without a stored summary runs three computations, and the next report, or a stored summary, waits for one to end. Acceptable: at most three run, and no HTTP worker is held. Limiting reads to two as well would always leave a thread to a report. "The third for `diff.summary` reads" in the decision record is true of reports, not of reads.
- **R2 (low) A 405 for the wrong read or write method still queues**, so it can wait and take a place. It needs a caller that passes the origin rules: the page itself, a local client, or a browser that sends no `Sec-Fetch-Site`. Fix: check the method of the route in `enqueue`.
- **R3 (low) AC-7b's list of what still runs is short of two cases**: selecting a pull request already read (no abort is sent), and `diff.summary` or `diff.summarize`, never dropped by a page change.
