\spec document \rigor Full \law_hash e552dbb5ce528d3827018117fe2964bfe554bea6b495b10e99f7e8a857b1e146
\rule INV-05 \hash 8ca46caa72b3d7ae16dd52436f41fa751e746b86df1999d656be45aa17d21c7e
\canonical \invariant INV-05 \forall work_doc \ensure work_doc.revisions = work_doc.last_n
\sort work_doc entity ; work_doc.last_n from_code ; work_doc.revisions from_code
\resolve work_doc rust:anvil-agents::work::WorkDoc exact
\resolve work_doc.last_n rust:anvil-agents::work::WorkDoc::last_n exact
\resolve work_doc.revisions rust:anvil-agents::work::WorkDoc::revisions exact
\obligation holds \min_activations 10
\checks rust:anvil-agents::tests::work_doc::the_first_revision_is_one_and_the_next_is_the_last_plus_one
\checks rust:anvil::wiring::agents_docs_tests::a_second_submit_is_revision_two_and_leaves_the_first
\checks rust:anvil::wiring::agents_docs_tests::the_next_number_is_read_from_this_story_and_this_kind
\rule REF-05 \hash 94e064fbc1831414488e768f1d7e26fe9c03ee7ee144552edd2e04017a58c119
\canonical \refusal REF-05 \when work_doc.state \in [Waiting, Approved, Closed] \reject \with doc_not_open
\sort work_doc entity ; work_doc.state enum [Absent, Approved, Closed, Open, Waiting]
\resolve Approved rust:anvil-agents::work::DocState::Approved exact
\resolve Closed rust:anvil-agents::work::DocState::Closed exact
\resolve Waiting rust:anvil-agents::work::DocState::Waiting exact
\resolve doc_not_open rust:anvil-agents::refusal::DOC_NOT_OPEN exact
\resolve work_doc rust:anvil-agents::work::WorkDoc exact
\resolve work_doc.state rust:anvil-agents::work::WorkDoc::state exact
\obligation refuse_and_unchanged \min_activations 10
\checks rust:anvil-agents::tests::work_doc::a_waiting_approved_or_closed_document_takes_no_revision
\checks rust:anvil::wiring::agents_docs_tests::a_handed_over_approved_or_closed_document_takes_no_revision
\checks rust:anvil::wiring::agents_docs_tests::a_phase_handed_over_between_the_call_and_the_lock_takes_no_revision
\rule TR-02 \hash 27232e6329ebd63189c14b6151335381b8542640a8e6b0c12a4dcfe563e3dec7
\canonical \transition TR-02 \forall work_doc \initial work_doc.state = Absent \allow work_doc.state Absent \becomes Open \allow work_doc.state Open \becomes Waiting \allow work_doc.state Waiting \becomes Approved \allow work_doc.state Waiting \becomes Open \allow work_doc.state Approved \becomes Open \allow work_doc.state Open \becomes Closed \allow work_doc.state Waiting \becomes Closed \allow work_doc.state Approved \becomes Closed \allow work_doc.state Closed \becomes Open
\sort work_doc entity ; work_doc.state enum [Absent, Approved, Closed, Open, Waiting]
\resolve Absent rust:anvil-agents::work::DocState::Absent exact
\resolve Approved rust:anvil-agents::work::DocState::Approved exact
\resolve Closed rust:anvil-agents::work::DocState::Closed exact
\resolve Open rust:anvil-agents::work::DocState::Open exact
\resolve Waiting rust:anvil-agents::work::DocState::Waiting exact
\resolve work_doc rust:anvil-agents::work::WorkDoc exact
\resolve work_doc.state rust:anvil-agents::work::WorkDoc::state exact
\obligation allowed_succeed_others_refused \min_activations 10
\checks rust:anvil-agents::tests::work_doc::a_document_with_a_revision_follows_its_owner_phase
\checks rust:anvil-agents::tests::work_doc::a_document_with_no_revision_is_absent_in_every_phase_state
\checks rust:anvil-agents::tests::work_doc::the_phase_machine_moves_a_document_only_as_allowed
\explored 0 5
