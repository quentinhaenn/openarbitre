\spec task \rigor Full \law_hash d97b64b08e82df67861eaa339fe9bbeeb5474470d190686cc00954de4c635d17
\rule INV-04 \hash f62b104874fb82712627f8e7c3c266dc89f7f66e289ffb482ecd18cc0ce3e7b7
\canonical \invariant INV-04 \forall work_task \ensure work_task.status \in [InProgress, Done] \implies work_task.started > 0
\sort work_task entity ; work_task.started int ; work_task.status enum [Blocked, Done, InProgress, Removed, Todo]
\resolve Done rust:anvil-agents::work::TaskStatus::Done exact
\resolve InProgress rust:anvil-agents::work::TaskStatus::InProgress exact
\resolve work_task rust:anvil-agents::work::WorkTask exact
\resolve work_task.started rust:anvil-agents::work::WorkTask::started exact
\resolve work_task.status rust:anvil-agents::work::WorkTask::status exact
\obligation holds \min_activations 10
\example out work_task.started = 0
\example in work_task.started = 1
\checks rust:anvil-agents::tests::work_task::a_task_in_progress_or_done_has_a_start_time_after_any_legal_move
\checks rust:anvil-agents::tests::work_task::started_is_never_overwritten
\checks rust:anvil-agents::tests::work_task::started_is_set_on_the_first_in_progress
\checks rust:anvil::wiring::agents_work_tests::a_task_walks_the_table_with_the_clock_in_at_and_started
\rule REF-04 \hash b29973a9d30390882dadd807a82d939e2784eb45d97675d3f1cf1a963eff1ad4
\canonical \refusal REF-04 \forall task_move \when skips_a_step(task_move) \reject \with task_transition_refused
\resolve skips_a_step rust:anvil-agents::work::skips_a_step exact
\resolve task_move rust:anvil-agents::work::TaskMove exact
\resolve task_transition_refused rust:anvil-agents::refusal::TASK_TRANSITION_REFUSED exact
\obligation refuse_and_unchanged \min_activations 10
\checks rust:anvil-agents::tests::work_task::only_todo_to_done_skips_a_step
\checks rust:anvil-agents::tests::work_task::status_words_are_the_four_and_nothing_else
\checks rust:anvil-agents::tests::work_task::todo_to_done_is_refused_and_names_the_id
\checks rust:anvil::wiring::agents_work_tests::a_bad_task_write_is_refused_and_nothing_is_written
\rule TR-01 \hash 6622992e34453d4689bf100b06528de762b400d21df2a3b9f0f987ee7ab59e5d
\canonical \transition TR-01 \forall work_task \initial work_task.status = Todo \allow work_task.status Todo \becomes InProgress \allow work_task.status Todo \becomes Blocked \allow work_task.status InProgress \becomes Done \allow work_task.status InProgress \becomes Blocked \allow work_task.status Blocked \becomes InProgress \allow work_task.status Done \becomes InProgress \allow work_task.status Todo \becomes Removed \allow work_task.status InProgress \becomes Removed \allow work_task.status Blocked \becomes Removed \allow work_task.status Done \becomes Removed
\sort work_task entity ; work_task.status enum [Blocked, Done, InProgress, Removed, Todo]
\resolve Blocked rust:anvil-agents::work::TaskStatus::Blocked exact
\resolve Done rust:anvil-agents::work::TaskStatus::Done exact
\resolve InProgress rust:anvil-agents::work::TaskStatus::InProgress exact
\resolve Removed rust:anvil-agents::work::TaskStatus::Removed exact
\resolve Todo rust:anvil-agents::work::TaskStatus::Todo exact
\resolve work_task rust:anvil-agents::work::WorkTask exact
\resolve work_task.status rust:anvil-agents::work::WorkTask::status exact
\obligation allowed_succeed_others_refused \min_activations 10
\checks rust:anvil-agents::tests::work_task::a_replan_keeps_status_started_and_at_of_a_kept_id
\checks rust:anvil-agents::tests::work_task::a_replan_removes_an_absent_id_from_any_state_and_adds_new_ones_as_todo
\checks rust:anvil-agents::tests::work_task::a_replan_to_the_same_list_changes_nothing_but_notes
\checks rust:anvil-agents::tests::work_task::a_same_state_move_is_a_note_update_that_advances_at
\checks rust:anvil-agents::tests::work_task::done_goes_back_to_in_progress_and_keeps_started
\checks rust:anvil-agents::tests::work_task::every_cell_of_the_table_is_decided
\checks rust:anvil-agents::tests::work_task::removed_is_no_status_word_and_no_move_target
\checks rust:anvil-agents::tests::work_task::the_illegal_cells_are_exactly_these_six
\checks rust:anvil::wiring::agents_work_tests::a_bad_task_write_is_refused_and_nothing_is_written
\checks rust:anvil::wiring::agents_work_tests::a_task_walks_the_table_with_the_clock_in_at_and_started
\explored 0 5
\terminal work_task.status=Removed
