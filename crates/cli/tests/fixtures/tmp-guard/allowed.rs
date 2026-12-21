fn an_allowed_site() {
    let store = tmp_guard("a").join("anvil.db");
    drop(store);
}
