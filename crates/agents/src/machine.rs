//! The launch the machine owes after a pilot decision (ST-76 RG-76-3, RG-76-9). Pure: a function
//! of the work item alone, no store, no clock, no session read, no model.

use crate::chantier::{Chantier, Phase, State};

/// What to start: the phase's first role, on the stored `base`, with this message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    pub role: String,
    /// A stored commit, empty for the first phase (the repository head).
    pub base: String,
    pub message: String,
    /// The attempt the launch is owed for (`Chantier::attempt`).
    pub attempt: u32,
}

/// The branch tip: the latest commit stored by a `submitted` or `validated` entry (the line is
/// linear, A-14).
fn tip(c: &Chantier) -> &str {
    let kept = |e: &&crate::chantier::Entry| matches!(e.kind.as_str(), "submitted" | "validated");
    let with_base = c.history.iter().rev().filter(kept);
    with_base
        .map(|e| e.base.as_str())
        .find(|b| !b.is_empty())
        .unwrap_or_default()
}

/// The session the pilot's last decision calls for, if any: the current phase is `in_progress`
/// because the pilot validated the one before, resumed it or sent the work back to it. A fix
/// round and a first launch both start on the branch tip.
/// `story` is the story id (`ST-76`) when the work item is named after one.
pub fn next_launch(c: &Chantier, name: &str, story: Option<&str>) -> Option<Launch> {
    let last = c.history.last()?;
    let decided = last.by == "pilot"
        && matches!(
            last.kind.as_str(),
            "validated" | "resumed" | "reopened" | "amended"
        );
    decided.then(|| owed_launch(c, name, story)).flatten()
}

/// RG-252-5: a `skeleton` session starts on the latest non-empty commit handed over by
/// `sheet`, `da` or `skeleton` itself (a sheet revised later wins); every other phase on the tip.
fn base_of(c: &Chantier, phase: &Phase) -> String {
    if phase.name == "skeleton" {
        return c
            .history
            .iter()
            .rev()
            .filter(|e| {
                e.kind == "submitted" && matches!(e.phase.as_str(), "sheet" | "da" | "skeleton")
            })
            .map(|e| e.base.as_str())
            .find(|b| !b.is_empty())
            .unwrap_or_default()
            .to_string();
    }
    tip(c).into()
}

/// RG-216-4: the launch the current attempt owes, whatever the last entry or its author.
pub fn owed_launch(c: &Chantier, name: &str, story: Option<&str>) -> Option<Launch> {
    c.live().ok()?;
    let i = c.current()?;
    let phase = &c.phases[i];
    if phase.state != State::InProgress {
        return None;
    }
    let start_at = (c.attempt() as usize).checked_sub(1)?;
    let entries = c.history.get(..=start_at)?;
    let role = phase.roles.first()?.clone();
    // RG-252-11: the latest note of this attempt; a note not written by the pilot is the one of
    // the session that submitted last before that entry
    let noted = entries
        .iter()
        .enumerate()
        .rev()
        .take_while(|(_, e)| e.kind != "submitted")
        .find(|(_, e)| matches!(e.kind.as_str(), "resumed" | "reopened") && !e.note.is_empty())
        .map(|(at, _)| at);
    let note = noted.map(|at| {
        let (n, by) = (c.history[at].note.as_str(), c.history[at].by.as_str());
        let of = if by == "pilot" {
            None
        } else {
            c.history[..at]
                .iter()
                .rev()
                .find(|e| e.kind == "submitted")
                .map(|e| e.by.as_str())
        };
        (n, by, of)
    });
    let skeleton = c.phases.iter().any(|p| p.name == "skeleton");
    // the documents handed over so far (ST-197 RG-197-25)
    let done = |k: &str| c.submitter(k).is_some() && c.phases.iter().any(|p| p.name == k);
    let docs: Vec<&str> = ["sheet", "da", "review"]
        .into_iter()
        .filter(|k| done(k))
        .collect();
    let mut message = message(name, phase, &role, story, skeleton, &docs, note);
    // RG-252-11: an intention or a delegation mandates the phase, else byte for byte
    if !c.intent.is_empty() || c.delegated() {
        // RG-252-11: the zones path takes the story id in capitals, ST-<n> from the item name
        let story = story
            .map(str::to_uppercase)
            .unwrap_or_else(|| name.to_uppercase());
        message.push_str(&mandate(phase.name.as_str(), &c.intent, &story));
    }
    Some(Launch {
        role,
        base: base_of(c, phase),
        message,
        attempt: c.attempt(),
    })
}

fn message(
    name: &str,
    phase: &Phase,
    role: &str,
    story: Option<&str>,
    skeleton: bool,
    docs: &[&str],
    note: Option<(&str, &str, Option<&str>)>,
) -> String {
    let (phase, round) = (phase.name.as_str(), phase.round + 1);
    let mut m = format!("Work item {name}, phase {phase}, round {round}, role {role}.\n");
    m.push_str("Files to read:\n- AGENTS.md, section \"Agents and tokens\"\n");
    if story.is_some() {
        if phase == "code" && skeleton {
            m.push_str("- the skeleton files committed by the skeleton phase\n");
        }
        m.push_str("Documents (Anvil store):\n");
        for k in docs {
            m.push_str(&format!(
                "- read: agents.story.doc.show {{story: {name}, kind: {k}}}\n"
            ));
        }
        if matches!(phase, "sheet" | "da" | "review") {
            m.push_str(&format!(
                "- submit: agents.story.doc.submit {{kind: {phase}}}\n"
            ));
        }
        // the store action of the role (docs/contract/ST-197.md "PR 1")
        match (phase, role) {
            ("sheet", "planner") => m.push_str("Record the tasks with agents.story.plan.set.\n"),
            ("skeleton" | "code", "skeleton" | "codeur") => {
                m.push_str("Move your tasks with agents.story.task.set.\n")
            }
            _ => {}
        }
    }
    if let Some((n, by, of)) = note {
        if by == "pilot" {
            m.push_str(&format!("Pilot's note: {n}\n"));
        } else if let Some(id) = of {
            // RG-252-11: a note not written by the pilot names the session that gave it
            m.push_str(&format!("Note of session {id}: {n}\n"));
        } else {
            m.push_str(&format!("Session's note: {n}\n"));
        }
    }
    m
}

/// RG-252-11: the mandate of the phase, for an item with an intention or a delegation.
/// `story` is the story id in capitals (`ST-252`), for the zones path of the sheet.
fn mandate(phase: &str, intent: &str, story: &str) -> String {
    let mut m = String::new();
    if !intent.is_empty() {
        m.push_str(&format!("Intention: {intent}\n"));
    }
    // RG-252-11: on every phase, after the intention, decide alone and what a missing file means
    m.push_str("A file or a section named here that the repository does not have is not needed. Decide yourself what can be undone and say it in the note. Ask the pilot only before an irreversible act, a spend or a contradiction of the intention.\n");
    // RG-252-11: the sheet gives the zones path of the story and the form of the file lists
    let sheet = format!(
        "Produce the sheet: every rule as **RG-<n>-<m>**, every task as **T-<k>** with - Rules:, - Files:, - Reuse:, and commit .ctdd/stories/{story}/zones.toml, lists of the files of the tasks by how critical they are, with this form word for word: Full = [\"<file>\"], Std = [\"<file>\"], Gen = [\"<file>\"] (Full: authority, money, data that can be lost; Std: ordinary code; Gen: generated or trivial; a file not listed counts as Full).\n"
    );
    m.push_str(match phase {
        "sheet" => sheet.as_str(),
        "da" => "Read only, commit nothing. Give validate with amendments that correct, tighten or clarify; removing a rule or adding a file needs back-sheet.\n",
        "skeleton" => "Produce the stubs and the red tests: every rule of the sheet needs a tagged test // CTDD: RG-<n>-<m> on the line right above `#[test]` that fails before the code.\n",
        "code" => "Touch no sealed test. The sealed tests must pass at the hand-over and the working copy must be clean; to contest a sealed test, hand over with verdict back-skeleton.\n",
        "review" => "Read only, commit nothing. Check the diff against the sheet and the challenge, that the tests really fail when the code is wrong; write findings with file and line.\n",
        _ => "",
    });
    // RG-252-11: the phases that write say where scratch files go and that none may be deleted
    if matches!(phase, "sheet" | "skeleton" | "code") {
        m.push_str(
            "Put scratch files under target/, which git ignores: you may not delete a file.\n",
        );
    }
    // RG-252-11: sheet, skeleton and code commit before the hand-over; da and review read only
    let hand_over = match phase {
        "sheet" | "skeleton" | "code" => "commit, then hand over with agents.chantier.submit",
        _ => "hand over with agents.chantier.submit",
    };
    m.push_str(&format!(
        "Validating is not yours: {hand_over}, verdict validate when the phase is complete, pilot when only the pilot can decide, back-<phase> to return it, with a note.\n"
    ));
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chantier::builtin_full;

    /// `sheet` submitted by `s-1` at `c1`, validated by the pilot on `c1`; `da` is in progress.
    fn after_sheet() -> Chantier {
        let c = Chantier::create(&builtin_full(), "system", 1);
        let c = c.submit_with("planner", "s-1", "c1", &[], 2).unwrap().next;
        let confirm = crate::chantier::Confirm {
            light: false,
            lightened: false,
        };
        c.decide_in("validate", "", false, Some(&confirm), 3)
            .unwrap()
            .next
    }

    // CTDD: RG-197-25
    #[test]
    fn validating_the_sheet_launches_da_on_the_sheet_base_with_its_documents() {
        let l = next_launch(&after_sheet(), "st-76", Some("ST-76")).unwrap();
        assert_eq!((l.role.as_str(), l.base.as_str()), ("devil-advocate", "c1"));
        assert_eq!(
            l.message,
            "Work item st-76, phase da, round 1, role devil-advocate.\n\
             Files to read:\n\
             - AGENTS.md, section \"Agents and tokens\"\n\
             Documents (Anvil store):\n\
             - read: agents.story.doc.show {story: st-76, kind: sheet}\n\
             - submit: agents.story.doc.submit {kind: da}\n"
        );
    }

    #[test]
    fn a_phase_waiting_for_the_pilot_launches_nothing() {
        let c = Chantier::create(&builtin_full(), "system", 1);
        assert_eq!(next_launch(&c, "x", None), None);
        let c = c.submit_with("planner", "s-1", "c0", &[], 2).unwrap().next;
        assert_eq!(next_launch(&c, "x", None), None);
    }

    #[test]
    fn only_a_pilot_entry_calls_for_a_launch() {
        let mut c = after_sheet();
        c.history.last_mut().unwrap().by = "s-9".into();
        assert_eq!(next_launch(&c, "x", None), None);
    }

    #[test]
    fn a_fix_round_starts_on_the_branch_tip_with_the_note_and_the_review() {
        let mut c = after_sheet();
        for (role, by, base) in [
            ("devil-advocate", "s-2", "c2"),
            ("skeleton", "s-3", "c3"),
            ("codeur", "s-4", "c4"),
        ] {
            c = c.submit_with(role, by, base, &[], 5).unwrap().next;
            c = c.decide("validate", 6).unwrap().next;
        }
        c = c.submit_with("reviewer", "s-5", "c5", &[], 7).unwrap().next;
        let back = c.decide_with("back-code", "fix the edge", 8).unwrap().next;
        let l = next_launch(&back, "st-76", Some("ST-76")).unwrap();
        assert_eq!((l.role.as_str(), l.base.as_str()), ("codeur", "c5"));
        assert!(
            l.message
                .contains("- read: agents.story.doc.show {story: st-76, kind: review}\n")
                && l.message.ends_with("Pilot's note: fix the edge\n"),
            "{}",
            l.message
        );
    }

    #[test]
    fn the_second_review_starts_on_the_fix_not_on_the_first_review_base() {
        let mut c = Chantier::create(&crate::chantier::builtin_light(), "system", 1);
        c = c.submit_with("planner", "s-1", "c1", &[], 2).unwrap().next;
        c = c.decide("validate", 3).unwrap().next;
        c = c.submit_with("codeur", "s-2", "c2", &[], 4).unwrap().next;
        c = c.decide("validate", 5).unwrap().next;
        c = c.submit_with("reviewer", "s-3", "c3", &[], 6).unwrap().next;
        c = c.decide_with("back-code", "fix", 7).unwrap().next;
        let fix = next_launch(&c, "st-9", Some("ST-9")).unwrap();
        assert_eq!(fix.base, "c3");
        let review = "- read: agents.story.doc.show {story: st-9, kind: review}\n";
        assert!(fix.message.contains(review), "{}", fix.message);
        c = c.submit_with("codeur", "s-4", "c4", &[], 8).unwrap().next;
        c = c.decide("validate", 9).unwrap().next;
        let again = next_launch(&c, "st-9", Some("ST-9")).unwrap();
        assert_eq!(
            (again.role.as_str(), again.base.as_str()),
            ("reviewer", "c4")
        );
    }

    #[test]
    fn code_reads_the_skeleton_only_in_a_cycle_that_has_one() {
        let mut c = after_sheet();
        let l = |c: &Chantier| next_launch(c, "x", Some("ST-1")).unwrap().message;
        for (role, by) in [("devil-advocate", "s-2"), ("skeleton", "s-3")] {
            c = c.submit_with(role, by, "c9", &[], 5).unwrap().next;
            c = c.decide("validate", 6).unwrap().next;
        }
        assert!(l(&c).contains("- the skeleton files committed by the skeleton phase\n"));
        let mut light = Chantier::create(&crate::chantier::builtin_light(), "system", 1);
        light = light
            .submit_with("planner", "s-1", "c0", &[], 2)
            .unwrap()
            .next;
        light = light.decide("validate", 3).unwrap().next;
        assert!(!l(&light).contains("skeleton"));
    }

    #[test]
    fn nothing_after_the_last_phase_and_nothing_once_ended() {
        let mut c = Chantier::create(&crate::chantier::builtin_light(), "system", 1);
        for role in ["planner", "codeur", "reviewer"] {
            c = c.submit_with(role, "s", "c", &[], 2).unwrap().next;
            c = c.decide("validate", 3).unwrap().next;
        }
        assert_eq!(next_launch(&c, "x", None), None);
    }
}
