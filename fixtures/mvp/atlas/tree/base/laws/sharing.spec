\spec sharing \rigor Full \law_hash 6a044d6b1c264307e1c6ce983ee8a55b9565f594e5defe1ac86f480f445c97ff
\rule REF-01 \hash 8acd23f4b089e2cd30c351c42ddd4e8e4d835b895a79306cd4355e5385c9f1ef
\canonical \refusal REF-01 \when request.at >= link.ends_at \reject \with link_expired
\sort link entity ; link.ends_at numeric ; request entity ; request.at numeric
\resolve link rust:atlas::share::Link exact
\resolve link.ends_at rust:atlas::share::Link::ends_at exact
\resolve link_expired rust:atlas::share::LINK_EXPIRED exact
\resolve request rust:atlas::share::Request exact
\resolve request.at rust:atlas::share::Request::at exact
\obligation refuse_and_unchanged \min_activations 10
\checks rust:atlas::tests::expiry::first_open_refused
\checks rust:atlas::tests::expiry::next_page_refused_after_noon
\checks rust:atlas::tests::expiry::refusal_names_link_expired
