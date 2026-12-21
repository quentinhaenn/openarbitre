\spec cycle \rigor Full \law_hash 5d86674d5c33a0b8222c4d6dd3dbed537dff5918b8aeb1d935d687a190b0ec99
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
\explored 0 4
\terminal record_row=Final
