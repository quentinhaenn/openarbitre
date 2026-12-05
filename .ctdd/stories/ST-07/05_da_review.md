# Devil's Advocate review: ST-07 (iteration 1, on plan v1)

## Overall verdict
**PASSE AVEC RÉSERVES.** No flaw touches the core design (shared `dispatch`, catalogue-derived tools, document as result). Two majors are about order of operations inside the plan (F-1, F-2) and one about the conformance surface (F-3); all fold into a plan v2 without a second iteration. Checked against the code at `0bc8d33`.

## Flaws

### [MAJOR] F-1 : The dependency amendment is declared before the probe that can cancel it
- **Axis**: Cohérence
- **Source**: plan P-1, P-4, P-5; T-2 versus T-4; `docs/decisions/ST-01-dependencies.md` ("Declared only when used").
- **Task(s)**: T-2, T-4
- **Description**: T-2 writes `rmcp` and `tokio` into the root manifest, the decision document and the CLI manifest. T-4 then runs the ordering probe, whose failure replaces `rmcp` by a hand loop and "adds no new crate". The failure path reverts T-2's manifests and the decision rows after they were written, and the probe itself needs `rmcp` in the build.
- **Proof**: S5 observed responses in the order 6, 5, 4, 3 for pipelined requests; the plan itself rates R-1 "Moyenne". A decision that can retract a foundation amendment must precede the amendment.

### [MAJOR] F-2 : Order of refusals and the non-creating list are undefined
- **Axis**: Cas d'erreur / Cohérence
- **Source**: `main.rs::run` (`not_enabled` then `pilot_called` then parse); RG-ST07-2.5; `locate` (opens an existing store, never creates); T-3, T-4.
- **Task(s)**: T-3, T-4
- **Description**: the CLI answers a pilot-only action of a disabled module with `module_not_enabled` (module check first). RG-ST07-2.5 and T-3 list both refusals with no order, so the same call can give a different document on the CLI and on MCP. Separately, P-6 says the MCP path opens (creates) the store per call; `tools/list` and the enabled read must use the non-creating open, otherwise listing on an absent store creates a file (RG-ST07-1.1 case 4: foundation tools only).
- **Proof**: INV-10 requires the same document on the intersection; the CLI order is observable in `run`.

### [MAJOR] F-3 : The `mcp` surface cannot reuse `run_timed`, and nothing bounds a hung server
- **Axis**: Cas d'erreur
- **Source**: `crates/cli/tests/support/conformance.rs::run_timed` (stdin set to null, a one-shot process); T-6; check 7 spawns a call per surface per action.
- **Task(s)**: T-6, T-5
- **Description**: `Cli.call` goes through `run_timed`, which closes stdin; a server needs a piped stdin, the `initialize` then `notifications/initialized` handshake, and an explicit close and kill. T-6 does not say how a server that never answers is bounded; a hang would stall the whole conformance run for every action and subset.
- **Proof**: `run_timed` source above; plan T-6 "call = initialize, tools/call" with no timeout or kill.

### [MINOR] F-4 : Offline claim (AC-5.4) has no verification
- **Axis**: Complétude
- **Source**: StoryWriter US-5/AC-5.4; RG-ST07-5.4 (check 6 does not run on the MCP surface by contract).
- **Task(s)**: T-5
- **Description**: no task asserts that the server opens no socket or that a network action fails as on the CLI.
- **Proof**: matrix US-5 has no row for it.

### [MINOR] F-5 : `arbitre mcp --help`, `--version`, `--json` are undefined
- **Axis**: Edge cases
- **Source**: RG-ST07-5.1 ("any other argument → exit 2"); `pre_scan` accepts `--json` as a global option.
- **Task(s)**: T-4
- **Description**: `arbitre mcp --help` and `arbitre --version mcp` fall under "other argument" and exit 2 with no help; `--json` would be silently ignored or refused, unspecified.
- **Proof**: matrix US-5 row 4 only tests `extra`.

### [MINOR] F-6 : The assistant gets `module enable` and `module disable`
- **Axis**: Sécurité / métier
- **Source**: `wiring/arbitre.rs` (`arbitre.module.enable|disable`, not `pilot_only`); check 7 requires `CLI ⊆ MCP`; RG-25.12 closed list does not name them.
- **Task(s)**: T-2, T-6
- **Description**: parity exposes both to the assistant. The story and specs are silent, though the pilot may care that an assistant can switch modules off.
- **Proof**: catalogue with a toggleable module lists both names.

## Axes without flaw
- Complétude (specs to tasks): every RG, INV and PROP of the specs maps to a task (table of the plan).
- Sécurité (identity, author): author and caller never come from input (T-3, T-5 spoof row); tool-name mapping is injective (segments hold no `_`).
- Régressions: PR 1 changes no behaviour and keeps `execute`'s signature used by the existing unit test; zones keep `main.rs`'s.
- Over/under-engineering: skips (outputSchema, notifications, lock) are right; ordering risk is named.

## Recommendation
Plan v2: put the ordering probe in a task before any dependency declaration (F-1); fix the order `module_not_enabled` then `pilot_only` and the non-creating open for list (F-2); give the surface its own piped, bounded client (F-3); fold F-4 to F-6 as small rows and a question.
