# ST-150: UI-input guard

Chantier 6, epic E6-A. Deferred from chantier 1 (`refonte-ch1-epics.md`, "UI-input guard"); audit 5.6 (`conforms` breaks between CLI/MCP and HTTP). Needs chantier 1 `fill_defaults` and `conforms` (ST-107) and the chantier 5 input fixes (`plan.capacity.show`, `memory.search`, `memory.answer`).

## Need
Two `input_invalid` refusals (#371, #373) reached the pilot because nothing checked what the interface sends against the real action schemas. The guard records what the UI test suite sends and checks it on the Rust side.

## Verdicts
| Claim | Verdict | Evidence |
|---|---|---|
| every call leaves through two `fetch` sites | confirmed | only `api.ts:45` (`send`) and `api.ts:74` (`changes`) call `fetch`; wrapping `send` sees every action call |
| inputs are built inline in screens | confirmed | `Today.tsx:110,112`, `Environments.tsx:207`, `Questions.tsx:29`, `Knowledge.tsx:37`; a node test cannot reach them without a builder |
| the guard would have caught #371 | by design: no | chantier 1 states it does not claim to; it catches shape drift on the pairs the suite exercises, not a screen nobody exercises. The ledger below makes the blind spots visible |

## Rules
**RG-150-1 Observer.** `api.ts` exports `callOf(url, init?) -> {action, input, route} | null` (pure) and `observe(f | null)`; `send` calls the observer with `callOf(url, init)` before `fetch`. `route` is `read` (GET `/api/<action>?input=`), `post` (POST `/api/<action>`, input = body) or `pilot` (POST `/api/pilot/<action>`, input = `body.input`). Presence, terminal and `changes` URLs give `null`. No behaviour change when no observer is set.

**RG-150-2 Dump.** `dumpPairs(pairs)` returns canonical JSON: unique pairs, sorted by action then input text, object keys sorted, one trailing newline. The fixture is `crates/web/ui/ui-inputs.json`, committed.

**RG-150-3 Cases and ledger.** `inputs.cases.ts` lists one entry per pure builder or call site (it calls the real builder and sends through `read`/`post`/`pilot` against a recording fetch). `inputs.uncovered.json` lists the literal action names the scanner finds in `src/` that no case reaches, each with a reason. The ledger may only shrink: a ledgered action that the dump now contains fails as stale.

**RG-150-4 Rust check.** `crates/cli/tests/ui_inputs.rs` reads the fixture; for each pair: the action exists, `fill_defaults` then `conforms` on its input schema is `Ok`; a `pilot` pair names a pilot-only action and a `read` pair a read-only one.

**INV-150-1** The fixture is regenerated only by `UPDATE_UI_INPUTS=1 npm test`; the plain test fails when the committed file differs.

## Acceptance criteria
AC-1 `npm test` fails when a case sends an input the dump does not contain; AC-2 `cargo test -p arbitre --test ui_inputs` fails for a wrong-typed pair; AC-3 no screen file changes except the named input builders.

## Out of scope
Catching a screen no case exercises (the ledger lists them); generating TS types from the catalog (YAGNI).
