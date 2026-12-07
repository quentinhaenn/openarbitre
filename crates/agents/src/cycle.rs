//! Cycle proposal (ST-76 RG-76-2): pure `propose(facts)`. Zones, the Full-paths list and the
//! frozen-contract files are read by the caller (`arbitre_diff::zones`); only the pilot confirms.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Size {
    S,
    M,
    L,
}

/// A zone declared on the base.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    Full,
    Std,
    Gen,
}

/// A file named in the sheet's task bullets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileFact {
    pub path: String,
    /// Zone on the base; `None` when no pattern covers it there (counts as `Full`).
    pub zone: Option<Zone>,
    /// Listed in `scripts/full-paths.toml` (RG-76-8).
    pub full_path: bool,
    /// One of the frozen-contract files `CONTRIBUTING.md` names.
    pub frozen: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    /// The size the pilot gives; the caller passes `L` until then (Full).
    pub size: Size,
    pub files: Vec<FileFact>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proposal {
    pub light: bool,
    /// Ids, in order, without repeats; empty exactly when `light`.
    pub reasons: Vec<&'static str>,
}

/// Light only if size S or M, at least one file, and every file `Gen` or `Std` on the base,
/// outside the Full-paths list and the frozen contract (`docs/decisions/light-cycle.md`).
pub fn propose(f: &Facts) -> Proposal {
    let mut reasons = Vec::new();
    let mut add = |r: &'static str| {
        if !reasons.contains(&r) {
            reasons.push(r);
        }
    };
    if f.size == Size::L {
        add("size_l");
    }
    if f.files.is_empty() {
        add("no_file");
    }
    for file in &f.files {
        match file.zone {
            None => add("zone_not_on_base"),
            Some(Zone::Full) => add("zone_full"),
            Some(_) => {}
        }
        if file.full_path {
            add("full_path");
        }
        if file.frozen {
            add("frozen_contract");
        }
    }
    Proposal {
        light: reasons.is_empty(),
        reasons,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(zone: Option<Zone>) -> FileFact {
        FileFact {
            path: "crates/a/src/x.rs".into(),
            zone,
            full_path: false,
            frozen: false,
        }
    }

    fn facts(size: Size, files: Vec<FileFact>) -> Facts {
        Facts { size, files }
    }

    #[test]
    fn one_std_file_size_s_is_light() {
        let p = propose(&facts(Size::S, vec![file(Some(Zone::Std))]));
        assert_eq!(
            p,
            Proposal {
                light: true,
                reasons: vec![]
            }
        );
        let p = propose(&facts(
            Size::M,
            vec![file(Some(Zone::Gen)), file(Some(Zone::Std))],
        ));
        assert!(p.light);
    }

    #[test]
    fn size_l_is_full() {
        let p = propose(&facts(Size::L, vec![file(Some(Zone::Std))]));
        assert_eq!((p.light, p.reasons), (false, vec!["size_l"]));
    }

    #[test]
    fn no_file_is_full() {
        let p = propose(&facts(Size::S, vec![]));
        assert_eq!((p.light, p.reasons), (false, vec!["no_file"]));
    }

    #[test]
    fn a_file_with_no_zone_on_the_base_is_full_with_its_own_reason() {
        let p = propose(&facts(Size::S, vec![file(None)]));
        assert_eq!((p.light, p.reasons), (false, vec!["zone_not_on_base"]));
    }

    #[test]
    fn a_full_zone_file_is_full() {
        let p = propose(&facts(Size::S, vec![file(Some(Zone::Full))]));
        assert_eq!((p.light, p.reasons), (false, vec!["zone_full"]));
    }

    #[test]
    fn a_full_path_or_frozen_file_is_full_even_in_a_light_zone() {
        let mut fp = file(Some(Zone::Std));
        fp.full_path = true;
        let mut fz = file(Some(Zone::Gen));
        fz.frozen = true;
        assert_eq!(
            propose(&facts(Size::S, vec![fp.clone()])).reasons,
            ["full_path"]
        );
        assert_eq!(
            propose(&facts(Size::S, vec![fz.clone()])).reasons,
            ["frozen_contract"]
        );
        let p = propose(&facts(
            Size::L,
            vec![fp, fz, file(Some(Zone::Full)), file(Some(Zone::Full))],
        ));
        assert_eq!(
            p.reasons,
            ["size_l", "full_path", "frozen_contract", "zone_full"]
        );
    }
}
