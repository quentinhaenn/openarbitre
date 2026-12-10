\spec pricing \rigor Full \law_hash c95f9174d675cd5ce7e31db8fd6a754e65142080c665a34880f0a695e5d4410c
\rule DEG-01 \hash a2ea8669f64e94eae2b33e9640f782a40f1549bd49a6e7c377fb64940b8dedf4
\canonical \degraded DEG-01 \when stock_service \unavailable \ensure final_price = catalogue_price \and auto_discount = 0%
\sort auto_discount percent ; catalogue_price from_code ; final_price from_code
\resolve auto_discount rust:pricing::Quote::auto_discount exact
\resolve catalogue_price rust:pricing::Quote::catalogue_price exact
\resolve final_price rust:pricing::Quote::final_price exact
\resolve stock_service rust:pricing::StockService exact
\obligation fallback_holds \min_activations 10
\example out auto_discount = -1%
\example in auto_discount = 0%
\example out auto_discount = 1%
\checks rust:pricing::tests::stock_down_falls_back
\rule INV-01 \hash 6c3550574c7376d1641243e89862f5fcb71a4656e69a08dc392509ba93df8a7c
\canonical \invariant INV-01 \forall quote \except profile = Employee \ensure quote.final_price >= quote.cost_price
\sort profile enum [Employee, Management] ; quote entity ; quote.cost_price numeric ; quote.final_price numeric
\resolve Employee rust:pricing::Profile::Employee exact
\resolve profile rust:pricing::Profile exact
\resolve quote rust:pricing::Quote exact
\resolve quote.cost_price rust:pricing::Quote::cost_price exact
\resolve quote.final_price rust:pricing::Quote::final_price exact
\obligation holds \min_activations 10
\checks rust:pricing::tests::margin_floor_holds
\rule POL-01 \hash a437a6d4d5ee920166bab1352ec2c2b57ac72446c4138d2045fe2f030788709a
\canonical \policy POL-01 \only Pilot \may authorize(go_gesture) \when target = Production \forbid Agent \from edit(ci_zones)
\sort go_gesture entity ; target enum [Production]
\resolve Production rust:pricing::TargetKind::Production exact
\resolve authorize rust:pricing::authorize exact
\resolve ci_zones rust:pricing::CI_ZONES exact
\resolve edit rust:pricing::edit exact
\resolve go_gesture rust:pricing::GoGesture exact
\resolve target rust:pricing::GoGesture::target exact
\obligation matrix \min_activations 10
\checks rust:pricing::tests::only_pilot_authorizes
\rule PROP-01 \hash d9e32ead52658ac2dfdf6f0f06f169d85fced9a88ad7f8e65e76612f17c8458f
\canonical \property PROP-01 \forall request \given stock_a < stock_b \ensure price(request, stock_a) >= price(request, stock_b)
\sort request entity ; stock_a numeric ; stock_b numeric
\resolve price rust:pricing::price exact
\resolve request rust:pricing::Request exact
\resolve stock_a rust:pricing::Request::stock_a exact
\resolve stock_b rust:pricing::Request::stock_b exact
\obligation holds_on_pairs \min_activations 10
\checks rust:pricing::tests::scarcity_raises_price
\rule REF-01 \hash 60ee51bf22bd58ec3f87e09f6699634bca82a2bd474c17549566172b4a45d88d
\canonical \refusal REF-01 \when discount > 50% \and profile != Management \reject \with authorization_required
\sort discount percent ; profile enum [Employee, Management]
\resolve Management rust:pricing::Profile::Management exact
\resolve authorization_required rust:pricing::AUTHORIZATION_REQUIRED exact
\resolve discount rust:pricing::Quote::discount exact
\resolve profile rust:pricing::Profile exact
\obligation refuse_and_unchanged \min_activations 10
\example out discount = 50%
\example in discount = 51%
\checks rust:pricing::tests::discount_above_half_is_refused
\rule TMP-01 \hash 4deaab49b01fc287aa12a44e0caa521963e1e48fa033e8bd2ece40baf5e4a687
\canonical \temporal TMP-01 \when go_gesture \created \expires_in 7200000ms \unless validated_by(Pilot) \then go_gesture.status \becomes Expired
\sort go_gesture entity ; go_gesture.status enum [Expired]
\resolve Expired rust:pricing::GestureStatus::Expired exact
\resolve go_gesture rust:pricing::GoGesture exact
\resolve go_gesture.status rust:pricing::GoGesture::status exact
\resolve validated_by rust:pricing::validated_by exact
\obligation probes_around_deadline \min_activations 10
\example probe expires_in = 7199999ms
\example probe expires_in = 7200000ms
\example probe expires_in = 7200001ms
\checks rust:pricing::tests::request_expires
\rule TR-01 \hash 7660f257400399646e0b462442bd12b2bd06cff9172f3740e4a9bf5454fdee87
\canonical \transition TR-01 \initial quote.status = Draft \allow quote.status Draft \becomes Sent \allow quote.status Sent \becomes Signed \forbid quote.final_price \changes \given quote.status \was Signed
\sort quote entity ; quote.final_price numeric ; quote.status enum [Draft, Sent, Signed]
\resolve Draft rust:pricing::Status::Draft exact
\resolve Sent rust:pricing::Status::Sent exact
\resolve Signed rust:pricing::Status::Signed exact
\resolve quote rust:pricing::Quote exact
\resolve quote.final_price rust:pricing::Quote::final_price exact
\resolve quote.status rust:pricing::Quote::status exact
\obligation allowed_succeed_others_refused \min_activations 10
\checks rust:pricing::tests::signed_quote_is_frozen
\explored 0 3
\terminal quote.status=Signed,go_gesture.status=Expired,TMP-01.armed=0
