\spec document \rigor Full \law_hash 99bd4bb265880aacd59d309ecdb848585ca71d8742d4b3d00ac75fd5cd89713c
\rule INV-02 \hash e20829bfb9c93a9dafad009e4cebf7d86f48849b4a37cbc5f0841e4d9f43747e
\canonical \invariant INV-02 \forall work_doc \in work_story.work_docs \ensure work_doc.revisions = work_doc.last_n
\sort work_story entity
\resolve work_story - missing
\obligation holds \min_activations 10
\rule REF-02 \hash 584d189ef2e356b3cd83b2a39dddaada133b41d3a3c460ff55a66adaef5e57be
\canonical \refusal REF-02 \when work_doc.state \in [Waiting, Approved, Closed] \reject \with doc_not_open
\resolve doc_not_open - missing
\resolve work_doc - missing
\obligation refuse_and_unchanged \min_activations 10
\rule TR-02 \hash 60e5354d676f8cf389944a8303aee3bea8ecb80a50c8d203cfa30e254142afc3
\canonical \transition TR-02 \forall work_doc \in work_story.work_docs \initial work_doc.state = Absent \allow work_doc.state Absent \becomes Open \allow work_doc.state Open \becomes Waiting \allow work_doc.state Waiting \becomes Approved \allow work_doc.state Waiting \becomes Open \allow work_doc.state Approved \becomes Open \allow work_doc.state Open \becomes Closed \allow work_doc.state Waiting \becomes Closed \allow work_doc.state Approved \becomes Closed \allow work_doc.state Closed \becomes Open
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
