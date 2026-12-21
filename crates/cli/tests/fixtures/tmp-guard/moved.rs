struct Rig {
    dir: Tmp,
    _dir: Tmp,
}

fn a_guard_moved_into_a_thread() {
    std::thread::spawn(move || run(tmp_guard("a")));
}

fn a_guard_in_a_field() {
    let rig = Rig {
        dir: tmp_guard("b"),
        _dir: tmp_guard("c"),
    };
    drop(rig);
}
