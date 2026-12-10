//! The model of one file. `Debug` output is its serialization (digest in AC-6).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Module,
    Struct,
    Enum,
    Trait,
    Impl,
    Fn,
    Const,
    Type,
    Macro,
    /// TypeScript (ST-111); a TS `type` alias is `Type`.
    Interface,
    Component,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vis {
    Pub,
    PubCrate,
    Priv,
}

/// The item node itself (doc comments and attributes excluded). Lines 1-based, bytes 0-based, end exclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start_byte: usize,
    pub end_byte: usize,
    pub start_line: usize,
    pub end_line: usize,
}

/// A struct field or an enum variant; `ty` is the field type as written (whitespace-normalized), empty for variants and unit fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub name: String,
    pub ty: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolNode {
    /// `path` joined by `::`; an impl block is `impl Trait for Type` / `impl Type`.
    pub symbol_id: String,
    /// Local path inside the file; methods are scoped by their type: `["Z", "union"]`.
    pub path: Vec<String>,
    pub kind: Kind,
    pub vis: Vis,
    pub span: Span,
    /// Doc comments and attributes kept, body dropped (struct/enum keep their fields).
    pub signature_skeleton: String,
    /// SHA-256 hex of the body's token stream, comments and whitespace excluded.
    pub body_hash: String,
    pub is_test: bool,
    /// Law ids (`RG-n`, `INV-n`, `REF-n`, ...) from `// CTDD:` comments directly above a test.
    pub tags: Vec<String>,
    /// Field names of a struct, variant names of an enum, in source order; empty otherwise.
    pub members: Vec<Member>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeKind {
    Imports,
    Calls,
    UsesType,
    Implements,
    TestedBy,
}

/// `from` is a `symbol_id` ("" = file level); `to` is a path as written (`use` aliases resolved) or a `symbol_id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeEdge {
    pub from: String,
    pub to: String,
    pub kind: EdgeKind,
}

/// An item a bare `pub` makes public (ST-119, moved from `arbitre-diff`'s structure reader).
/// `kind` is `fn`, `struct`, `enum`, `union`, `type`, `const`, `static`, `use`, `mod` or `trait`;
/// `path` is relative to the file's module; `signature` is the tokens joined by one space.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicItem {
    pub kind: String,
    pub path: String,
    pub signature: String,
    pub line: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileIndex {
    /// Paths, `use` leaves, calls and typed bindings of the file (ST-119: what `arbitre-diff` reads).
    pub facts: crate::rust::parse::FileFacts,
    /// Empty when the file does not parse or is under `#[cfg(test)]` (ST-119).
    pub public: Vec<PublicItem>,
    pub symbols: Vec<SymbolNode>,
    pub edges: Vec<CodeEdge>,
    /// First syntax error: (byte offset, detail); what parsed is still indexed.
    pub error: Option<(usize, String)>,
}
