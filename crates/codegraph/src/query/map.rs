//! `map` and `symbol` (ST-113).

use crate::{Kind, Project, Vis};

impl Project {
    /// Files whose path starts with `prefix`, sorted by path, each with its `pub` skeletons (no impl, module, test):
    /// `"<path>\n  <skeleton>\n..."`. Skeletons are one line, body dropped.
    pub fn map(&self, prefix: &str) -> String {
        let mut out = String::new();
        for (path, syms) in self.by_file() {
            if !path.starts_with(prefix) {
                continue;
            }
            let lines: String = syms
                .iter()
                .filter(|s| {
                    s.node.vis == Vis::Pub
                        && !matches!(s.node.kind, Kind::Impl | Kind::Module)
                        && !s.node.is_test
                })
                .map(|s| format!("  {}\n", s.one_line()))
                .collect();
            if !lines.is_empty() {
                out.push_str(path);
                out.push('\n');
                out.push_str(&lines);
            }
        }
        out
    }

    /// Ids by the symbol's own name (last path segment), case-insensitive: exact, then prefix, then substring;
    /// ties by id; at most 20.
    pub fn symbol(&self, query: &str) -> Vec<String> {
        let q = query.to_lowercase();
        let mut hits: Vec<(u8, &str)> = self
            .symbols
            .iter()
            .filter_map(|s| {
                let name = s.node.path.last()?.to_lowercase();
                let rank = if name == q {
                    0
                } else if name.starts_with(&q) {
                    1
                } else if name.contains(&q) {
                    2
                } else {
                    return None;
                };
                Some((rank, s.id.as_str()))
            })
            .collect();
        hits.sort();
        hits.into_iter().take(20).map(|h| h.1.to_string()).collect()
    }
}
