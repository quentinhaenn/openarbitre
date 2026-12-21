fn a_discarded_guard() {
    let _ = tmp_guard("a");
}

fn a_discarded_tuple() {
    let (_, env) = tmp_guard("b");
    drop(env);
}
