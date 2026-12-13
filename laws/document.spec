\spec document \rigor Full \law_hash a7c983723707209937a7aff28155e7da1b9e3a3c19d70c7489c380559ce205c8
\rule INV-02 \hash e20829bfb9c93a9dafad009e4cebf7d86f48849b4a37cbc5f0841e4d9f43747e
\canonical \invariant INV-02 \forall work_doc \in work_story.work_docs \ensure work_doc.revisions = work_doc.last_n
\sort work_story entity
\resolve work_story - missing
\obligation holds \min_activations 10
\rule REF-02 \hash 91e3b75723cd5fa49520fa4e4a269f0f0fed53769cbb76471311fe308b484889
\canonical \refusal REF-02 \when work_doc.state \in [Waiting, Approved] \reject \with doc_not_open
\resolve doc_not_open - missing
\resolve work_doc - missing
\obligation refuse_and_unchanged \min_activations 10
\rule TR-02 \hash a64110dd7c013f2e8af10a8e33b9b4ab3e2e9632641f9211288e7461028c9dac
\canonical \transition TR-02 \forall work_doc \in work_story.work_docs \initial work_doc.state = Absent \allow work_doc.state Absent \becomes Open \allow work_doc.state Open \becomes Waiting \allow work_doc.state Waiting \becomes Approved \allow work_doc.state Waiting \becomes Open \allow work_doc.state Approved \becomes Open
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
