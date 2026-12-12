\spec agents \rigor Full \law_hash 60b0157d81c9e2c2dfae16bfaff90a00ee74ea98bcc83c44e795e7690fbdd958
\rule INV-01 \hash f46c15bc612aaed933fe431192a680387cd9e62d092271713c397dbaad52f304
\canonical \invariant INV-01 \forall launch_spec \ensure launch_spec.mode != Default
\sort launch_spec entity ; launch_spec.mode enum [Default]
\resolve launch_spec rust:anvil-agents::launcher::LaunchSpec exact
\resolve launch_spec.mode - missing
\obligation holds \min_activations 10
\rule INV-02 \hash 7fe9dcecdd03190498594612c4c41b7cbac1143dd4eb51ee06ecb013ec497612
\canonical \invariant INV-02 \forall agent_session \forall action \in agent_session.visible_actions \ensure action \in agent_session.role_card.actions
\sort agent_session entity
\resolve agent_session - missing
\obligation holds \min_activations 10
\rule INV-03 \hash 279b1378312788dfb3092dd819ed902b225d677259f396d3c38a56d6ab0c9e80
\canonical \invariant INV-03 \forall role_card \ensure role_card.output_action \in role_card.actions \and role_card.question_action \in role_card.actions
\resolve role_card - missing
\obligation holds \min_activations 10
\rule REF-01 \hash a5fd8e7fe66e682bbdb46265482aa0928515816a7d1d1df137a8c4b54d5b1c92
\canonical \refusal REF-01 \when \not has_card(launch_spec.role) \reject \with role_has_no_card
\sort launch_spec entity
\resolve has_card - missing
\resolve launch_spec rust:anvil-agents::launcher::LaunchSpec exact
\resolve launch_spec.role - missing
\resolve role_has_no_card - missing
\obligation refuse_and_unchanged \min_activations 10
\rule REF-02 \hash 1851b5ccfafe2d85b4582c416b7b0318bd531de29b7c5fadd617f0df2689d740
\canonical \refusal REF-02 \when \not card_accepted(launch_spec.role_card) \reject \with permissions_not_accepted
\sort launch_spec entity
\resolve card_accepted - missing
\resolve launch_spec rust:anvil-agents::launcher::LaunchSpec exact
\resolve launch_spec.role_card - missing
\resolve permissions_not_accepted - missing
\obligation refuse_and_unchanged \min_activations 10
\rule REF-03 \hash f50f56627736cec348d3a3aa3436babde0ec0c802b6415c31ad9565b70099851
\canonical \refusal REF-03 \when \not tool_call.action \in agent_session.role_card.actions \reject \with role_forbidden
\sort agent_session entity
\resolve agent_session - missing
\resolve role_forbidden - missing
\resolve tool_call rust:anvil::mcp::server::Server::tool_call exact
\resolve tool_call.action - missing
\obligation refuse_and_unchanged \min_activations 10
