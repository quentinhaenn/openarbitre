\spec agents \rigor Full \law_hash e2ce3b4786e35d163800b1131d3f9acdd768fa949835b8e806df33d8432feb16
\rule INV-01 \hash d0287f48718b41242598beb1cddbf4ab7c801b9bf7049c99ced4e3fd558c8b90
\canonical \invariant INV-01 \forall role_card \ensure role_card.mode \in [Auto, DontAsk]
\sort role_card entity ; role_card.mode enum [Auto, DontAsk]
\resolve Auto rust:anvil-agents::card::Mode::Auto exact
\resolve DontAsk rust:anvil-agents::card::Mode::DontAsk exact
\resolve role_card rust:anvil-agents::card::RoleCard exact
\resolve role_card.mode rust:anvil-agents::card::RoleCard::mode exact
\obligation holds \min_activations 10
\checks rust:anvil-agents::tests::agents_law::every_card_runs_in_auto_or_dont_ask
\checks rust:anvil-agents::tests::card::the_mode_has_two_variants_and_defaults_to_the_strict_one
\checks rust:anvil-agents::tests::claude_code::no_card_launches_in_mode_default_and_tools_follow_the_card
\rule INV-02 \hash b6f2d6c524fb92b6f679debb50c708f01a721be278566e927c531ab5512e91ec
\canonical \invariant INV-02 \forall role_card \forall card_action \ensure listed_for(role_card, card_action) \implies card_allows(role_card, card_action)
\sort role_card entity
\resolve card_action rust:anvil-agents::card::CardAction exact
\resolve card_allows rust:anvil-agents::card::card_allows exact
\resolve listed_for rust:anvil-agents::card::listed_for exact
\resolve role_card rust:anvil-agents::card::RoleCard exact
\obligation holds \min_activations 10
\checks rust:anvil-agents::tests::agents_law::a_listed_action_is_an_allowed_one
\checks rust:anvil-agents::tests::card::only_the_actions_of_the_card_pass_and_are_listed
\checks rust:anvil::tests::agents_card::a_proven_session_lists_exactly_its_cards_actions_in_card_order
\rule INV-03 \hash ed3424fc9376774e8b10c629b5c63df4fb9a0e04d691b72ed600edfa82a6104a
\canonical \invariant INV-03 \forall role_card \ensure role_card.output \in role_card.actions \and role_card.question \in role_card.actions
\sort role_card entity
\resolve role_card rust:anvil-agents::card::RoleCard exact
\resolve role_card.actions rust:anvil-agents::card::RoleCard::actions exact
\resolve role_card.output rust:anvil-agents::card::RoleCard::output exact
\resolve role_card.question rust:anvil-agents::card::RoleCard::question exact
\obligation holds \min_activations 10
\checks rust:anvil-agents::tests::agents_law::every_card_lists_its_output_and_question
\checks rust:anvil-agents::tests::card::a_card_names_its_output_and_question_among_its_actions
\rule REF-01 \hash 75017f417e1fbb9da78ccb33cb26b7bd4bf120a517d826c7a3ef41abbd66e9dd
\canonical \refusal REF-01 \when \not has_card(card_gate.role) \reject \with role_has_no_card
\resolve card_gate rust:anvil-agents::card::CardGate exact
\resolve card_gate.role rust:anvil-agents::card::CardGate::role exact
\resolve has_card rust:anvil-agents::card::has_card exact
\resolve role_has_no_card rust:anvil-agents::refusal::ROLE_HAS_NO_CARD exact
\obligation refuse_and_unchanged \min_activations 10
\checks rust:anvil-agents::tests::agents_law::a_role_without_a_card_is_refused_and_a_role_with_one_is_not
\checks rust:anvil-agents::tests::card::a_launch_for_a_role_without_a_card_is_refused_no_role_card
\checks rust:anvil::tests::agents_session::a_role_without_a_card_is_refused_before_anything_and_leaves_nothing_behind
\checks rust:anvil::tests::fixtures::s1::expiry_instrumented::first_open_refused
\checks rust:anvil::tests::fixtures::s1::expiry_instrumented::next_page_refused_after_noon
\checks rust:anvil::tests::fixtures::s1::expiry_instrumented::refusal_names_link_expired
\rule REF-02 \hash f0a79e5a5fb0d7d7e11b973fa4c3843e66ad78a0cbf448d8277aac92152ace43
\canonical \refusal REF-02 \when \not card_accepted(card_gate.project, card_gate.role) \reject \with permissions_not_accepted
\resolve card_accepted rust:anvil-agents::card::card_accepted exact
\resolve card_gate rust:anvil-agents::card::CardGate exact
\resolve card_gate.project rust:anvil-agents::card::CardGate::project exact
\resolve card_gate.role rust:anvil-agents::card::CardGate::role exact
\resolve permissions_not_accepted rust:anvil-agents::refusal::PERMISSIONS_NOT_ACCEPTED exact
\obligation refuse_and_unchanged \min_activations 10
\checks rust:anvil-agents::tests::agents_law::a_card_without_its_current_digest_is_refused_for_the_project
\checks rust:anvil-agents::tests::card::a_launch_needs_the_current_digest_accepted_for_its_project
\checks rust:anvil-agents::tests::card::the_orchestrator_of_my_agent_is_gated_on_the_my_agent_card_by_name
\checks rust:anvil::tests::agents_card::card_list_marks_a_card_accepted_only_for_its_current_digest_in_that_project
\checks rust:anvil::tests::agents_session::a_launch_needs_its_card_accepted_for_the_project_of_its_repository
\checks rust:anvil::wiring::agents_chantier_tests::a_machine_launch_without_accepted_permissions_is_refused_by_its_id_and_the_phase_stays
\rule REF-03 \hash 8aaf8d649f5a60614b83d9a1f6d7a8490590aa8270669f9083182d67cdc612d0
\canonical \refusal REF-03 \when \not card_allows(role_card, card_action) \reject \with role_forbidden
\sort role_card entity
\resolve card_action rust:anvil-agents::card::CardAction exact
\resolve card_allows rust:anvil-agents::card::card_allows exact
\resolve role_card rust:anvil-agents::card::RoleCard exact
\resolve role_forbidden rust:anvil-agents::refusal::ROLE_FORBIDDEN exact
\obligation refuse_and_unchanged \min_activations 10
\checks rust:anvil-agents::tests::agents_law::an_action_outside_the_card_is_refused_with_its_id
\checks rust:anvil-agents::tests::card::an_action_outside_the_card_is_refused_with_the_cards_id_and_message
\checks rust:anvil-agents::tests::card::only_the_actions_of_the_card_pass_and_are_listed
\checks rust:anvil::tests::agents_card::a_call_outside_the_card_is_refused_before_the_handler_with_the_cards_id
\checks rust:anvil::tests::agents_card::the_orchestrator_launches_and_my_agent_may_not
