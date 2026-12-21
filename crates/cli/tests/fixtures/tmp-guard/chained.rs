fn a_chained_join() {
    let store = tmp_guard("a").join("anvil.db");
    drop(store);
}

fn a_chained_canonicalize() {
    let dir = tmp("b").canonicalize().unwrap();
    drop(dir);
}
