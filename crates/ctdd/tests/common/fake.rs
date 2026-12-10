//! In-memory `Symbols` (ST-132 AC-2). Ids are `rust:pricing::...`.
use arbitre_ctdd::symbols::{Sym, SymKind, Symbols, TaggedTest};
use std::cell::RefCell;

#[derive(Default)]
pub struct FakeSymbols {
    syms: Vec<Sym>,
    tests: Vec<TaggedTest>,
    /// Every `lookup` argument, in call order.
    pub lookups: RefCell<Vec<String>>,
}

fn sym(id: &str, kind: SymKind, ty: &str, members: &[&str]) -> Sym {
    Sym {
        id: id.into(),
        kind,
        ty: ty.into(),
        members: members.iter().map(|m| m.to_string()).collect(),
    }
}

impl FakeSymbols {
    pub fn new() -> Self {
        Self::default()
    }

    /// A struct `id` (full id) with `(field, type)` pairs.
    pub fn strukt(mut self, id: &str, fields: &[(&str, &str)]) -> Self {
        let names: Vec<&str> = fields.iter().map(|f| f.0).collect();
        self.syms.push(sym(id, SymKind::Type, "", &names));
        for (f, ty) in fields {
            self.syms
                .push(sym(&format!("{id}::{f}"), SymKind::Field, ty, &[]));
        }
        self
    }

    pub fn enm(mut self, id: &str, variants: &[&str]) -> Self {
        self.syms.push(sym(id, SymKind::Enum, "", variants));
        for v in variants {
            self.syms
                .push(sym(&format!("{id}::{v}"), SymKind::Variant, "", &[]));
        }
        self
    }

    pub fn func(mut self, id: &str) -> Self {
        self.syms.push(sym(id, SymKind::Fn, "", &[]));
        self
    }

    pub fn konst(mut self, id: &str) -> Self {
        self.syms.push(sym(id, SymKind::Const, "", &[]));
        self
    }

    pub fn test(mut self, id: &str, tags: &[&str]) -> Self {
        self.tests.push(TaggedTest {
            id: id.into(),
            tags: tags.iter().map(|t| t.to_string()).collect(),
        });
        self
    }

    /// The T-2 fake: `Quote{final_price, cost_price}`, `Profile{Employee, Management}`, `fn price`, `const AUTHORIZATION_REQUIRED`.
    pub fn minimal() -> Self {
        Self::new()
            .strukt(
                "rust:pricing::Quote",
                &[("final_price", "u64"), ("cost_price", "u64")],
            )
            .enm("rust:pricing::Profile", &["Employee", "Management"])
            .func("rust:pricing::price")
            .konst("rust:pricing::AUTHORIZATION_REQUIRED")
    }

    /// Everything `tests/laws/pricing.law` names, one tagged test per rule.
    pub fn pricing() -> Self {
        Self::new()
            .strukt(
                "rust:pricing::Quote",
                &[
                    ("final_price", "u64"),
                    ("cost_price", "u64"),
                    ("catalogue_price", "u64"),
                    ("discount", "u8"),
                    ("auto_discount", "u8"),
                    ("status", "rust:pricing::Status"),
                ],
            )
            .enm("rust:pricing::Status", &["Draft", "Sent", "Signed"])
            .enm("rust:pricing::Profile", &["Employee", "Management"])
            .strukt(
                "rust:pricing::GoGesture",
                &[
                    ("status", "rust:pricing::GestureStatus"),
                    ("target", "rust:pricing::TargetKind"),
                ],
            )
            .enm("rust:pricing::GestureStatus", &["Expired"])
            .enm("rust:pricing::TargetKind", &["Production"])
            .strukt(
                "rust:pricing::Request",
                &[("stock_a", "u64"), ("stock_b", "u64")],
            )
            .strukt("rust:pricing::StockService", &[])
            .konst("rust:pricing::AUTHORIZATION_REQUIRED")
            .konst("rust:pricing::CI_ZONES")
            .func("rust:pricing::price")
            .func("rust:pricing::authorize")
            .func("rust:pricing::edit")
            .func("rust:pricing::validated_by")
            .test("rust:pricing::tests::stock_down_falls_back", &["DEG-01"])
            .test("rust:pricing::tests::margin_floor_holds", &["INV-01"])
            .test("rust:pricing::tests::only_pilot_authorizes", &["POL-01"])
            .test("rust:pricing::tests::scarcity_raises_price", &["PROP-01"])
            .test(
                "rust:pricing::tests::discount_above_half_is_refused",
                &["REF-01"],
            )
            .test("rust:pricing::tests::request_expires", &["TMP-01"])
            .test("rust:pricing::tests::signed_quote_is_frozen", &["TR-01"])
    }
}

fn last(id: &str) -> &str {
    id.rsplit("::").next().unwrap_or(id)
}

impl Symbols for FakeSymbols {
    fn lookup(&self, name: &str) -> Vec<Sym> {
        self.lookups.borrow_mut().push(name.to_string());
        self.syms
            .iter()
            .filter(|s| last(&s.id) == name)
            .cloned()
            .collect()
    }

    fn member(&self, owner: &str, name: &str) -> Vec<Sym> {
        let id = format!("{owner}::{name}");
        self.syms.iter().filter(|s| s.id == id).cloned().collect()
    }

    fn tagged_tests(&self) -> Vec<TaggedTest> {
        self.tests.clone()
    }
}
