fn listed_ok() {
    let home = tmp_outside_repo("a");
    drop(home);
}

fn listed_ctx_ok() {
    let c = ctx_outside_repo("b");
    drop(c);
}

fn unlisted() {
    let home = tmp_outside_repo("c");
    drop(home);
}

fn listed_missing() {
    let home = tmp_guard("d");
    drop(home);
}
