//! Predictions of an extractor for a case, in the shape `score` reads (ST-26 RG-ST26-11).

use std::collections::BTreeMap;

use super::case::{self, Category};
use crate::extract::{self, ExtractError, Extracted};
use crate::facts::{Reader, Snapshot};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Extractor {
    Structural,
    Baseline,
}

fn category(c: extract::Category) -> Category {
    match c {
        extract::Category::Dependency => Category::Dependency,
        extract::Category::PublicApi => Category::PublicApi,
        extract::Category::Module => Category::Module,
        extract::Category::Migration => Category::Migration,
        extract::Category::Config => Category::Config,
    }
}

pub fn predict(
    extractor: Extractor,
    base: &Snapshot,
    head: &Snapshot,
    changed: &[String],
    readers: &[&dyn Reader],
) -> Result<Vec<case::Decision>, ExtractError> {
    let Extracted { decisions, .. } = match extractor {
        Extractor::Structural => extract::extract(base, head, changed, readers)?,
        Extractor::Baseline => extract::baseline::baseline(base, head, changed)?,
    };
    Ok(decisions
        .into_iter()
        .map(|d| case::Decision {
            category: category(d.category),
            files: d.files,
            summary: Some(d.summary),
        })
        .collect())
}

/// A TOML basic string.
fn q(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The predictions file: `category` and `files` only, as `parse_predictions` accepts.
pub fn render(predictions: &BTreeMap<String, Vec<case::Decision>>) -> String {
    let mut out = String::from("format = 1\n");
    for (id, decisions) in predictions {
        out.push_str(&format!("\n[[case]]\nid = {}\n", q(id)));
        for d in decisions {
            let files: Vec<String> = d.files.iter().map(|f| q(f)).collect();
            out.push_str(&format!(
                "\n[[case.decision]]\ncategory = {}\nfiles = [{}]\n",
                q(d.category.name()),
                files.join(", ")
            ));
        }
    }
    out
}
