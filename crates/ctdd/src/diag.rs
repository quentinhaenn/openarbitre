use alloc::string::String;

/// A located error; `line` and `col` are 1-based, counted on the raw file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub line: u32,
    pub col: u32,
    pub message: String,
}
