# ST-125: plan

### T-1 `QKind::NotePromotion` and the proposal (Full)
- Rules: AC-1, AC-4. Files: `crates/memory/src/record.rs` (`QKind`, `question_key`, `decode_question`), `crates/memory/src/ops.rs` (new `propose_promotion`), `reconcile.rs` only if questions are listed there. Reuse: `live()` `:441`, `Out::question`, `Pile::load`, the existing question id `mq-<hash of kind and key>`.
- RED (`memory/tests/ops.rs`):
  - `proposing_opens_one_question`: note `p1` in P; `propose_promotion(P, p1)` -> a question with `kind == NotePromotion`, `key == p1`, `state == Open`, id `mq-` prefix; `questions()` has length 1.
  - `a_second_proposal_while_open_is_refused`: again -> `memory_promotion_pending`; still 1 question.
  - `unknown_withdrawn_and_global_notes_are_refused`: `no-such` -> `memory_not_found`; withdrawn `p2` -> `memory_withdrawn`; a note of `global:employer` -> `memory_invalid`.
  - `an_already_promoted_note_is_refused`: after T-2 accept, propose again -> `memory_already_promoted`.
  - `the_proposer_needs_write_access`: `AgentSession` of Q proposes a note of P -> `memory_scope_forbidden`.

### T-2 Answer `accept` and `refuse` (Full)
- Rules: AC-2, AC-3, AC-5. Files: `crates/memory/src/answer.rs` (`answer` match arm `(NotePromotion, "accept"|"refuse")`, `Adjust.statement`), `ops.rs` (reuse `build_assert`'s writing with `Scope::global`). Reuse: `individual()` for re-keying concerns, `edge_id("promoted_to", ..)`, `out.question(&closed, true)`.
- RED (`memory/tests/ops.rs`):
  - `accept_copies_the_note_to_global_with_a_link`: P note `p1` ("never mock the db", kinds `["trap"]`, concerns `r1:src/db`); accept -> exactly one new active knowledge in `global:employer` with statement "never mock the db", kinds `["trap"]`, a keyed individual `r1:src/db` in the global partition (different id from P's), and an active edge `promoted_to` p1 -> copy; `p1` still active.
  - `accept_with_an_edited_statement`: `Adjust.statement = Some("never mock the database")` -> the copy has that text; `p1` unchanged.
  - `the_copy_is_attested_by_the_verified_pilot`: the copy's attestation `author == "user"`, `verified == true`.
  - `accept_is_atomic`: store failing on the third change (sim store hook) -> no copy, no edge, question still open.
  - `refuse_writes_nothing_and_can_be_reproposed`: refuse -> no global note, question `Answered` with answer `refuse`; `propose_promotion` again -> `Ok`.
  - `a_personal_note_lands_in_global_personal`: note of project R (personal) -> copy in `global:personal`, none in `global:employer`.

### T-3 Action, descriptor, list (Std)
- Rules: AC-1, AC-2, AC-4. Files: `crates/cli/src/wiring/arbitre_memory.rs` (descriptor `arbitre.memory.propose_promotion`, `execute` dispatch `:905`), `arbitre_memory_vocab.rs` (`question.list/show/answer` rows for the new kind, input `statement`). Reuse: `project_of(input, env, Access::Write)`, `pilot()` helper for the answer gate.
- RED (`arbitre_memory.rs`/`_vocab.rs` tests):
  - `propose_promotion_conforms`: input `{project:"P", id}` validates; missing `id` -> `input_invalid`.
  - `question_list_shows_the_note_promotion`: row has `kind == "note_promotion"`, `statement == "never mock the db"`, `project == "P"`.
  - `only_the_pilot_answers`: `LocalCli` answering `accept` -> pilot-only refusal id (the existing one for questions); `Pilot` -> ok.
  - `answer_accept_takes_a_statement`: input `{id, option:"accept", statement:"x"}` conforms; other kinds ignore it.

Epic 3C coder receives: see ST-124's closing line (batch ST-124, ST-125, ST-126).
