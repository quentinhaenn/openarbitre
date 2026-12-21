fn a_plain_binding() {
    let home = tmp_guard("a");
    let store = home.join("anvil.db");
    drop(store);
}

fn a_helper_that_returns_the_guard() -> (Tmp, Env) {
    let dir = tmp_guard("b");
    let env = Env { store: dir.join("anvil.db") };
    (dir, env)
}
