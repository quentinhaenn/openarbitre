//! Role cards (ST-192): what each agent role may see and do, as data. Pure: no store, no tool.
//! Specs: `.ctdd/stories/ST-192/01_story.md`; law: `laws/agents.law`.
// ponytail: the digest is FNV-1a (`key::id`): it detects an edit of compiled-in data, not an attacker; sha2 if cards ever come from a file.
// Ceiling: cards confine Anvil actions (MCP and a proven CLI), not Bash, files or network (ST-141).

use crate::refusal::{PERMISSIONS_NOT_ACCEPTED, ROLE_FORBIDDEN, ROLE_HAS_NO_CARD};
use crate::refusal::{SETUP_FORBIDDEN, TRIAGE_FORBIDDEN};
use crate::session::Refused;

/// Permission mode of a launch. No `default` variant: a launch never waits for an answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    Auto,
    /// Fails closed: the default is the strict mode.
    #[default]
    DontAsk,
}

/// An action name as the catalogue spells it (`agents.chantier.submit`).
pub type CardAction = &'static str;

/// The one declaration of a role. Allow rules derive from `actions` (RG-192-13).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoleCard {
    /// The card name: the role word, `my-agent` for the orchestrator of `my:agent`.
    pub role: &'static str,
    pub mode: Mode,
    /// Built-in tools: `None` all, `Some("")` none, else the list.
    pub tools: Option<&'static str>,
    /// The visible MCP actions, in order.
    pub actions: &'static [CardAction],
    pub output: CardAction,
    pub question: CardAction,
    /// Refusal id of an action outside the card.
    pub refusal: &'static str,
}

/// The two refusals a launch gate gives, as the law names them.
pub fn role_has_no_card(role: &str) -> Refused {
    Refused {
        id: ROLE_HAS_NO_CARD,
        message: format!("no role card for {role}"),
    }
}

pub fn permissions_not_accepted(role: &str, project: &str) -> Refused {
    Refused {
        id: PERMISSIONS_NOT_ACCEPTED,
        message: format!(
            "the {role} permissions are not accepted for project {project}: accept them in Settings > Agents"
        ),
    }
}

/// What a launch asks the gate: the card name and the project it runs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardGate<'a> {
    pub role: &'a str,
    pub project: &'a str,
}

impl CardGate<'_> {
    /// The card of the launch when it exists and `stored` (the accepted digest of the project) is
    /// its current digest; else `role_has_no_card` or `permissions_not_accepted` (RG-192-5, 10).
    pub fn check(
        &self,
        orchestrates: &str,
        stored: Option<&str>,
    ) -> Result<&'static RoleCard, Refused> {
        let card = card_of(self.role, orchestrates).ok_or_else(|| role_has_no_card(self.role))?;
        if card_accepted(card, stored) {
            Ok(card)
        } else {
            Err(permissions_not_accepted(card.role, self.project))
        }
    }
}

const PLANNER: [CardAction; 23] = [
    "agents.chantier.submit",
    "agents.report",
    "agents.chantier.show",
    "agents.gesture.decide",
    "agents.reply",
    "agents.gesture.authorize",
    "agents.gesture.by-hand",
    "anvil.kg.search",
    "anvil.kg.read",
    "anvil.kg.context-for",
    "anvil.kg.node.add",
    "anvil.kg.link",
    "code.map",
    "code.slice",
    "code.symbol",
    "code.impact",
    "law.status",
    "law.compile",
    "agents.push.list",
    "agents.story.plan.set",
    "agents.story.doc.show",
    "agents.story.doc.submit",
    "agents.request.answer",
];
const ARCHITECTE: [CardAction; 21] = [
    "agents.chantier.submit",
    "agents.report",
    "agents.chantier.show",
    "agents.gesture.decide",
    "agents.reply",
    "agents.gesture.authorize",
    "agents.gesture.by-hand",
    "anvil.kg.search",
    "anvil.kg.read",
    "anvil.kg.context-for",
    "anvil.kg.node.add",
    "anvil.kg.link",
    "code.map",
    "code.slice",
    "code.symbol",
    "code.impact",
    "law.status",
    "agents.push.list",
    "agents.story.doc.show",
    "agents.story.doc.submit",
    "agents.request.answer",
];
const STORY_WRITER: [CardAction; 20] = [
    "agents.chantier.submit",
    "agents.report",
    "agents.gesture.decide",
    "agents.reply",
    "agents.gesture.authorize",
    "agents.gesture.by-hand",
    "anvil.kg.search",
    "anvil.kg.read",
    "anvil.kg.context-for",
    "anvil.kg.node.add",
    "anvil.kg.link",
    "code.map",
    "code.slice",
    "code.symbol",
    "code.impact",
    "law.status",
    "agents.push.list",
    "agents.story.doc.show",
    "agents.story.doc.submit",
    "agents.request.answer",
];
const DEVIL_ADVOCATE: [CardAction; 19] = [
    "agents.chantier.submit",
    "agents.report",
    "agents.chantier.show",
    "agents.gesture.decide",
    "agents.reply",
    "agents.gesture.authorize",
    "agents.gesture.by-hand",
    "anvil.kg.search",
    "anvil.kg.read",
    "anvil.kg.context-for",
    "code.map",
    "code.slice",
    "code.symbol",
    "code.impact",
    "law.status",
    "agents.push.list",
    "agents.story.doc.show",
    "agents.story.doc.submit",
    "agents.request.answer",
];
const SKELETON: [CardAction; 23] = [
    "agents.chantier.submit",
    "agents.report",
    "agents.chantier.show",
    "agents.gesture.decide",
    "agents.reply",
    "agents.gesture.authorize",
    "agents.gesture.by-hand",
    "anvil.kg.search",
    "anvil.kg.read",
    "anvil.kg.context-for",
    "anvil.kg.node.add",
    "anvil.kg.link",
    "code.map",
    "code.slice",
    "code.symbol",
    "code.impact",
    "law.status",
    "law.verify",
    "diff.summarize",
    "agents.push.list",
    "agents.story.task.set",
    "agents.story.doc.show",
    "agents.request.answer",
];
const REVIEWER: [CardAction; 24] = [
    "agents.chantier.submit",
    "agents.report",
    "agents.chantier.show",
    "agents.gesture.decide",
    "agents.reply",
    "agents.gesture.authorize",
    "agents.gesture.by-hand",
    "anvil.kg.search",
    "anvil.kg.read",
    "anvil.kg.context-for",
    "anvil.kg.node.add",
    "anvil.kg.link",
    "code.map",
    "code.slice",
    "code.symbol",
    "code.impact",
    "law.status",
    "law.verify",
    "prs.list",
    "agents.chantier.review",
    "agents.push.list",
    "agents.story.doc.show",
    "agents.story.doc.submit",
    "agents.request.answer",
];
const ORCHESTRATOR: [CardAction; 19] = [
    "agents.orchestrator.say",
    "agents.gesture.decide",
    "agents.reply",
    "anvil.kg.search",
    "anvil.kg.read",
    "anvil.kg.context-for",
    "agents.progress.list",
    "agents.roadmap.left",
    "agents.chantier.list",
    "agents.chantier.show",
    "agents.session.launch",
    "agents.session.list",
    "agents.epic.list",
    "prs.list",
    "agents.session.stop",
    "agents.session.resume",
    "agents.gesture.authorize",
    "agents.gesture.by-hand",
    "agents.push.list",
];
const MY_AGENT: [CardAction; 9] = [
    "agents.orchestrator.say",
    "agents.gesture.decide",
    "agents.reply",
    "anvil.kg.search",
    "anvil.kg.read",
    "anvil.kg.context-for",
    "anvil.memory.project.list",
    "prs.list",
    "agents.push.list",
];
const SETUP: [CardAction; 5] = [
    "anvil.kg.search",
    "anvil.kg.read",
    "anvil.project.list",
    "agents.setup.submit",
    "agents.setup.show",
];
const TRIAGER: [CardAction; 4] = [
    "agents.epic.list",
    "agents.progress.list",
    "inbox.list",
    "inbox.propose",
];

const fn cycle(role: &'static str, actions: &'static [CardAction], output: CardAction) -> RoleCard {
    RoleCard {
        role,
        mode: Mode::Auto,
        tools: None,
        actions,
        output,
        question: "agents.gesture.decide",
        refusal: ROLE_FORBIDDEN,
    }
}

const SUBMIT: CardAction = "agents.chantier.submit";
const SAY: CardAction = "agents.orchestrator.say";

/// The 12 cards, in table order (RG-192-1).
pub const CARDS: [RoleCard; 12] = [
    cycle("planner", &PLANNER, SUBMIT),
    cycle("specificateur", &PLANNER, SUBMIT),
    cycle("architecte", &ARCHITECTE, SUBMIT),
    cycle("story-writer", &STORY_WRITER, "agents.report"),
    cycle("devil-advocate", &DEVIL_ADVOCATE, SUBMIT),
    cycle("skeleton", &SKELETON, SUBMIT),
    cycle("codeur", &SKELETON, SUBMIT),
    cycle("reviewer", &REVIEWER, SUBMIT),
    cycle("orchestrator", &ORCHESTRATOR, SAY),
    cycle("my-agent", &MY_AGENT, SAY),
    RoleCard {
        role: "setup",
        mode: Mode::DontAsk,
        tools: Some("Read,Grep,Glob"),
        actions: &SETUP,
        output: "agents.setup.submit",
        question: "agents.setup.submit",
        refusal: SETUP_FORBIDDEN,
    },
    RoleCard {
        role: "inbox-triager",
        mode: Mode::DontAsk,
        tools: Some(""),
        actions: &TRIAGER,
        output: "inbox.propose",
        question: "inbox.propose",
        refusal: TRIAGE_FORBIDDEN,
    },
];

/// The card of a session of `role` (`orchestrates` is the record's field), `None` for a role
/// word outside the table (RG-192-1).
pub fn card_of(role: &str, orchestrates: &str) -> Option<&'static RoleCard> {
    let name = match (role, orchestrates) {
        ("my-agent", _) => return None,
        ("orchestrator", "my:agent") => "my-agent",
        _ => role,
    };
    CARDS.iter().find(|c| c.role == name)
}

/// Whether the role word has a card (law REF-01).
pub fn has_card(role: &str) -> bool {
    card_of(role, "").is_some()
}

/// `mcp__anvil__<action>` per action, in card order (RG-192-3, 13).
pub fn allow_rules(card: &RoleCard) -> Vec<String> {
    card.actions
        .iter()
        .map(|a| format!("mcp__anvil__{}", a.replace('.', "_")))
        .collect()
}

/// `["Bash(gh:*)", "Bash(anvil:*)"]` for an `auto` card, none for `dontAsk` (RG-192-3).
pub fn deny_rules(card: &RoleCard) -> Vec<String> {
    match card.mode {
        Mode::Auto => vec!["Bash(gh:*)".into(), "Bash(anvil:*)".into()],
        Mode::DontAsk => Vec::new(),
    }
}

/// The text the digest hashes (RG-192-8).
pub fn canonical(card: &RoleCard) -> String {
    let mode = match card.mode {
        Mode::Auto => "auto",
        Mode::DontAsk => "dontAsk",
    };
    let mut lines = vec![
        card.role.to_string(),
        mode.to_string(),
        card.tools.unwrap_or("-").to_string(),
        card.output.to_string(),
        card.question.to_string(),
    ];
    lines.extend(allow_rules(card));
    lines.extend(deny_rules(card).iter().map(|d| format!("deny {d}")));
    lines.extend(card.actions.iter().map(|a| a.to_string()));
    lines.join("\n")
}

/// 16 lowercase hex: `key::id("", canonical(card))` (RG-192-8).
pub fn digest(card: &RoleCard) -> String {
    crate::key::id("", &canonical(card))
}

/// Whether `action` is one of the card's (law INV-02, REF-03).
pub fn card_allows(card: &RoleCard, action: &str) -> bool {
    card.actions.contains(&action)
}

/// Whether `tools/list` of a session of this card shows `action` (law INV-02).
pub fn listed_for(card: &RoleCard, action: &str) -> bool {
    card_allows(card, action)
}

/// Whether `stored` (the digest the project accepted) is the card's current digest.
pub fn card_accepted(card: &RoleCard, stored: Option<&str>) -> bool {
    stored == Some(digest(card).as_str())
}

/// `Ok` for an action of the card; else the card's refusal (RG-192-7).
pub fn check_action(card: &RoleCard, action: &str) -> Result<(), Refused> {
    if card_allows(card, action) {
        return Ok(());
    }
    let message = match card.refusal {
        SETUP_FORBIDDEN => format!("a setup session may not call {action}"),
        TRIAGE_FORBIDDEN => format!("a triager may not call {action}"),
        _ => format!("a session of role {} may not call {action}", card.role),
    };
    Err(Refused {
        id: card.refusal,
        message,
    })
}

/// The first instruction line naming the output and the question actions (RG-192-12).
pub fn lead(card: &RoleCard) -> String {
    let tool = |a: &str| format!("mcp__anvil__{}", a.replace('.', "_"));
    if card.output == card.question {
        format!("Your output and question action is {}.", tool(card.output))
    } else {
        format!(
            "Your output action is {}. Your question action is {}.",
            tool(card.output),
            tool(card.question)
        )
    }
}

/// The launch prompt: the lead, a blank line, then `prompt`; the lead alone when `prompt` is
/// empty (RG-192-12).
pub fn launch_prompt(card: &RoleCard, prompt: &str) -> String {
    if prompt.is_empty() {
        lead(card)
    } else {
        format!("{}\n\n{prompt}", lead(card))
    }
}

/// Whether a card's sessions launch read-only (ST-251 RG-5): the devil-advocate, reviewer,
/// orchestrator and my-agent cards. Not part of the digest (RG-192-8 is unchanged).
pub fn read_only(card: &RoleCard) -> bool {
    matches!(
        card.role,
        "devil-advocate" | "reviewer" | "orchestrator" | "my-agent"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_read_only_cards() {
        for role in ["devil-advocate", "reviewer", "orchestrator"] {
            let card = card_of(role, "").unwrap();
            assert!(read_only(card), "{role}");
        }
        let my_agent = card_of("orchestrator", "my:agent").unwrap();
        assert_eq!(my_agent.role, "my-agent");
        assert!(read_only(my_agent));
        for role in [
            "planner",
            "specificateur",
            "architecte",
            "story-writer",
            "skeleton",
            "codeur",
            "setup",
            "inbox-triager",
        ] {
            let card = card_of(role, "").unwrap();
            assert!(!read_only(card), "{role}");
        }
    }
}
