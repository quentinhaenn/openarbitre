# ST-205: architecture (reduced scope)

Two pure files, one screen, one style section. No new dependency, no context, no port, no sample-data mode in the product.

| File | Role |
|---|---|
| `src/lawMode.ts` (new) | `KEYWORDS`, `lexLine`, `rulesOf` |
| `src/laws.ts` (extended) | reading of `law.status` (today's shape and #510's, by the presence of its fields), findings, copies, results, sentences |
| `src/screens/Laws.tsx` (rewritten) | list, rule page, source; `RulesCard` and the Compile/Verify calls stay as they are |
| `src/g3.css` | one `/* laws */` section; existing classes first (`lp`, `li`, `fr`, `folio leaf`, `hero`, `code`, `ln`, `seal`) |
| `render/laws.mjs` (new) | browser journey on the built page, service stubbed as in `review-live.mjs` |

Unused after the rewrite and deleted with their tests: `lawLines`, `resolutionTable`, `verdictBadge` if `RulesCard` no longer needs it.

## Reads

| What | Call | When |
|---|---|---|
| Current laws | `law.status {repo}` | per repository in scope, as today |
| Proposed law | `law.status {repo: <copy path>}` | when a copy is selected, and on `Check again` |
| Copies | `agents.session.list` | with the page; if the agents module is off, the page says that copies cannot be listed |

All three go through `useRead`. `Check again` changes the key of the reading component, which asks once more; `store.tsx` is not touched.

## Why no `law.check`

It answers "does this text compile against that code?" for a text held in memory. Here the text is a file in the copy, and `law.status` compiles that file against that copy's code. When the editor returns, `law.check` returns with it.

## Limits accepted

- A finding is on the rule's first line until #510 is merged.
- `law.status` does not say which repository a path belongs to; LW-103 offers a copy only when the interface can prove it.
- The first read of a copy can take many seconds (14 s measured once); the page says `Reading`, with no false progress.
- The page reads any path the service accepts, as today; it only ever sends a declared repository or a session's own copy.
