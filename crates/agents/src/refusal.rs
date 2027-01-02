//! Refusal of a deposit: stable error id, field, rule (ST-33 UX refusal wording).

use anvil_core::{ActionError, Value};

pub const TITLE_UNCLEAR: &str = "gesture_title_unclear";
pub const FORM_INVALID: &str = "gesture_form_invalid";
pub const SCOPE_INVALID: &str = "gesture_scope_invalid";
pub const CATEGORY_INVALID: &str = "gesture_category_invalid";
pub const OBJECT_INVALID: &str = "gesture_object_invalid";
pub const COPY_INVALID: &str = "gesture_copy_invalid";
pub const KEY_COLLISION: &str = "gesture_key_collision";
pub const UNKNOWN: &str = "gesture_unknown";
pub const NOT_AUTHORIZABLE: &str = "gesture_not_authorizable";
pub const NOT_PLAYABLE: &str = "gesture_not_playable";
pub const CHANGED: &str = "gesture_changed";
pub const REVISION_STALE: &str = "gesture_revision_stale";
pub const EXECUTING: &str = "gesture_executing";
pub const NOT_SENT_BACK: &str = "gesture_not_sent_back";
pub const NOTE_INVALID: &str = "gesture_note_invalid";
pub const NOT_AUTHORIZED: &str = "gesture_not_authorized";
pub const NOT_YOURS: &str = "gesture_not_yours";
/// A proven session declares another work item or project than its own.
pub const IDENTITY_CONTRADICTED: &str = "gesture_identity_contradicted";
/// The gesture has a work item, but no project can be found for it.
pub const IDENTITY_UNRESOLVED: &str = "gesture_identity_unresolved";
pub const RUNNING: &str = "gesture_running";
pub const NOT_RUNNING: &str = "gesture_not_running";
pub const STARTING: &str = "gesture_starting";
pub const COPY_UNREADABLE: &str = "gesture_copy_unreadable";
pub const EXEC_UNAVAILABLE: &str = "gesture_exec_unavailable";
pub const OUTCOME_RECOVERED: &str = "gesture_outcome_recovered";
pub const OUTCOME_UNKNOWN: &str = "gesture_outcome_unknown";
pub const SETTINGS_INVALID: &str = "settings_invalid";
pub const PHASE_ROLE_REFUSED: &str = "phase_role_refused";
pub const PHASE_NOT_VALIDATED: &str = "phase_not_validated";
pub const PHASE_INVALID: &str = "phase_invalid";
pub const PHASE_TRANSITION_REFUSED: &str = "phase_transition_refused";
pub const CHANTIER_UNKNOWN: &str = "chantier_unknown";
pub const CHANTIER_ENDED: &str = "chantier_ended";
pub const CHANTIER_NOT_ENDED: &str = "chantier_not_ended";
pub const REVIEW_SET: &str = "review_set";
pub const PROJECT_INVALID: &str = "project_invalid";
pub const ORCHESTRATOR_EXISTS: &str = "orchestrator_exists";
pub const USE_ORCHESTRATOR_START: &str = "use_orchestrator_start";
pub const NOT_ORCHESTRATOR: &str = "not_orchestrator";
pub const SAY_INVALID: &str = "say_invalid";
pub const ORCHESTRATOR_NO_MERGE: &str = "orchestrator_no_merge";
pub const ORCHESTRATOR_UNKNOWN: &str = "orchestrator_unknown";
pub const RELAY_UNKNOWN: &str = "relay_unknown";
pub const RELAY_DONE: &str = "relay_done";
pub const MY_AGENT_NO_LAUNCH: &str = "my_agent_no_launch";
pub const USAGE_INVALID: &str = "usage_invalid";
pub const PRECHECK_FAILED: &str = "precheck_failed";
pub const CYCLE_CAP_REACHED: &str = "cycle_cap_reached";
pub const LAUNCH_EXISTS: &str = "launch_exists";
/// The work item's budget is spent: no session, run or continuation starts (RG-253-5).
pub const BUDGET_SPENT: &str = "budget_spent";
/// The project allows no launch towards the model's provider (RG-253-8).
pub const PROVIDER_NOT_ALLOWED: &str = "provider_not_allowed";
pub const REPO_NOT_TRUSTED: &str = "repo_not_trusted";
pub const SETUP_INVALID: &str = "setup_invalid";
pub const SETUP_FINAL: &str = "setup_final";
pub const SETUP_UNKNOWN: &str = "setup_unknown";
pub const SETUP_FORBIDDEN: &str = "setup_forbidden";
pub const SETUP_NO_RESUME: &str = "setup_no_resume";
pub const SETUP_PARALLEL_FULL: &str = "setup_parallel_full";
pub const SETUP_SCOPE_INVALID: &str = "scope_invalid";
pub const REPO_UNREGISTERED: &str = "repo_unregistered";
pub const SETUP_FULL: &str = "setup_full";
pub const TRIAGE_FORBIDDEN: &str = "triage_forbidden";
pub const ROLE_HAS_NO_CARD: &str = "role_has_no_card";
pub const PERMISSIONS_NOT_ACCEPTED: &str = "permissions_not_accepted";
pub const ROLE_FORBIDDEN: &str = "role_forbidden";
pub const TRUST_INVALID: &str = "trust_invalid";
pub const PROJECT_REQUIRED: &str = "project_required";
pub const NAME_AMBIGUOUS: &str = "name_ambiguous";
pub const LEGACY_UNSCOPED: &str = "legacy_unscoped";
pub const REV_STALE: &str = "rev_stale";
pub const SESSION_FENCED: &str = "session_fenced";
pub const PHASE_CHANGED: &str = "phase_changed";
pub const PHASE_WAITING: &str = "phase_waiting";
pub const NOT_PILOT_ACTION: &str = "not_pilot_action";
pub const CITE_INVALID: &str = "cite_invalid";
pub const PR_PATCH_CHANGED: &str = "pr_patch_changed";
pub const MERGE_NOT_PINNED: &str = "merge_not_pinned";
pub const PATCH_UNCHANGED: &str = "patch_unchanged";
pub const PATCH_UNREADABLE: &str = "patch_unreadable";
pub const INPUT_INVALID: &str = "input_invalid";
pub const SESSION_LOST: &str = "session_lost";
pub const CONFIRMATION_REQUIRED: &str = "confirmation_required";
pub const OBSERVATION_AVAILABLE: &str = "observation_available";
pub const SESSION_NOT_LOST: &str = "session_not_lost";
pub const RESULT_UNKNOWN: &str = "result_unknown";
pub const RESULT_NOT_AWAITED: &str = "result_not_awaited";
pub const RESULT_CLOSED: &str = "result_closed";
pub const RESULT_INVALID: &str = "result_invalid";
pub const RESULT_LIMIT: &str = "result_limit";
/// Problem id (not a refusal): a stored cycle that no longer satisfies RG-ST39-1.2.
pub const PHASE_CYCLE_INVALID: &str = "phase_cycle_invalid";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub id: &'static str,
    pub field: String,
    pub reason: String,
    /// Ids of the blockers (`gesture_not_playable`), else empty.
    pub blockers: Vec<String>,
}

impl Refusal {
    pub fn new(id: &'static str, field: &str, reason: impl Into<String>) -> Self {
        Self {
            id,
            field: field.into(),
            reason: reason.into(),
            blockers: Vec::new(),
        }
    }

    pub fn with_blockers(mut self, blockers: Vec<String>) -> Self {
        self.blockers = blockers;
        self
    }

    /// `refused (<id>): <field>: <reason>`, with `data.field`.
    pub fn to_action_error(&self) -> ActionError {
        let message = format!("refused ({}): {}: {}", self.id, self.field, self.reason);
        let mut data = std::collections::BTreeMap::from([(
            "field".to_string(),
            Value::Str(self.field.clone()),
        )]);
        if !self.blockers.is_empty() {
            let ids = self.blockers.iter().map(|b| Value::Str(b.clone()));
            data.insert("blockers".into(), Value::List(ids.collect()));
        }
        ActionError::refusal(self.id, message).with_data(Value::Object(data))
    }
}

pub const TASK_TRANSITION_REFUSED: &str = "task_transition_refused";
pub const TASK_UNKNOWN: &str = "task_unknown";
pub const TASK_INVALID: &str = "task_invalid";
pub const PLAN_INVALID: &str = "plan_invalid";
pub const TASK_PHASE_REFUSED: &str = "task_phase_refused";

pub const DOC_KIND_INVALID: &str = "doc_kind_invalid";
pub const DOC_NOT_OPEN: &str = "doc_not_open";
pub const DOC_EMPTY: &str = "doc_empty";
pub const DOC_TOO_LARGE: &str = "doc_too_large";
pub const DOC_UNKNOWN: &str = "doc_unknown";
pub const DOC_CHANGED: &str = "doc_changed";
