# ST-205: architecture (reduced scope)

Two pure files, one screen, one style section. No new dependency, no context, no port, no sample-data mode in the product.

| File | Role |
|---|---|
| `src/lawMode.ts` (new) | `KEYWORDS`, `lexLine`, `rulesOf` |
| `src/laws.ts` (extended) | reading of `law.status` (today's shape and #510's, by the presence of its fields), findings, copies, results, sentences |
| `src/screens/Laws.tsx` (rewritten) | list, rule page, source, the copy's reads; the Compile/Verify calls stay as they are |
| `src/g3.css` | one `/* laws */` section; existing classes first (`lp`, `li`, `fr`, `folio leaf`, `hero`, `code`, `ln`, `seal`) |
| `render/laws.mjs` (new) | browser journey on the built page, service stubbed as in `review-live.mjs` |

Deleted with their tests: `lawLines` and `modelCheck` in PR 1, `resolutionTable` in PR 2.

## Reads

| What | Call | When |
|---|---|---|
| Current laws | `law.status {repo}` through `useRead` | per repository in scope, as today |
| Copies (PR 2) | `agents.session.list` through `useRead` | with the page; module off: the page says that copies cannot be listed |
| Text and results of a copy (PR 2) | `law.status {repo: <copy>}` through `read` | when a copy is selected, and on `Check again` |
| Findings and facts of that text (PR 2) | `law.check {repo, domain, text, worktree}` through `read` | straight after, with the text just received |

`store.tsx` is not touched.

## Why both `law.status` and `law.check` for a copy

`law.status` is the only read that returns the text of a file not committed yet; it also returns the copy's own results. Tried on 2026-12-22 with the installed binary on a scratch copy of the Atlas fixture: for a linked worktree whose law was changed and not committed, it returned the 13-line proposed text, with `missing` (`link.grace_ends`) and `spec_drift`.

The first draft of this plan stopped there and dropped `law.check`. The devil's advocate showed three reasons not to: `law.status` reports `spec_drift` on every proposed rule; it reads the file once to compile and again to serve it, so a session writing meanwhile can put a new text beside old findings; and it answers for the main checkout when the folder is no longer a working copy. `law.check` compiles the text it is given, leaves `spec_drift` out and refuses a folder that is not a working copy.

## Limits accepted

- In PR 1 a finding sits on its rule's first line; the exact words come with #510.
- The results of a copy may be a few seconds older or newer than its text: they carry their own date and hashes.
- The first read of a copy can be long (14 s measured once on this repository, then 0.35 s): the page says `Checking`, with no false progress.
