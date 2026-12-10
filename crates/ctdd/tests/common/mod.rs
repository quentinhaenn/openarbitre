#![allow(dead_code)]
pub mod fake;
use arbitre_ctdd::{ast::Law, model::State, parse::parse};

pub fn law(src: &str) -> Law {
    let (law, diags) = parse(src);
    assert_eq!(diags, vec![], "fixture must parse clean");
    law
}

/// `st("CITV", "ICC")`: one char per variable, the char's position in `alphabet` is the member index.
pub fn st(alphabet: &str, s: &str) -> State {
    State(
        s.chars()
            .map(|c| alphabet.find(c).expect("char in alphabet") as u8)
            .collect(),
    )
}

pub fn show(alphabet: &str, s: &State) -> String {
    let a: Vec<char> = alphabet.chars().collect();
    s.0.iter().map(|&i| a[i as usize]).collect()
}
