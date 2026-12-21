fn store_path() -> PathBuf {
    let dir = tmp_guard("a");
    dir.join("anvil.db")
}

fn store_with_guard() -> (Tmp, PathBuf) {
    let dir = tmp_guard("b");
    let p = dir.join("anvil.db");
    (dir, p)
}
