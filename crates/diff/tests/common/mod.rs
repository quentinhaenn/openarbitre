//! Test-only fake language reached through the public port (plan P-4, A-10).
//! `a/x.fake`: module `fake:a`; line `import b/c` = reference to `fake:b/c`;
//! a line `BROKEN` = unreadable file.

use arbitre_diff::facts::{
    Extraction, Location, QName, Reader, Reference, Scope, Snapshot, Unreadable,
};

pub struct Fake;

impl Reader for Fake {
    fn language(&self) -> &'static str {
        "fake"
    }
    fn separator(&self) -> &'static str {
        "/"
    }
    fn segment_ok(&self, s: &str) -> bool {
        !s.is_empty() && s.chars().all(|c| c.is_ascii_lowercase())
    }
    fn example(&self) -> &'static str {
        "a/b"
    }
    fn handles(&self, path: &str) -> bool {
        path.ends_with(".fake")
    }
    fn read(&self, snapshot: &Snapshot) -> Extraction {
        let mut out = Extraction::default();
        for path in snapshot.paths.iter().filter(|p| self.handles(p)) {
            let dir = path.rsplit_once('/').map_or("", |(d, _)| d);
            let segs: Vec<&str> = dir.split('/').collect();
            let from = QName::new("fake", "/", &segs);
            out.modules.push(from.clone());
            out.checked
                .push((path.clone(), Scope::Module(from.clone())));
            let text = snapshot.read(path).unwrap();
            let mut offset = 0;
            for line in text.split_inclusive('\n') {
                if let Some(t) = line.trim_end().strip_prefix("import ") {
                    let segs: Vec<&str> = t.split('/').collect();
                    out.references.push(Reference {
                        at: Location::at(path, &text, offset + "import ".len()),
                        from: from.clone(),
                        target: QName::new("fake", "/", &segs),
                    });
                } else if line.trim_end() == "BROKEN" {
                    out.unreadable.push(Unreadable {
                        path: path.clone(),
                        at: Location::at(path, &text, offset),
                        detail: "the reader could not parse this part (BROKEN)".into(),
                        scope: Scope::Module(from.clone()),
                    });
                }
                offset += line.len();
            }
        }
        out
    }
}
