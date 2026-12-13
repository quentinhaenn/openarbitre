\spec agents \rigor Full \law_hash 6f87b96d8f9db416f12fbd7ff572792918b623e8ee28e578701aa9e71afa2f2b
\rule INV-01 \hash d0287f48718b41242598beb1cddbf4ab7c801b9bf7049c99ced4e3fd558c8b90
\canonical \invariant INV-01 \forall role_card \ensure role_card.mode \in [Auto, DontAsk]
\sort role_card entity
\resolve role_card - missing
\obligation holds \min_activations 10
\rule INV-02 \hash b6f2d6c524fb92b6f679debb50c708f01a721be278566e927c531ab5512e91ec
\canonical \invariant INV-02 \forall role_card \forall card_action \ensure listed_for(role_card, card_action) \implies card_allows(role_card, card_action)
\sort role_card entity
\resolve card_action - missing
\resolve card_allows - missing
\resolve listed_for - missing
\resolve role_card - missing
\obligation holds \min_activations 10
\rule INV-03 \hash ed3424fc9376774e8b10c629b5c63df4fb9a0e04d691b72ed600edfa82a6104a
\canonical \invariant INV-03 \forall role_card \ensure role_card.output \in role_card.actions \and role_card.question \in role_card.actions
\sort role_card entity
\resolve role_card - missing
\obligation holds \min_activations 10
\rule REF-01 \hash 364452c134afea6228b48b7c9a27b9cf92d2e595dec32f976d8dc0518a19248e
\canonical \refusal REF-01 \when \not has_card(launch_gate.role) \reject \with role_has_no_card
\resolve has_card - missing
\resolve launch_gate rust:anvil::wiring::agents_chantier::Agents::launch_gate exact
\resolve launch_gate.role - missing
\resolve role_has_no_card - missing
\obligation refuse_and_unchanged \min_activations 10
\rule REF-02 \hash 4b64baceb51bb4f393acd0902bc08acb587cbc3a2b6f44360613a0f15e0660cb
\canonical \refusal REF-02 \when \not card_accepted(launch_gate.project, launch_gate.role) \reject \with permissions_not_accepted
\resolve card_accepted - missing
\resolve launch_gate rust:anvil::wiring::agents_chantier::Agents::launch_gate exact
\resolve launch_gate.project - missing
\resolve launch_gate.role - missing
\resolve permissions_not_accepted - missing
\obligation refuse_and_unchanged \min_activations 10
\rule REF-03 \hash 700d09615164f7606c690efff3386238549aa9fb2281d9b170ff862d2ea24cf8
\canonical \refusal REF-03 \when \not card_allows(role_card, card_action) \reject \with card_refusal
\sort role_card entity
\resolve card_action - missing
\resolve card_allows - missing
\resolve card_refusal - missing
\resolve role_card - missing
\obligation refuse_and_unchanged \min_activations 10
