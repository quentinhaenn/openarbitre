% What compile would print for three rules (hand-computed; hashes elided).
\spec chantier \law_hash <elided>
\rule TR-01 \hash <elided>
\sort phase.state enum [Closed, InProgress, ToValidate, Validated] ; phase.pilot enum [No, Yes]
\resolve phase.state rust:arbitre_agents::chantier::Phase::state exact
\resolve Closed rust:arbitre_agents::chantier::State::Closed exact
\resolve phase.pilot rust:arbitre_agents::chantier::Phase::pilot sort_mismatch bool
\explored 4 states, 9 moves, 0 unreachable, 0 contradiction
\terminal none
\obligation allowed_succeed_others_refused \min_activations 10
\checks none
\rule REF-01 \hash <elided>
\sort work_item.end enum [None]
\resolve work_item missing
\resolve chantier_ended rust:arbitre_agents::refusal::CHANTIER_ENDED exact
\obligation refuse_and_unchanged \min_activations 10
\checks none
\rule REF-04 \hash <elided>
\sort length(note) int
\resolve length missing
\resolve phase_invalid rust:arbitre_agents::refusal::PHASE_INVALID exact
\example accept length(note) = 500
\example reject length(note) = 501
\obligation refuse_and_unchanged \min_activations 10
\checks none
