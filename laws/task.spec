\spec task \rigor Full \law_hash 864e94da8808cafb2c284807d7a6bf51d0382687cf93f44429452a5d5988b1ac
\rule INV-01 \hash 2c0aaaad687a4d0da085050c20f29d8b4028fa12bb2a6127981581e7207fbcb6
\canonical \invariant INV-01 \forall work_task \in work_story.work_tasks \ensure work_task.state \in [InProgress, Done] \implies work_task.started > 0
\sort work_story entity
\resolve work_story - missing
\obligation holds \min_activations 10
\example out work_task.started = 0
\example in work_task.started = 1
\rule REF-01 \hash 2d7b2c92dead7a981e48d746ae5849a5b7f1eb14f8b3c2e7d286a108fa49088c
\canonical \refusal REF-01 \when work_task.state = Todo \and work_task.next = Done \reject \with task_transition_refused
\resolve task_transition_refused - missing
\resolve work_task - missing
\obligation refuse_and_unchanged \min_activations 10
\rule TR-01 \hash 1062e9a73bdf94c4b302b4dc1236923fb3cfc55e53928eb58c961887a3332d64
\canonical \transition TR-01 \forall work_task \in work_story.work_tasks \initial work_task.state = Todo \allow work_task.state Todo \becomes InProgress \allow work_task.state Todo \becomes Blocked \allow work_task.state InProgress \becomes Done \allow work_task.state InProgress \becomes Blocked \allow work_task.state Blocked \becomes InProgress \allow work_task.state Done \becomes InProgress
\sort work_story entity
\resolve work_story - missing
\obligation allowed_succeed_others_refused \min_activations 10
\explored 0 1
\explored 1 4
\explored 2 16
\explored 3 64
\explored 4 256
\explored 5 1024
\explored 6 4096
\explored 7 16384
\explored 8 65536
\terminal 
