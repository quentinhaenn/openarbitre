//! Role cards (ST-192): what each agent role may see and do, as data. Pure: no store, no tool.
//! Specs: `.ctdd/stories/ST-192/01_story.md`; law: `laws/agents.law`.
// SKELETON: the data is final, the functions are stubs that return wrong values (ST-192 T-1).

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
        message: role.to_string(),
    }
}

pub fn permissions_not_accepted(role: &str, project: &str) -> Refused {
    Refused {
        id: PERMISSIONS_NOT_ACCEPTED,
        message: format!("{role} {project}"),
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
        let _ = (orchestrates, stored);
        Err(Refused {
            id: "",
            message: String::new(),
        })
    }
}

const PLANNER: [CardAction; 17] = [
    "agents.chantier.submit",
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
];
const ARCHITECTE: [CardAction; 16] = [
    "agents.chantier.submit",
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
];
const STORY_WRITER: [CardAction; 17] = [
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
];
const DEVIL_ADVOCATE: [CardAction; 14] = [
    "agents.chantier.submit",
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
];
const SKELETON: [CardAction; 18] = [
    "agents.chantier.submit",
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
];
const REVIEWER: [CardAction; 19] = [
    "agents.chantier.submit",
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

/// The 12 cards, in table order (RG-192-1; the sheet says 11 but lists 12 roles).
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
    let _ = (role, orchestrates);
    None
}

/// Whether the role word has a card (law REF-01).
pub fn has_card(role: &str) -> bool {
    let _ = role;
    false
}

/// `mcp__anvil__<action>` per action, in card order (RG-192-3, 13).
pub fn allow_rules(card: &RoleCard) -> Vec<String> {
    let _ = card;
    Vec::new()
}

/// `["Bash(gh:*)", "Bash(anvil:*)"]` for an `auto` card, none for `dontAsk` (RG-192-3).
pub fn deny_rules(card: &RoleCard) -> Vec<String> {
    let _ = card;
    Vec::new()
}

/// The text the digest hashes (RG-192-8).
pub fn canonical(card: &RoleCard) -> String {
    let _ = card;
    String::new()
}

/// 16 lowercase hex: `key::id("", canonical(card))` (RG-192-8).
pub fn digest(card: &RoleCard) -> String {
    let _ = card;
    String::new()
}

/// Whether `action` is one of the card's (law INV-02, REF-03).
pub fn card_allows(card: &RoleCard, action: &str) -> bool {
    let _ = (card, action);
    false
}

/// Whether `tools/list` of a session of this card shows `action` (law INV-02).
pub fn listed_for(card: &RoleCard, action: &str) -> bool {
    let _ = (card, action);
    false
}

/// Whether `stored` (the digest the project accepted) is the card's current digest.
pub fn card_accepted(card: &RoleCard, stored: Option<&str>) -> bool {
    let _ = (card, stored);
    false
}

/// `Ok` for an action of the card; else the card's refusal (RG-192-7).
pub fn check_action(card: &RoleCard, action: &str) -> Result<(), Refused> {
    let _ = (card, action);
    Ok(())
}

/// The first instruction line naming the output and the question actions (RG-192-12).
pub fn lead(card: &RoleCard) -> String {
    let _ = card;
    String::new()
}

/// The launch prompt: the lead, a blank line, then `prompt`; the lead alone when `prompt` is
/// empty (RG-192-12).
pub fn launch_prompt(card: &RoleCard, prompt: &str) -> String {
    let _ = (card, prompt);
    String::new()
}
