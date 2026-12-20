\spec cycle \rigor Full \law_hash 790ce2130dc166be30b62b3a3ac53a25134d106a4049bbe313c3dc95e588baac
\rule INV-04 \hash 78e139ef8c7b465c3e95f8b0a6edf0147966d15b232c62eebdb4ff9ef1b5f882
\canonical \invariant INV-04 \forall submission \ensure submission.expected_rev >= 0
\sort submission entity ; submission.expected_rev int
\resolve submission rust:anvil-agents::chantier::Submission exact
\resolve submission.expected_rev rust:anvil-agents::chantier::Submission::expected_rev exact
\obligation holds \min_activations 10
\example out submission.expected_rev = -1
\example in submission.expected_rev = 0
\checks rust:anvil-agents::tests::bound::stale_rev_is_refused_with_state
\rule REF-04 \hash 48e44f8602d52798907ad455ef04645a823914a350f813acfd6112079a288e3c
\canonical \refusal REF-04 \when \not submission.expected_rev >= 0 \reject \with session_fenced
\sort submission entity ; submission.expected_rev int
\resolve session_fenced rust:anvil-agents::refusal::SESSION_FENCED exact
\resolve submission rust:anvil-agents::chantier::Submission exact
\resolve submission.expected_rev rust:anvil-agents::chantier::Submission::expected_rev exact
\obligation refuse_and_unchanged \min_activations 10
\example out submission.expected_rev = -1
\example in submission.expected_rev = 0
\checks rust:anvil-agents::tests::bound::fenced_table
\rule TR-04 \hash e0364049de7cc7c6390a381611ae7b189adcd59f8862694d1b7631f5c49aa212
\canonical \transition TR-04 \initial record_row = InProgress \allow record_row InProgress \becomes ToValidate \allow record_row ToValidate \becomes AllValidated \allow record_row ToValidate \becomes InProgress \allow record_row AllValidated \becomes InProgress \allow record_row InProgress \becomes Final \allow record_row ToValidate \becomes Final \allow record_row AllValidated \becomes Final
\sort record_row enum [AllValidated, Final, InProgress, ToValidate]
\resolve AllValidated rust:anvil-agents::transition::RecordRow::AllValidated exact
\resolve Final rust:anvil-agents::transition::RecordRow::Final exact
\resolve InProgress rust:anvil-agents::transition::RecordRow::InProgress exact
\resolve ToValidate rust:anvil-agents::transition::RecordRow::ToValidate exact
\resolve record_row rust:anvil-agents::transition::RecordRow exact
\obligation allowed_succeed_others_refused \min_activations 10
\checks rust:anvil-agents::tests::transition::all_yields_the_cells_of_cell_for_every_pair
\checks rust:anvil-agents::tests::transition::cycle_law_allowed_moves_equal_table_all
\checks rust:anvil-agents::tests::transition::table_cells_match_rg_208_11
\explored 0 4
\terminal record_row=Final
