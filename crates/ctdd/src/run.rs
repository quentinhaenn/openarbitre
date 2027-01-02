//! The pure rules of the sealed run (ST-255): the outcome of a run read from cargo's output,
//! the program that runs a test file, the arguments of the command. Plain data only: this
//! module knows neither cargo's JSON, nor a process, nor a file. Skeleton stubs, red until
//! the code phase writes the rules.

use alloc::string::String;
use alloc::vec::Vec;

use crate::lock::Ran;

/// A cargo target as plain data, its paths already resolved by the wiring (RG-255-3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub name: String,
    pub kinds: Vec<String>,
    pub src_path: String,
}

/// The program that runs a test file (RG-252-7, RG-255-3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Program {
    Lib,
    Bins,
    Test(String),
}

/// The outcome of a sealed run, read from the lines of cargo's output (RG-255-2).
pub fn outcome_of(_stdout: &str, _ok: bool, _name: &str) -> Option<Ran> {
    todo!("ST-255 skeleton: the code phase writes the rule")
}

/// The program that runs `file` of the package, over plain data (RG-255-3).
pub fn program_of(_targets: &[Target], _file: &str, _resolved: &str) -> Program {
    todo!("ST-255 skeleton: the code phase writes the rule")
}

/// The arguments after `cargo` that run the sealed test `name` (RG-255-4).
pub fn sealed_args(_manifest: &str, _program: &Program, _name: &str) -> Vec<String> {
    todo!("ST-255 skeleton: the code phase writes the rule")
}
