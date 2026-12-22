# Narration experiment, 2026-12-21 (Haiku over the deterministic report)

One-off experiment, authorised by the pilot on 2026-12-21: Haiku, three merged PRs of this repository, **through the pilot's Claude subscription only** (`claude -p --model haiku`, `ANTHROPIC_API_KEY` unset and checked before every call), outside the protected evaluation corpus. No feature, no production change, no generalisation. Scripts and prompt: `scripts/narration-experiment/`.

## Method

- **Reports**: `anvil diff report` (signed binary, main `3802db5e`, PR #551 merged) on a **scratch store**, never the pilot's. The clone was registered by one `diff summarize` into that scratch store. Base and head are the parents of each PR's merge commit (`--base`, `--base-ref main`, `--head`).
- **Input** (`build_input.py`): decisions (id, category, importance, before/after text, rationale, evidence path + line range + claim), observations (id, kind, text, at most 3 evidence entries), limits (ids `lim-n` assigned by the script), unaddressed ids, up to 40 unexplained blocks (ids `b:<block>`), counts. **No file content, no excerpt line, no fragment list was sent.** The cited-excerpt allowance was not used.
- **ST-207 data policy, applied by hand** (the policy function is private to `crates/diff/src/interpret.rs`, and `build_request` takes fragments and excerpts, not report values): RG-ST207-18 (repository-relative paths only: no leading `/` or `~`, no `\`, no NUL, no `X:`, no `..`), RG-ST207-22 (denied components `.git .claude .ssh .gnupg .aws .env`, `.env*`, key names, `secrets.*`, `credentials*`, `.netrc .npmrc .pypirc`, suffixes `.pem .key .p12 .pfx .keystore .jsonl`, names containing `transcript`), request cap 200000 bytes (RG-ST207-20 to 24 kinds: not applicable, no memory notes, no cycle docs). Nothing was withheld on these three PRs. Rule 22 is name-based only, content is never scanned (as in ST-207).
- **Call** (`narrate.py`): ST-207's argument vector (`--tools=`, `--restricted`, `--safe-mode`, empty MCP, `dontAsk`, tools disallowed, no session persistence, 1.00 USD soft budget, `--effort medium`), the seven fixed variables, own system prompt and a three-list JSON schema, `--model haiku`. One call per PR.
- **Deviation from ST-207**: ST-207 clears the child environment and passes only `CLAUDE_CODE_OAUTH_TOKEN`. In this session no token is exported and a cleared environment is not logged in (`claude auth status`: `loggedIn: false`). The first call failed locally (`Failed to authenticate`, 0 tokens, no model request) and the script was changed to inherit the parent environment (no `ANTHROPIC_*` present; `claude auth status` reports `authMethod: claude.ai`). So the isolation of the child environment was **not** kept; every other ST-207 flag was. This used the one allowed retry on the first PR run; the three narrations below are the three billed-to-subscription calls.
- **Verifier** (`verify.py`): every sentence needs a bracketed citation, every cited id must exist in the input, exactly one `[fait]`/`[interprétation]` tag, and for `[fait]` sentences every number, path-like token and snake_case/`::` symbol must occur in the input.

## Results

| PR | Wall time | CLI duration | input | cache write | cache read | output | turns |
|---|---|---|---|---|---|---|---|
| #505 (business) | 15.3 s | 15.2 s | 2 | 37579 | 1054 | 4139 (thinking 2357) | 2 |
| #549 (architecture) | 19.6 s | 19.4 s | 2 | 22694 | 1054 | 4785 (thinking 2916) | 2 |
| #539 (maintenance) | 18.3 s | 18.1 s | 2 | 7713 | 0 | 4615 (thinking 2744) | 2 |

Tokens are from the CLI JSON `usage`. The model spent 2.4k to 2.9k of its 4.1k to 4.8k output tokens on thinking (effort `medium`). The envelope's `total_cost_usd` (0.004 to 0.010) is a local estimate; nothing was billed to an API.

| PR | Report | Input sent | Sentences | Verifier | Hand-found defects |
|---|---|---|---|---|---|
| #505, ST-208 S-A1 bound transitions (**business**: product behaviour of the agents workflow; 46 files, +6118) | complete, 8 decisions, 86 observations (78 unaddressed), 225 blocks unexplained / 6 explained, 4 `file_unreadable` | 76.7 kB | 19 | 0 rejected | 1 factual error, 2 loose tags, several loose citations |
| #549, ST-206 PR 3a analyzers (**architecture**: new modules and public API of `anvil-diff`; 31 files, +2499) | complete, 12 decisions, 49 observations (37 unaddressed), 104 / 13, 14 `file_unreadable` | 45.9 kB | 22 | 0 rejected | 1 factual error, 1 preprocessing leak, 2 loose tags, several loose citations |
| #539, ST-215 `claude_code::run` reads unlinked temp files (**maintenance**: a fix, 6 files, +448) | complete, **0 decisions**, 14 observations (14 unaddressed), 22 / 0 | 11.9 kB | 18 | 0 rejected | 1 distortion, several loose citations |

### #505 (business), narration verbatim

**summary**

> - La pull request quentinhaenn/openarbitre n° 505 a été analysée selon le profil déterministe, avec un statut complete, 8 décisions et 86 observations [d-o-config-.ctdd/stories/ST-208/zones.toml] [fait].
>
> - Les changements visibles concernent surtout le crate agents, avec des modifications d'API publique dans crates/agents/src/chantier.rs, lib.rs, machine.rs, refusal.rs et wake.rs, ainsi que la création du module rust:anvil_agents::transition [d-o-module-rust:anvil_agents::transition] [d-o-public-api-crates/agents/src/chantier.rs] [fait].
>
> - Le rapport contient plusieurs limites : des fichiers illisibles, des champs de revue indisponibles et de nombreux éléments non traités, ce qui rend la lecture incomplète [lim-1] [interprétation].


**consequences**

> - Ajout de la configuration .ctdd/stories/ST-208/zones.toml (lignes 1-15) ; la raison de cet ajout est inconnue [d-o-config-.ctdd/stories/ST-208/zones.toml] [fait].
>
> - Création du module rust:anvil::wiring::agents_bound_tests (crates/cli/src/wiring/agents_bound_tests.rs, lignes 1-1274) ; la raison est inconnue [d-o-module-rust:anvil::wiring::agents_bound_tests] [fait].
>
> - Création du module rust:anvil_agents::transition (crates/agents/src/transition.rs, lignes 1-85) ; la raison est inconnue [d-o-module-rust:anvil_agents::transition] [fait].
>
> - API publique de crates/agents/src/chantier.rs : 22 ajouts, 0 suppression et 1 modification, classée d'importance élevée ; la raison est inconnue [d-o-public-api-crates/agents/src/chantier.rs] [fait].
>
> - API publique de crates/agents/src/lib.rs : 1 ajout (ligne 33) ; la raison est inconnue [d-o-public-api-crates/agents/src/lib.rs] [fait].
>
> - API publique de crates/agents/src/refusal.rs : 7 ajouts (lignes 70-76) ; la raison est inconnue [d-o-public-api-crates/agents/src/refusal.rs] [fait].
>
> - API publique de crates/agents/src/machine.rs : 1 modification, sans source de preuve rattachée [d-o-public-api-crates/agents/src/machine.rs] [fait].
>
> - API publique de crates/agents/src/wake.rs : 1 modification, sans source de preuve rattachée [d-o-public-api-crates/agents/src/wake.rs] [fait].
>
> - L'analyse d'impact indique que crates/agents/src/chantier.rs::Actor a changé avec 66 appelants non modifiés et 121 tests non modifiés [o-callers-crates/agents/src/chantier.rs::Actor] [o-tests-crates/agents/src/chantier.rs::Actor] [fait].
>
> - Le test crates/cli/src/wiring/agents_chantier_tests.rs::a_stale_or_missing_digest_is_refused_gesture_changed_and_writes_nothing est signalé comme supprimé, sans preuve source [o-test-removed-crates/cli/src/wiring/agents_chantier_tests.rs::a_stale_or_missing_digest_is_refused_gesture_changed_and_writes_nothing] [fait].


**uncertainties**

> - Quatre fichiers sont illisibles pour l'analyse : crates/agents/src/transition.rs, crates/agents/tests/bound.rs, crates/agents/tests/transition.rs et crates/cli/src/wiring/agents_bound_tests.rs [lim-1] [lim-2] [lim-3] [lim-4] [fait].
>
> - Les champs de revue (Decision.evidence_revision, Decision.review_revision, Decision.review.actor, etc.) sont indisponibles jusqu'à B.3 selon le rapport [lim-5] [fait].
>
> - 78 observations sur 86 ne sont pas traitées, par exemple l'observation sur les appelants de crates/agents/src/chantier.rs::Actor [o-callers-crates/agents/src/chantier.rs::Actor] [fait].
>
> - 225 blocs sont non expliqués et 6 sont expliqués, dont b:AGENTS.md#1 [b:AGENTS.md#1] [fait].
>
> - Le rapport ne donne aucune raison pour les 8 décisions (rationale unknown) ; l'intention derrière les changements reste donc inconnue [d-o-config-.ctdd/stories/ST-208/zones.toml] [fait].
>
> - Le rapport ne montre ni l'exécution des tests ni la vérification du comportement ; il ne permet donc pas de conclure sur la correction des changements [lim-1] [interprétation].



### #549 (architecture), narration verbatim

**summary**

> - Le rapport déterministe de la PR 549 du dépôt quentinhaenn/openarbitre (statut complet) recense 12 décisions, 49 observations et 37 observations non traitées [d-o-module-rust:anvil_diff::analyzers] [fait].
>
> - Le changement crée huit modules Rust sous anvil_diff::analyzers et modifie l'API publique de quatre fichiers de crates/diff/src [d-o-public-api-crates/diff/src/lib.rs] [fait].
>
> - Les effets visibles sur les appelants et les tests sont signalés comme non modifiés, sans vérification détaillée dans ce rapport [o-callers-crates/diff/src/checkout.rs::Batch::blob] [interprétation].


**consequences**

> - Les modules rust:anvil_diff::analyzers, ::files, ::impact, ::laws, ::rules, ::structural, ::symbols et ::tests sont créés, la raison étant inconnue [d-o-module-rust:anvil_diff::analyzers] [fait].
>
> - Pour crates/diff/src/checkout.rs, l'API publique gagne 2 éléments, sans suppression ni modification, la raison étant inconnue [d-o-public-api-crates/diff/src/checkout.rs] [fait].
>
> - Pour crates/diff/src/comparison.rs, l'API publique gagne 5 éléments et en modifie 1, sans suppression, la raison étant inconnue [d-o-public-api-crates/diff/src/comparison.rs] [fait].
>
> - Pour crates/diff/src/lib.rs, l'API publique gagne 1 élément, sans suppression ni modification [d-o-public-api-crates/diff/src/lib.rs] [fait].
>
> - Pour crates/diff/src/radius.rs, l'API publique gagne 3 éléments, sans suppression ni modification [d-o-public-api-crates/diff/src/radius.rs] [fait].
>
> - La fonction crates/diff/src/checkout.rs::Batch::blob a 18 appelants non modifiés, et crates/diff/src/checkout.rs::read_run_capped en a 29 [o-callers-crates/diff/src/checkout.rs::read_run_capped] [fait].
>
> - crates/diff/src/checkout.rs::read_run_capped est lié à 83 tests non modifiés [o-tests-crates/diff/src/checkout.rs::read_run_capped] [fait].
>
> - Les symboles Spans, annotate, innermost et load de crates/diff/src/analyzers/symbols.rs ont chacun 3 appelants non modifiés et 32 tests non modifiés [o-callers-crates/diff/src/analyzers/symbols.rs::Spans] [fait].
>
> - Les symboles de crates/diff/src/radius.rs (Core, core, radius) ont chacun 3 appelants non modifiés listés [o-callers-crates/diff/src/radius.rs::radius] [fait].
>
> - Les 37 observations non traitées, dont o-callers-crates/diff/src/radius.rs::core, n'ont pas reçu de décision dans ce rapport [o-callers-crates/diff/src/radius.rs::core] [fait].
>
> - Les appelants et tests de la section impact signalés comme non modifiés doivent être relus par le reviewer pour juger leur compatibilité avec les changements [o-tests-crates/diff/src/checkout.rs::read_tree] [interprétation].


**uncertainties**

> - Quatorze fichiers sont marqués file_unreadable, dont crates/diff/src/analyzers/mod.rs et crates/diff/src/analyzers/symbols.rs, donc leur contenu n'a pas été examiné [lim-4] [fait].
>
> - Les fichiers de test crates/diff/tests/analyzers_files.rs, analyzers_fixtures.rs, analyzers_misc.rs, analyzers_rules.rs et analyzers_tests.rs sont également illisibles [lim-9] [fait].
>
> - Les champs de revue (review_revision, reviewed_revision, actor, at, reason, changed) sont indisponibles avant B.3 [lim-15] [fait].
>
> - La raison (rationale) est inconnue pour les décisions listées, donc l'intention des changements d'API et de modules n'est pas établie [d-o-module-rust:anvil_diff::analyzers] [fait].
>
> - 104 blocs restent non expliqués et 13 sont expliqués, dont des blocs de .ctdd/stories/ST-206 [b:.ctdd/stories/ST-206/state.json#1] [fait].
>
> - Sur 2736 fragments, 1006 sont cités dans le rapport, les autres restent non couverts [b:crates/diff/src/checkout.rs#1] [fait].
>
> - Plusieurs listes d'appelants et de tests sont tronquées (champ more), donc la liste complète n'est pas connue [o-callers-crates/diff/src/checkout.rs::Batch::blob] [fait].
>
> - Le rapport ne confirme pas que les appelants et tests non modifiés restent corrects après le changement, cette vérification reste à faire [o-tests-crates/diff/src/checkout.rs::read_run_capped] [interprétation].



### #539 (maintenance), narration verbatim

**summary**

> - La PR n° 539 du dépôt quentinhaenn/openarbitre est analysée selon le profil déterministe, avec le statut complet, aucune décision enregistrée et quatorze observations, toutes non traitées [o-callers-crates/agents/src/adapters/claude_code.rs::run] [fait].
>
> - Les observations portent sur des symboles modifiés de crates/agents/src/adapters/claude_code.rs, dont ClaudeCode::list, ClaudeCode::stop, ClaudeCode::launch, Ran, read_stream, run, run_in et scratch [o-tests-crates/agents/src/adapters/claude_code.rs::ClaudeCode::stop] [fait].
>
> - Le rapport signale des appelants et des tests non modifiés à examiner, sans verdict ni décision associé [o-callers-crates/agents/src/adapters/claude_code.rs::ClaudeCode::list] [interprétation].


**consequences**

> - Les symboles ClaudeCode::list, Ran, read_stream, run, run_in et scratch ont chacun deux appelants non modifiés recensés, dont ClaudeCode::read dans crates/agents/src/adapters/claude_code.rs [o-callers-crates/agents/src/adapters/claude_code.rs::read_stream] [fait].
>
> - Le symbole crates/agents/src/adapters/claude_code.rs::run_in a deux appelants non modifiés, dont crates/cli/tests/agents_setup_live.rs::watch [o-callers-crates/agents/src/adapters/claude_code.rs::run_in] [fait].
>
> - Le symbole ClaudeCode::launch est associé à un test non modifié, crates/cli/tests/agents_setup_live.rs::a_confined_session_runs_no_hook_and_reads_nothing_outside_its_copy [o-tests-crates/agents/src/adapters/claude_code.rs::ClaudeCode::launch] [fait].
>
> - Le symbole ClaudeCode::stop est associé à un test non modifié, crates/cli/tests/agents_setup_live.rs::a_confined_session_runs_no_hook_and_reads_nothing_outside_its_copy [o-tests-crates/agents/src/adapters/claude_code.rs::ClaudeCode::stop] [fait].
>
> - Les symboles ClaudeCode::list, Ran, read_stream, run, run_in et scratch sont chacun associés à deux tests non modifiés, dont crates/agents/src/adapters/claude_code.rs::tests::a_timeout_kills_the_grandchild_too [o-tests-crates/agents/src/adapters/claude_code.rs::run_in] [fait].
>
> - Les quatorze observations figurent dans la liste des éléments non traités, et aucune décision n'est enregistrée [o-tests-crates/agents/src/adapters/claude_code.rs::scratch] [fait].
>
> - Les observations de type appelants et tests suggèrent que les modifications de claude_code.rs pourraient avoir un impact au-delà du fichier, ce qui reste à vérifier par le relecteur [o-callers-crates/agents/src/adapters/claude_code.rs::ClaudeCode::list] [interprétation].


**uncertainties**

> - Le document ne donne aucune raison (rationale inconnue) pour les modifications de crates/agents/src/adapters/claude_code.rs [o-callers-crates/agents/src/adapters/claude_code.rs::run] [interprétation].
>
> - Le document ne contient aucun résultat d'exécution des tests associés aux symboles listés, donc leur comportement après modification n'est pas vérifié [o-tests-crates/agents/src/adapters/claude_code.rs::run_in] [interprétation].
>
> - Les champs de revue Decision.evidence_revision, Decision.review_revision, Decision.review.reviewed_revision, Decision.review.actor, Decision.review.at, Decision.review.reason et Decision.review.changed sont indisponibles jusqu'à B.3 [lim-1] [fait].
>
> - Les 22 blocs non expliqués, sans aucun bloc expliqué, restent sans explication dans le rapport [b:crates/agents/src/adapters/claude_code.rs#1] [fait].
>
> - Des blocs des fichiers .ctdd/stories/ST-215 (01_story.md, 03_design.md, 07_review.md, state.json, wrong_cases.md) figurent parmi les blocs non expliqués, sans lien documenté avec les observations [b:.ctdd/stories/ST-215/state.json#1] [fait].
>
> - Aucun des 476 fragments recensés n'est cité dans le rapport [b:crates/agents/src/adapters/claude_code.rs#10] [fait].
>
> - Les appelants et tests marqués comme non modifiés n'ont pas été vérifiés comme corrects par le rapport [o-callers-crates/agents/src/adapters/claude_code.rs::read_stream] [interprétation].
>
> - Le rapport est déterministe et ne contient ni verdict ni acceptation de la PR, qui reste à décider par le relecteur [o-callers-crates/agents/src/adapters/claude_code.rs::scratch] [interprétation].



## Hallucinations and distortions found by hand

Read against the reports (the input file is the report, minus what the script dropped).

**#505**
- Factual error: "225 blocs sont non expliqués et 6 sont expliqués, dont b:AGENTS.md#1" . `AGENTS.md#1` is in the *unexplained* list (the six explained are `zones.toml#1`, `chantier.rs#3`, `lib.rs#1`, `refusal.rs#1`, `transition.rs#1`, `agents_bound_tests.rs#1`).
- Tag too strong: "Le test ... est signalé comme supprimé, sans preuve source [fait]": "sans preuve source" is not stated by the report.
- Tag too strong: "API publique de crates/agents/src/machine.rs : 1 modification, sans source de preuve rattachée [fait]": true of the input (empty `evidence`), but "no source of proof" is the narrator's reading of an empty list.
- Loose citations: sentences cite an id that belongs to the right family but not to the claim, for example the counts of unexplained blocks cite `b:AGENTS.md#1`, and the "Le rapport ne donne aucune raison pour les 8 décisions" sentence cites only the zones.toml decision.
- Nothing invented in numbers, paths or symbols: every figure (22 adds, 66 callers, 121 tests, lines 1-1274, 1-85, 70-76) matches. No reason, intent or product effect was invented; every decision says the reason is unknown.

**#549**
- Factual error: "104 blocs restent non expliqués et 13 sont expliqués, dont des blocs de .ctdd/stories/ST-206 [b:.ctdd/stories/ST-206/state.json#1]". That block is *unexplained*; the 13 explained are the eight analyzers files and parts of `checkout.rs`, `comparison.rs`, `lib.rs`, `radius.rs`.
- Preprocessing leak: "Plusieurs listes d'appelants et de tests sont tronquées (champ more), donc la liste complète n'est pas connue [fait]". The `more` field is the script's own cap (3 evidence entries per observation), not a property of the report. The model presented our cut as a report fact.
- Tag too strong: "Quatorze fichiers sont marqués file_unreadable ... donc leur contenu n'a pas été examiné [fait]": the count and names are right; "content not examined" is an inference.
- Tag too strong: "Les 37 observations non traitées ... n'ont pas reçu de décision [fait]": plausible but an inference from the `unaddressed` list.
- Loose citations: "Sur 2736 fragments, 1006 sont cités" cites a block id; the 14-files sentence cites only `lim-4`.
- Correct and checked: 8 modules created (the module plus seven sub-modules), 2/5+1/1/3 public API changes for `checkout`/`comparison`/`lib`/`radius`, 18/29 callers, 83 tests, 3 callers and 32 tests for `Spans, annotate, innermost, load`, 3 callers for the four `radius.rs` symbols.

**#539**
- Distortion: "Le document ne donne aucune raison (rationale inconnue) pour les modifications de ...". The report has **no decision**, so there is no `rationale` field to be "unknown"; the narration writes as if a decision existed.
- Loose citations: "Aucun des 476 fragments recensés n'est cité" cites a block id; "Les quatorze observations figurent dans la liste des éléments non traités" cites one observation (`scratch`); "Le rapport est déterministe et ne contient ni verdict ..." cites an unrelated observation; two summary sentences cite one observation for a statement about all fourteen.
- Correct and checked: all fourteen observations, the 2 callers and 1 or 2 tests per symbol, the quoted test names, 22 unexplained blocks, 476 fragments, none cited.

**No sentence added a reason, a purpose, a benefit or a measured effect.** The failures are of attribution (which block is explained), of tagging (`[fait]` on an inference) and of citation precision, not of invented content.

## What the verifier did and did not catch

It rejected nothing (59 sentences, 0 rejected) and every defect above passed it. It proves only that ids exist, that every sentence is cited and tagged once, and that the numbers, paths and symbols quoted occur *somewhere* in the report. It cannot see that a cited id does not support the sentence, that a `[fait]` is an inference, that "dont" attaches a unexplained block to the explained count, or that a `more` marker comes from our own preprocessing.

## Claude-specific dependencies

Where the narration path, or the `Ai` port, depends on Claude or Claude Code, and what is provider-neutral.

**The port, and whether the narration can use it.** `anvil_core::Ai` (`crates/core/src/ai.rs`) is neutral: `complete(&Value, timeout_ms) -> Result<Value, AiError>`, with four provider-neutral errors. The only adapter, `ClaudeAi` (`crates/cli/src/wiring/interpret_ai.rs`), is reachable today only through the test-only `anvil.test.ai-probe`; `diff.interpret` is wave 2 and `AI_ACTIONS` is empty. **The narration could not go through the port without production changes**, for these exact reasons: (1) `ClaudeAi` fixes the system prompt (`SYSTEM_PROMPT`, "group the items of kind fragment into reviewable decisions"), the answer schema (`SCHEMA_JSON`, the decisions schema) and the model (`interpret::MODEL = "sonnet"`) as constants, none of them a parameter of `complete`; (2) its result goes through `interpret::validate`, which only accepts decisions; (3) `build_request` builds only the five kinds of ST-207 (fragment, context excerpt, declared rationale, memory note, cycle doc) from `Candidate`s, not report values; the data policy functions (`path_invalid`, `excluded`) are private. The experiment therefore reproduced the policy by hand and the adapter's argument vector in a script, which is the exact list below.

**Claude / Claude Code specific (all in the adapter or the script, none in the port):**
1. Binary and discovery: `claude` on `PATH` or `ANVIL_CLAUDE`; `claude --version`.
2. CLI flags: `-p`, `--output-format json`, `--json-schema`, `--system-prompt`, `--tools=`, `--restricted`, `--safe-mode`, `--strict-mcp-config`, `--mcp-config`, `--permission-mode dontAsk`, `--permission-prompts none`, `--disallowedTools` (a list of Claude Code tool names), `--disable-slash-commands`, `--no-session-persistence`, `--max-budget-usd`, `--model`, `--effort`. `--restricted` and `--safe-mode` have no counterpart in a plain API or a local model: they stop an *agent harness* from acting, which a bare completion endpoint cannot do in the first place.
3. Environment: `CLAUDE_CODE_*`, `ENABLE_CLAUDEAI_MCP_SERVERS`, `MAX_STRUCTURED_OUTPUT_RETRIES`, `CLAUDE_CODE_OAUTH_TOKEN`; the never-`ANTHROPIC_*` rule; the subscription login itself (`claude auth status`, `authMethod: claude.ai`; the cleared environment is not logged in, as measured here).
4. Output envelope: `structured_output` (the synthetic `StructuredOutput` tool), `usage.{input_tokens,cache_creation_input_tokens,cache_read_input_tokens,output_tokens,output_tokens_details.thinking_tokens}`, `total_cost_usd`, `num_turns`, `duration_ms`, `subtype`, `is_error`, `permission_denials`. Token accounting is split by Anthropic's prompt-cache terms; the input total here is the sum of three fields.
5. Model names and behaviour: `haiku`, `sonnet`, `--effort medium` (a thinking budget: 57% to 61% of the output tokens here were thinking).
6. Prompt format: a system prompt passed as an argument, a JSON document on stdin, a JSON Schema as the answer contract (enforced by Claude Code's structured-output retries).
7. Cost control: `--max-budget-usd` is a soft, local estimate (contract section 13).

**Provider-neutral (would not change with another provider):**
- The narration rules: three sections, one sentence per item, each cites at least one id of the input in brackets, each carries exactly one `[fait]`/`[interprétation]` tag, no reason not in the input, unknowns said unknown.
- The input document (`build_input.py`) and the data policy applied to it.
- The answer shape (three lists of strings) and the verifier (`verify.py`): it reads only the answer lists and the input text. Only its first line, which unwraps `structured_output` from the Claude envelope, is Claude-specific.
- The hand review protocol.
What a second provider (remote or local) must supply: a way to force the three-list JSON shape (JSON mode, grammar or a repair loop), its own token and cost fields, a way to forbid actions that a plain completion endpoint already forbids, and its own measure of whether a small model keeps the tagging discipline (this run: it does for existence and format, not for precision).

## Conclusion

**What works.** On three real PRs, Haiku produced a faithful French narration in 15 to 20 s, 4k to 5k output tokens, about 8k to 39k input tokens, at a local-estimate cost under 0.01 USD per PR. It never invented a reason, purpose or effect; it said "raison inconnue" for every decision, invented no number, path or symbol, and put the report's `limits`, `file_unreadable` files and unexplained blocks in the uncertainties. The format rules (citation on every sentence, one tag, three sections) were followed 59 times out of 59.

**What fails.** (1) Precision, not invention: one factual attribution error in two of three PRs (a block called "explained" while listed unexplained), tags `[fait]` on inferences, citations that name a related id and not the supporting one. (2) The verifier passed all 59 sentences, so it does not protect against those. (3) The narration is only as informative as the report: with `rationale: "unknown"` everywhere and `before` empty, the business PR (bound transitions) reads as a list of created modules and counts; it never says what a bound transition is, and the maintenance fix reads as 14 caller/test observations with no decision at all. The narration adds readability, not meaning. (4) It leaks the preprocessing (`more`), so the input must carry no artefact of ours. (5) The thinking budget is most of the tokens.

**Conditions to generalise.** An automatic narration would need: a verifier that checks the *supporting* id (the cited observation's own text must contain the figure or path of the sentence; counts must be computed by code and inserted, not written by the model), a rule that `[fait]` sentences are only accepted when every figure and path occurs in the cited ids' own records, the narration of explained/unexplained status taken from the report's states and not written freehand, an input free of tool artefacts, narration of counts left to a template, the port extended (prompt, schema and model as parameters of the request, a narration validator, the data policy exposed as a function over report values), the isolated-environment login solved (token exported for the adapter), and a decision about what the narration is for, given that on these PRs the information is in the report and the added value is wording. Open: whether the model should narrate only the decisions and limits and leave all counts to code. Second provider and local model: not run, see the dependency list above.

## Reproduce

```text
anvil --store $S/store module enable --module diff
anvil --store $S/store diff summarize        # registers the clone in the scratch store
anvil --store $S/store diff report --pr <owner/repo#N> --head <sha> --base <sha> --base-ref main --json > rN.json
python3 scripts/narration-experiment/build_input.py rN.json inN.json
python3 scripts/narration-experiment/narrate.py inN.json outN.json   # ANTHROPIC_API_KEY must be unset
python3 scripts/narration-experiment/verify.py inN.json outN.json
```

PRs and commits (head, base): #505 `db8c3ec0`, `28df94cb`; #549 `6c507d8c`, `8cdde4cc`; #539 `aa82ce8c`, `e1f0e06c`. Raw model outputs are not committed.
