\spec cycle \rigor Full \law_hash 4cd87b73bcbd24557a5e18eb3d638163f6e9d4e4a5a89c2765f860be64c959ca
\rule TR-04 \hash d0fd7c94706e79e183eb08a2441f2ff8ad1d52e4a6bfe99414ec4bfa80dea86f
\canonical \transition TR-04 \initial record_row = InProgress \allow record_row InProgress \becomes ToValidate \allow record_row InProgress \becomes AllValidated \allow record_row ToValidate \becomes AllValidated \allow record_row ToValidate \becomes InProgress \allow record_row AllValidated \becomes InProgress \allow record_row InProgress \becomes Final \allow record_row ToValidate \becomes Final \allow record_row AllValidated \becomes Final
\sort record_row enum [AllValidated, Final, InProgress, ToValidate]
\resolve AllValidated rust:anvil-agents::transition::RecordRow::AllValidated exact
\resolve Final rust:anvil-agents::transition::RecordRow::Final exact
\resolve InProgress rust:anvil-agents::transition::RecordRow::InProgress exact
\resolve ToValidate rust:anvil-agents::transition::RecordRow::ToValidate exact
\resolve record_row rust:anvil-agents::transition::RecordRow exact
\obligation allowed_succeed_others_refused \min_activations 10
\checks rust:anvil-agents::tests::transition::all_yields_the_cells_of_cell_for_every_pair
\checks rust:anvil-agents::tests::transition::cycle_law_allowed_moves_equal_table_all
\checks rust:anvil-agents::tests::transition::table_cells_match_rg_208_11
\rule TR-05 \hash 37c2c3cc51b929f577a3d26f50cfe866761c7e6a93b555cf2ce19da99253a541
\canonical \transition TR-05 \initial session_life = Reserved \allow session_life Reserved \becomes Running \allow session_life Reserved \becomes Lost \allow session_life Reserved \becomes Ended \allow session_life Running \becomes Lost \allow session_life Running \becomes Ended \allow session_life Lost \becomes Running \allow session_life Lost \becomes Ended \allow session_life Reserved \becomes Released \allow session_life Running \becomes Released \allow session_life Lost \becomes Released \allow session_life Ended \becomes Released
\sort session_life enum [Ended, Lost, Released, Reserved, Running]
\resolve Ended rust:anvil-agents::session::SessionLife::Ended exact
\resolve Lost rust:anvil-agents::session::SessionLife::Lost exact
\resolve Released rust:anvil-agents::session::SessionLife::Released exact
\resolve Reserved rust:anvil-agents::session::SessionLife::Reserved exact
\resolve Running rust:anvil-agents::session::SessionLife::Running exact
\resolve session_life rust:anvil-agents::session::SessionLife exact
\obligation allowed_succeed_others_refused \min_activations 10
\checks rust:anvil-agents::tests::session_lifecycle::cycle_law_session_moves_equal_lifecycle_table
\explored 0 20
\terminal record_row=Final,session_life=Released
