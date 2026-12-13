\spec task \rigor Full \law_hash cb26502c2ac6a2240e5b68081f6b2100733e4a32a4a64810cb183f8eb37b7fcc
\rule INV-01 \hash 2c0aaaad687a4d0da085050c20f29d8b4028fa12bb2a6127981581e7207fbcb6
\canonical \invariant INV-01 \forall work_task \in work_story.work_tasks \ensure work_task.state \in [InProgress, Done] \implies work_task.started > 0
\sort work_story entity
\resolve work_story - missing
\obligation holds \min_activations 10
\example out work_task.started = 0
\example in work_task.started = 1
\checks rust:anvil-agents::tests::card::the_mode_has_two_variants_and_defaults_to_the_strict_one
\checks rust:anvil-agents::tests::claude_code::no_card_launches_in_mode_default_and_tools_follow_the_card
\rule REF-01 \hash 2d7b2c92dead7a981e48d746ae5849a5b7f1eb14f8b3c2e7d286a108fa49088c
\canonical \refusal REF-01 \when work_task.state = Todo \and work_task.next = Done \reject \with task_transition_refused
\resolve task_transition_refused - missing
\resolve work_task - missing
\obligation refuse_and_unchanged \min_activations 10
\checks rust:anvil-agents::tests::card::a_launch_for_a_role_without_a_card_is_refused_no_role_card
\checks rust:anvil::tests::agents_session::a_role_without_a_card_is_refused_before_anything_and_leaves_nothing_behind
\rule TR-01 \hash 1e651cc0c1561049f97da455b40769d653db0c96798bcb1689d388b5c2e1a995
\canonical \transition TR-01 \forall work_task \in work_story.work_tasks \initial work_task.state = Todo \allow work_task.state Todo \becomes InProgress \allow work_task.state Todo \becomes Blocked \allow work_task.state InProgress \becomes Done \allow work_task.state InProgress \becomes Blocked \allow work_task.state Blocked \becomes InProgress \allow work_task.state Done \becomes InProgress \allow work_task.state Todo \becomes Removed \allow work_task.state InProgress \becomes Removed \allow work_task.state Blocked \becomes Removed \allow work_task.state Done \becomes Removed
\sort work_story entity
\resolve work_story - missing
\obligation allowed_succeed_others_refused \min_activations 10
\explored 0 1
\explored 1 5
\explored 2 25
\explored 3 125
\explored 4 625
\explored 5 3125
\explored 6 15625
\explored 7 78125
\explored 8 390625
\terminal 
\terminal work_story.work_tasks[0].state=Removed
\terminal work_story.work_tasks[0].state=Removed,work_story.work_tasks[1].state=Removed
\terminal work_story.work_tasks[0].state=Removed,work_story.work_tasks[1].state=Removed,work_story.work_tasks[2].state=Removed
\terminal work_story.work_tasks[0].state=Removed,work_story.work_tasks[1].state=Removed,work_story.work_tasks[2].state=Removed,work_story.work_tasks[3].state=Removed
\terminal work_story.work_tasks[0].state=Removed,work_story.work_tasks[1].state=Removed,work_story.work_tasks[2].state=Removed,work_story.work_tasks[3].state=Removed,work_story.work_tasks[4].state=Removed
\terminal work_story.work_tasks[0].state=Removed,work_story.work_tasks[1].state=Removed,work_story.work_tasks[2].state=Removed,work_story.work_tasks[3].state=Removed,work_story.work_tasks[4].state=Removed,work_story.work_tasks[5].state=Removed
\terminal work_story.work_tasks[0].state=Removed,work_story.work_tasks[1].state=Removed,work_story.work_tasks[2].state=Removed,work_story.work_tasks[3].state=Removed,work_story.work_tasks[4].state=Removed,work_story.work_tasks[5].state=Removed,work_story.work_tasks[6].state=Removed
\terminal work_story.work_tasks[0].state=Removed,work_story.work_tasks[1].state=Removed,work_story.work_tasks[2].state=Removed,work_story.work_tasks[3].state=Removed,work_story.work_tasks[4].state=Removed,work_story.work_tasks[5].state=Removed,work_story.work_tasks[6].state=Removed,work_story.work_tasks[7].state=Removed
