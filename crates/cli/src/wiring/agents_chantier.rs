//! Work items: stored phases, cycle, launch and merge gates (ST-39). The rules live in
//! `anvil_agents::chantier`; this file reads, sequences and writes. The end and the cleanup
//! are in `agents_end.rs`. Specs and decisions: `.ctdd/stories/ST-39/`.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anvil_agents::app::observe::{self, Gathered, ScopedSession};
use anvil_agents::app::submit::{self, Checked, cited_of, precheck_failed, strictest_zone};
use anvil_agents::change::{
    Change as AChange, LineMove, NOT_REQUIRED_YET, PrChange, cycle_gate, patch_differs,
    validated_change, validated_entry,
};
use anvil_agents::chantier::{
    Actor, Alert, Applied, Call, Chantier, Cite, Confirm, Entry, PilotEvent, Said, Spec,
    State as Phase, Step, Submission, Submitter, builtin_full, cite_from_line, cite_line,
    decode_specs, encode_specs, validate_cycle,
};
use anvil_agents::cycle::{Facts, FileFact, Size, Zone, propose};
use anvil_agents::delegation::After;
use anvil_agents::delivery::concerned;
use anvil_agents::key::{self, id};
use anvil_agents::machine::next_launch;
use anvil_agents::pilot::Extension;
use anvil_agents::precheck::{Changed, Finding};
use anvil_agents::provider::Provider;
use anvil_agents::reconcile::{
    Class, Held, HeldRec, StoredRefusal, class_of, decision_check, resume_sessions,
};
use anvil_agents::refusal::{
    BUDGET_SPENT, CHANTIER_ENDED, CHANTIER_UNKNOWN, CYCLE_CAP_REACHED, INPUT_INVALID,
    LAUNCH_EXISTS, PATCH_UNREADABLE, PHASE_CHANGED, PHASE_CYCLE_INVALID, PHASE_INVALID,
    PHASE_TRANSITION_REFUSED, PHASE_WAITING, PR_PATCH_CHANGED, PROVIDER_NOT_ALLOWED, REV_STALE,
    REVIEW_SET, Refusal, SESSION_FENCED, SESSION_LOST,
};
use anvil_agents::resource::scoped_chantier_of_path;
use anvil_agents::session::{Lifecycle, valid_name};
use anvil_agents::sheet::parse_sheet;
use anvil_agents::view::{Facts as ViewFacts, PrState, Since, View, view};
use anvil_agents::wake::{PushKind, push_text};
use anvil_agents::work::{DocKind, TaskStatus};
use anvil_core::{ForgeKind, ForgeState, RecordState, Status};
use anvil_ctdd::lock::{DomainFiles, Kind, Ran, RunResult, Sealed, Violation};
use anvil_diff::blocks::canon_diff_no_renames;
use anvil_diff::bounds::{
    Bound, Change as Diffed, ChangeKind, Locked, LockedBytes, verify_task_bounds,
};
use anvil_diff::facts::FileProblem;
use anvil_diff::{Snapshot, checkout, zones};
use sha2::{Digest, Sha256};

use super::change::{NewCommit, moves, pr_at, submitted_change};
use super::delivery;
use super::docs::{Revision, docs_digest, latest, revisions};
use super::orchestrator::of_project;
use super::reconcile::warning_message;
use super::session::{Rec, caller, hex, is_commit, lock, observed_since, read_at, recs, recs_now};
use super::wake::{new_push, push_key};
use super::*;

pub const SHOW: &str = "agents.chantier.show";
pub const LIST: &str = "agents.chantier.list";
pub const SUBMIT: &str = "agents.chantier.submit";
pub const DECIDE: &str = "agents.chantier.decide";
pub const REOPEN: &str = "agents.chantier.reopen";
pub const AMEND: &str = "agents.chantier.amend";
pub const REBIND: &str = "agents.chantier.rebind";
pub const CYCLE_SET: &str = "agents.chantier.cycle-set";
pub const REVIEW: &str = "agents.chantier.review";
pub const BUDGET: &str = "agents.chantier.budget";
pub const COST: &str = "agents.chantier.cost";
pub const NAMES: [&str; 11] = [
    SHOW, LIST, SUBMIT, DECIDE, REOPEN, AMEND, REBIND, CYCLE_SET, REVIEW, BUDGET, COST,
];

pub(super) const CAT: &str = "chantier";
const CYCLE: &str = "cycle";
const LOCATOR_MAX: usize = 200;
/// RG-252-6: a skeleton or code submit refuses a copy with uncommitted or untracked files.
const COPY_NOT_CLEAN: &str = "copy_not_clean";
/// RG-252-6: under a delegation a skeleton that seals no test is refused.
const NOTHING_SEALED: &str = "nothing_sealed";

/// A review as its locator: a GitHub pull request URL becomes `<owner>/<repo>#<n>`.
pub(super) fn as_locator(review: &str) -> Cow<'_, str> {
    anvil_sources::forge::locator_of_url(review).map_or(review.into(), Cow::Owned)
}

fn pilot(a: ActionDescriptor) -> ActionDescriptor {
    ActionDescriptor {
        pilot_only: true,
        ..mutating(a)
    }
}

fn rows(fields: Vec<Property>) -> Schema {
    Schema::Object(fields)
}

/// Output schema of `show`: the contract ST-52 reads (`03_archi.md`, store layout). Add-only.
/// The `change` member of `show` (RG-208-43).
fn change_out() -> Vec<Property> {
    let line = vec![
        word("path", "File.", true),
        word(
            "side",
            "added: only the pull request has it; removed: only the validated change had it.",
            true,
        ),
        word("text", "The line with its + or - sign.", true),
    ];
    let commit = vec![
        word("sha", "Commit.", true),
        prop("merge", "It is a merge.", true, Schema::Boolean),
        word(
            "session",
            "First session of the work item whose branch has it, else empty.",
            true,
        ),
        prop(
            "fenced",
            "That session handed nothing over, or was released.",
            true,
            Schema::Boolean,
        ),
    ];
    vec![
        word("differs", "target, patch, anchors or unreadable.", true),
        word("head", "Head of the pull request now.", false),
        word("base", "Its merge base now.", false),
        word("target", "The branch it merges into now.", false),
        prop(
            "lines",
            "Lines only one of the two changes has.",
            false,
            list(rows(line)),
        ),
        prop(
            "commits",
            "Commits neither the validated head nor the target has, oldest first.",
            false,
            list(rows(commit)),
        ),
        prop(
            "truncated",
            "Lines after the first 200, or commits before the last 200, are left out.",
            false,
            Schema::Boolean,
        ),
        word("unreadable", "Why something could not be read.", false),
    ]
}

fn show_out() -> Vec<Property> {
    let phase = vec![
        word("name", "Phase name.", true),
        prop("roles", "Roles allowed.", true, list(string(None))),
        prop("pilot", "The pilot validates it.", true, Schema::Boolean),
        word(
            "state",
            "closed, in_progress, to_validate or validated.",
            true,
        ),
        prop("round", "Hand-overs of this phase.", true, int()),
    ];
    let proposal = vec![
        word("cycle", "full or light.", true),
        prop(
            "reasons",
            "Reason ids; empty when light.",
            true,
            list(string(None)),
        ),
    ];
    let entry = vec![
        prop("at", "Time, ms.", true, int()),
        word(
            "kind",
            "created, submitted, validated, resumed, reopened, amended, rebound, ended, abandoned or cycle_bypassed.",
            true,
        ),
        word("phase", "Phase, if any.", true),
        word("by", "pilot, system or a session id.", true),
        word(
            "note",
            "The pilot's note of a resumed or sent-back phase, else empty.",
            true,
        ),
        word("base", "Commit the next copy starts at, else empty.", false),
        prop(
            "warnings",
            "Submit warnings, else empty.",
            false,
            list(string(None)),
        ),
        word("actor", "pilot, session or system.", false),
        prop(
            "cites",
            "Citations of a resume, back or reopen, one JSON line each, else empty.",
            false,
            list(string(None)),
        ),
        word(
            "event",
            "Key of a pilot event (`<rev>:<option>:<hash>`), else empty.",
            false,
        ),
        prop(
            "attempt",
            "Attempt when the entry was written.",
            false,
            int(),
        ),
        word("head", "Head of a submission, else empty.", false),
        word("digest", "Digest of a submission, else empty.", false),
    ];
    let mut out = vec![
        word("chantier", "Work item.", true),
        word(
            "project",
            "Project of the work item, empty for a legacy record.",
            false,
        ),
        word(
            "cycle",
            "enforced, or `no cycle` (created before ST-39).",
            true,
        ),
        word("source", "repo, default or builtin.", true),
        word(
            "current",
            "Current phase, empty when all are validated.",
            true,
        ),
        word("end", "Empty, ended, outside_cycle or abandoned.", true),
        word(
            "alert",
            "Empty, cycle_bypassed, cap_reached or cycle_lightened.",
            true,
        ),
        word("review", "Main review, if given.", true),
        prop(
            "pr",
            "Number after the `#` of the review, absent when none.",
            false,
            int(),
        ),
        prop(
            "change",
            "How the pull request differs from the validated change, once every phase is validated; absent when it does not.",
            false,
            rows(change_out()),
        ),
        prop(
            "decision_warnings",
            "decision_missing or decision_unexpected, with the message.",
            false,
            list(rows(vec![
                word("id", "Warning id.", true),
                word("message", "Warning text.", true),
            ])),
        ),
        prop(
            "merged_outside",
            "The review is merged while the work item is live (one forge read).",
            false,
            Schema::Boolean,
        ),
        prop("freed", "Bytes returned at the end.", true, int()),
        prop(
            "proposal",
            "The machine's cycle proposal for the latest `sheet` revision (size L until the pilot gives one).",
            false,
            rows(proposal),
        ),
        word(
            "sheet_digest",
            "SHA-256 of the commit submitted with `sheet` and of the latest `sheet` revision, else empty.",
            false,
        ),
        word("sheet_commit", "That commit, else empty.", false),
        prop(
            "warnings",
            "Warnings of the last submit.",
            false,
            list(string(None)),
        ),
        word("decision", "Open decision item, if any.", true),
        word("question", "Open end question item, if any.", true),
        prop(
            "rev",
            "Number of history entries: send it with every pilot write.",
            false,
            int(),
        ),
        prop(
            "attempt",
            "Current attempt (0 when no phase is current).",
            false,
            int(),
        ),
        word(
            "digest",
            "Digest of the current phase's latest submission, else empty.",
            false,
        ),
        prop("phases", "The phases, in order.", true, list(rows(phase))),
        prop("history", "Append-only history.", true, list(rows(entry))),
        prop(
            "delegated",
            "The delegation is granted on the work item (RG-252-1), absent when not served yet.",
            false,
            Schema::Boolean,
        ),
        word(
            "hold",
            "The hold of an ended run (stopped, quota or runs, RG-252-8), absent otherwise.",
            false,
        ),
        word(
            "intention",
            "The pilot's intention of the work item (RG-252-10), absent when empty.",
            false,
        ),
        prop(
            "budget",
            "The pilot's token budget of the work item (RG-253-3), absent when none is set.",
            false,
            int(),
        ),
        word(
            "hold_request",
            "The decision item the ended session waits for (RG-253-13), absent otherwise.",
            false,
        ),
        word(
            "hold_reason",
            "The reason of the machine hold (memory, disk, processor or pressure, RG-254-21), absent otherwise.",
            false,
        ),
        word(
            "why",
            "The why line of the session holding the current attempt (RG-253-9), absent when none.",
            false,
        ),
    ];
    out.extend(view_props());
    out
}

/// `cites` of `resume`, `back-<q>` and `reopen-<q>` (RG-208-45): one `cite_line` JSON per item.
fn cites_input() -> Property {
    lines(
        "cites",
        "Citations of the review (at most 20), one JSON line each: {pr, decision, review_revision} or {pr, head, path, side, lines: {start, end}}. Empty list when none.",
    )
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let name = || named("chantier", "Work item name, [a-z0-9-]+.");
    let phases = || {
        lines(
            "phase",
            "NAME=ROLE[,ROLE...] (add :auto when the pilot need not validate; a document phase always needs the pilot), in order.",
        )
    };
    let listed = vec![
        word("chantier", "Work item.", true),
        word("current", "Current phase.", true),
        word("end", "Final state, if any.", true),
        word(
            "alert",
            "cycle_bypassed, cap_reached or cycle_lightened, if any.",
            true,
        ),
        word("review", "Main review, if given.", true),
        prop(
            "pr",
            "Number after the `#` of the review, absent when none.",
            false,
            int(),
        ),
        word(
            "project",
            "Project of the work item, empty for a legacy record.",
            false,
        ),
        prop("rev", "Number of history entries.", false, int()),
        prop("attempt", "Current attempt.", false, int()),
        word(
            "digest",
            "Digest of the current phase's latest submission, else empty.",
            false,
        ),
        prop(
            "delegated",
            "The delegation is granted on the work item (RG-252-1), absent when not served yet.",
            false,
            Schema::Boolean,
        ),
        word(
            "hold",
            "The hold of an ended run (stopped, quota or runs, RG-252-8), absent otherwise.",
            false,
        ),
        word(
            "hold_reason",
            "The reason of the machine hold (memory, disk, processor or pressure, RG-254-21), absent otherwise.",
            false,
        ),
    ]
    .into_iter()
    .chain(view_props())
    .collect::<Vec<_>>();
    let [moved_rev, moved_already] = [
        prop(
            "rev",
            "Position of the entry written (the keyed one on a replay).",
            false,
            int(),
        ),
        prop(
            "already",
            "True when the same event was already recorded.",
            false,
            Schema::Boolean,
        ),
    ];
    vec![
        action(
            SHOW,
            "Shows the phases of a work item.",
            vec![name(), super::scope::project_input()],
            show_out(),
        ),
        action(
            LIST,
            "Lists the work items that follow a cycle.",
            vec![],
            vec![
                prop("chantiers", "Work items.", true, list(rows(listed))),
                prop(
                    "unrouted",
                    "Questions of the pilot no work item takes (pilot only); absent when unread.",
                    false,
                    list(rows(vec![
                        word("pr", "Pull request.", true),
                        word("request", "Request id.", true),
                    ])),
                ),
            ],
        ),
        mutating(action(
            SUBMIT,
            "Hands the current phase over (a session of the work item).",
            vec![
                name(),
                word(
                    "verdict",
                    "validate, back-<phase> or pilot; under a delegation da and review need one (RG-252-2).",
                    false,
                ),
                word(
                    "note",
                    "With back-<phase> or pilot: up to 500 characters, cleaned like a pilot's note (RG-252-2).",
                    false,
                ),
            ],
            vec![
                word("chantier", "Work item.", true),
                word("phase", "Phase handed over.", true),
                word(
                    "state",
                    "to_validate, or validated when the pilot need not.",
                    true,
                ),
                prop(
                    "warnings",
                    "Precheck warnings, else empty.",
                    false,
                    list(string(None)),
                ),
            ],
        )),
        pilot(action(
            DECIDE,
            "Answers a phase to validate: validate, resume or back-<phase>.",
            vec![
                name(),
                named("option", "validate, resume or back-<phase>."),
                word(
                    "note",
                    "With resume or back-<phase>: up to 500 characters, pushed to the project's orchestrator, else to the session that handed the phase over.",
                    false,
                ),
                word(
                    "sheet_digest",
                    "With validate of the sheet (required there): the `sheet_digest` the pilot read; a different one is refused as gesture_changed.",
                    false,
                ),
                word(
                    "cycle",
                    "With validate of the sheet: full (default) or light.",
                    false,
                ),
                word(
                    "size",
                    "With validate of the sheet: S, M or L; kept on the work item for the forecast.",
                    false,
                ),
                word(
                    "extend_cap",
                    "Pilot only, with resume or back-<phase> on a phase at its launch cap: `true` restarts that phase's cap count from now and clears the cap_reached alert.",
                    false,
                ),
                word(
                    "project",
                    "Project of the work item's repository, when it has one: where the note goes.",
                    false,
                ),
                rev_input(),
                word(
                    "digest",
                    "With validate (required): the `digest` of the submission the pilot read, 64 hex; absent or malformed is input_invalid, a different one is refused as gesture_changed.",
                    false,
                ),
                cites_input(),
            ],
            vec![
                word("chantier", "Work item.", true),
                word("current", "Current phase.", true),
                word(
                    "push",
                    "Push id of the note, empty when none was queued.",
                    true,
                ),
                word(
                    "sent_to",
                    "orchestrator, submitter (the project has no orchestrator) or empty.",
                    true,
                ),
                word(
                    "launched",
                    "Session the machine started, else empty.",
                    false,
                ),
                word(
                    "launch_refused",
                    "Error id when the machine's launch was refused, else empty.",
                    false,
                ),
                word(
                    "launch_refused_message",
                    "Message of that refusal, else empty.",
                    false,
                ),
                moved_rev.clone(),
                moved_already.clone(),
            ],
        )),
        pilot(action(
            REOPEN,
            "Sends a work item back to a phase; later phases close.",
            vec![
                name(),
                named("phase", "A validated or current phase."),
                super::scope::project_input(),
                rev_input(),
                cites_input(),
            ],
            vec![
                word("chantier", "Work item.", true),
                word("current", "Current phase.", true),
                word(
                    "launched",
                    "Session the machine started, else empty.",
                    false,
                ),
                word(
                    "launch_refused",
                    "Error id when the machine's launch was refused, else empty.",
                    false,
                ),
                word(
                    "launch_refused_message",
                    "Message of that refusal, else empty.",
                    false,
                ),
                moved_rev.clone(),
                moved_already.clone(),
            ],
        )),
        pilot(action(
            AMEND,
            "Replaces the phases that are not validated.",
            vec![name(), phases(), super::scope::project_input(), rev_input()],
            vec![
                word("chantier", "Work item.", true),
                word("current", "Current phase.", true),
                word(
                    "launched",
                    "Session the machine started, else empty.",
                    false,
                ),
                word(
                    "launch_refused",
                    "Error id when the machine's launch was refused, else empty.",
                    false,
                ),
                word(
                    "launch_refused_message",
                    "Message of that refusal, else empty.",
                    false,
                ),
                moved_rev.clone(),
                moved_already.clone(),
            ],
        )),
        pilot(action(
            REBIND,
            "Accepts what the pull request brings now as the validated change; no phase moves.",
            vec![
                name(),
                named("head", "Head of the pull request displayed."),
                named("base", "Merge base displayed."),
                named("target", "Branch it merges into, displayed."),
                super::scope::project_input(),
                rev_input(),
            ],
            vec![
                word("chantier", "Work item.", true),
                word("current", "Current phase, empty here.", true),
                moved_rev.clone(),
                moved_already.clone(),
            ],
        )),
        pilot(action(
            CYCLE_SET,
            "Sets the cycle of new work items: the default, or one repository's.",
            vec![
                word("repo", "Repository path; absent sets the default.", false),
                phases(),
            ],
            vec![
                word("scope", "default or the repository.", true),
                prop("phases", "Phases stored.", true, int()),
            ],
        )),
        mutating(action(
            REVIEW,
            "Gives the main review of a work item (a session once, the pilot any time).",
            vec![
                name(),
                named("locator", "Review `owner/repo#n` or its URL."),
                super::scope::project_input(),
                prop(
                    "rev",
                    "The `rev` of the work item the pilot read (`show`): a different one is refused as rev_stale. A session sends none.",
                    false,
                    int(),
                ),
            ],
            vec![
                word("chantier", "Work item.", true),
                word("review", "The review now stored.", true),
                prop(
                    "rev",
                    "Position of the entry written (the keyed one on a replay).",
                    false,
                    int(),
                ),
            ],
        )),
        ActionDescriptor {
            pilot_only: true,
            ..mutating(action(
                BUDGET,
                "Sets the token budget of a work item (RG-253-3); a second call replaces the value.",
                vec![
                    name(),
                    rev_input(),
                    prop(
                        "tokens",
                        "Token budget, an integer of at least 1.",
                        true,
                        Schema::Integer {
                            minimum: Some(1),
                            maximum: None,
                        },
                    ),
                    super::scope::project_input(),
                ],
                vec![
                    word("chantier", "Work item.", true),
                    prop(
                        "budget",
                        "The budget now stored, absent when none is set.",
                        false,
                        int(),
                    ),
                    prop(
                        "rev",
                        "Number of history entries, unchanged by the call.",
                        false,
                        int(),
                    ),
                ],
            ))
        },
        action(
            COST,
            "Serves the kept figures of a work item's sessions, per session, per role and in total (RG-253-6).",
            vec![name(), super::scope::project_input()],
            cost_out(),
        ),
    ]
}

/// The output of `agents.chantier.cost` (RG-253-6): per session, per role, in total; each
/// figure absent when not reported, never 0, and the `lacking` counts of each group.
fn cost_out() -> Vec<Property> {
    fn figure() -> Vec<Property> {
        vec![
            prop("runs", "Runs.", false, int()),
            prop(
                "input_not_cached",
                "Input tokens not read from cache.",
                false,
                int(),
            ),
            prop(
                "input_cached",
                "Input tokens read from cache.",
                false,
                int(),
            ),
            prop("output", "Output tokens.", false, int()),
            word("cost_usd", "Cost in dollars, as text.", false),
            prop("ran_ms", "Run time in ms.", false, int()),
        ]
    }
    fn lacking() -> Vec<Property> {
        [
            "runs",
            "input_not_cached",
            "input_cached",
            "output",
            "cost_usd",
            "ran_ms",
        ]
        .into_iter()
        .map(|k| prop(k, "Sessions of the group without the figure.", true, int()))
        .collect()
    }
    fn group() -> Vec<Property> {
        let mut g = figure();
        g.push(prop(
            "lacking",
            "How many sessions of the group do not report each figure.",
            true,
            rows(lacking()),
        ));
        g
    }
    let mut session = vec![
        word("id", "Session id.", true),
        word("role", "Role of the session.", true),
    ];
    session.extend(figure());
    let mut role = vec![word("role", "Role of the group.", true)];
    role.extend(group());
    vec![
        word("chantier", "Work item.", true),
        prop("sessions", "Per session.", true, list(rows(session))),
        prop("roles", "Per role.", true, list(rows(role))),
        prop("total", "In total.", true, rows(group())),
    ]
}

fn to_error(r: Refusal) -> ActionError {
    r.to_action_error()
}

pub(super) fn unknown_chantier() -> ActionError {
    to_error(Refusal::new(
        CHANTIER_UNKNOWN,
        "chantier",
        "no such work item",
    ))
}

/// The push a note queued: its records, id and recipient (`orchestrator`, `submitter`, or none).
#[derive(Default)]
struct Sent {
    writes: Vec<(String, String, Change)>,
    push: String,
    to: &'static str,
}

/// A work item as stored: the rules' part and the wiring's.
pub(super) struct Stored {
    /// The record's key (`p-<hex>/<name>`, or the bare name when legacy).
    pub(super) key: String,
    /// Its project, empty when legacy.
    pub(super) project: String,
    pub(super) rec: Chantier,
    pub(super) repo: String,
    pub(super) source: String,
    pub(super) decision: String,
    pub(super) question: String,
    pub(super) freed: u64,
    /// Reasons the pilot lightened a Full proposal (RG-76-2), empty when he did not.
    pub(super) lightened: String,
    /// `da` launches already spent when the pilot last extended the cap (RG-76-6).
    pub(super) cap_da: usize,
    /// Failed code passes counted when the pilot last decided after `cap_reached` (RG-138-8).
    pub(super) failed_base: u32,
    /// The stored `launch_refused_*` fields as written, valid or not (RG-216-6).
    pub(super) launch_refused: Option<StoredRefusal>,
}

/// The work item `name` the caller may read (`project` picks between projects).
pub(super) async fn read_stored<S: Store>(
    ctx: &Context<'_, S>,
    name: &str,
    project: &str,
) -> Result<Option<Stored>, ActionError> {
    match scope::read(ctx, CAT, name, project).await? {
        Some((key, _)) => load(&ctx.store, &key).await,
        None => Ok(None),
    }
}

/// The work item `name` of a session on `repo`: its project's record, else the legacy one of its
/// own scope.
pub(super) async fn load_of<S: Store>(
    view: &ModuleStore<'_, S>,
    reg: &scope::Registry<'_>,
    repo: &str,
    name: &str,
) -> Result<Option<Stored>, ActionError> {
    let key = key_of(reg, repo, name);
    if key != name
        && let Some(st) = load(view, &key).await?
    {
        return Ok(Some(st));
    }
    let legacy = load(view, name).await?;
    Ok(legacy.filter(|st| scope::same_scope(reg, repo, &st.repo)))
}

/// `read_stored` for a write: legacy adoption first, a legacy record that stayed is refused.
pub(super) async fn write_stored<S: Store>(
    ctx: &Context<'_, S>,
    name: &str,
    project: &str,
) -> Result<Option<Stored>, ActionError> {
    match scope::write_target(ctx, CAT, name, project).await? {
        Some((key, _)) => load(&ctx.store, &key).await,
        None => Ok(None),
    }
}

/// `project` field of a record written under a scoped key.
pub(super) fn with_project<'a>(
    mut extra: Vec<(&'a str, String)>,
    project: &str,
) -> Vec<(&'a str, String)> {
    extra.push(("project", project.to_string()));
    extra
}

fn present(st: Option<RecordState>) -> Option<RecordState> {
    st.filter(|s| s.status == Status::Present)
}

/// `None` when the work item has no record (created before ST-39, or never launched).
pub(super) async fn load<S: Store>(
    view: &ModuleStore<'_, S>,
    name: &str,
) -> Result<Option<Stored>, ActionError> {
    match present(view.state(CAT, name).await.map_err(map_store)?) {
        Some(st) => stored_from(name, &st),
        None => Ok(None),
    }
}

/// What the cycle says of a merge of `locator` (ST-223 RG-19): `None` without a work item whose main
/// review it is, else the refusals of each: a phase not validated, or `pr` (the pull request as the
/// forge gave it) that is no longer the validated change. Without `pr`, only the phases are read.
pub(crate) async fn cycle_of<S: Store>(
    view: &ModuleStore<'_, S>,
    locator: &str,
    pr: Option<&anvil_core::ForgeObject>,
) -> Result<Option<Vec<String>>, ActionError> {
    let mut found: Option<Vec<String>> = None;
    for (key, _) in view.records(CAT).await.map_err(map_store)? {
        let Some(st) = load(view, &key).await? else {
            continue;
        };
        if !as_locator(&st.rec.review).eq_ignore_ascii_case(locator) {
            continue;
        }
        let refusals = found.get_or_insert_with(Vec::new);
        refusals.extend(judged(view, &st, locator, pr).await?);
    }
    Ok(found)
}

/// `by_review` (`cycle_of`) plus what the head `branch` of the judged pull request, not a fork,
/// says: each live work item of that branch must name it (ST-245 rules 5, R1, R5).
pub(crate) async fn cycle_by_branch<S: Store>(
    view: &ModuleStore<'_, S>,
    projects: &[anvil_core::ProjectRef],
    locator: &str,
    branch: &str,
    pr: Option<&anvil_core::ForgeObject>,
    by_review: Option<Vec<String>>,
) -> Result<Option<Vec<String>>, ActionError> {
    let Some((repo, _)) = locator.rsplit_once('#') else {
        return Ok(by_review);
    };
    let mut items = Vec::new();
    for (key, _) in view.records(CAT).await.map_err(map_store)? {
        items.extend(load(view, &key).await?);
    }
    let reg = scope::Registry(projects);
    let all = delivery::branches(&reg, &recs(view).await?, &items);
    let of_branch: Vec<_> = concerned(&all, repo, branch)
        .filter_map(|b| Some((b, items.iter().find(|st| st.key == b.key)?)))
        .collect();
    let names = |st: &Stored| as_locator(&st.rec.review).eq_ignore_ascii_case(locator);
    // the one item of the branch, without a review and with no holder elsewhere: it is the owner
    if by_review.is_none()
        && let [(b, st)] = of_branch[..]
        && b.origin.is_some()
        && st.rec.review.is_empty()
    {
        return Ok(Some(judged(view, st, locator, pr).await?));
    }
    let owed: Vec<String> = of_branch
        .iter()
        .filter(|(_, st)| !names(st))
        .map(|(b, st)| {
            let name = key::unscope(&st.key).1;
            let named = match st.rec.review.as_str() {
                "" => "no review".to_string(),
                r => format!("review {r}"),
            };
            let unread = b.origin.as_ref().map_or(", repository unreadable", |_| "");
            format!("{name} ({named}{unread})")
        })
        .collect();
    if owed.is_empty() {
        return Ok(by_review);
    }
    let mut refusals = by_review.unwrap_or_default();
    refusals.push(format!(
        "the branch of this pull request belongs to {}: name this pull request on each with \
         agents.chantier.review (by the pilot), or end it",
        owed.join(", ")
    ));
    Ok(Some(refusals))
}

/// The refusals of the work item `st` for `pr`; without `pr`, only those of its phases.
async fn judged<S: Store>(
    view: &ModuleStore<'_, S>,
    st: &Stored,
    locator: &str,
    pr: Option<&anvil_core::ForgeObject>,
) -> Result<Vec<String>, ActionError> {
    let name = key::unscope(&st.key).1;
    let Some(o) = pr.filter(|_| st.rec.gate(name).is_ok()) else {
        return Ok(st
            .rec
            .gate(name)
            .err()
            .map(|r| r.reason)
            .into_iter()
            .collect());
    };
    let all = recs(view).await?;
    let read = pr_in(change_root(&all, st), locator, o, validated_change(&st.rec));
    let gate = cycle_gate(&st.rec, name, read.as_ref().ok(), NOT_REQUIRED_YET);
    let mut refusals: Vec<_> = gate.err().into_iter().flatten().map(|r| r.reason).collect();
    refusals.extend(read.err());
    Ok(refusals)
}

/// The work item stored under `name` as `st` holds it; `None` when it is no work item.
fn stored_from(name: &str, st: &RecordState) -> Result<Option<Stored>, ActionError> {
    let bad = || {
        let why = format!("chantier {name}: a stored field does not decode");
        ActionError::tool_error("chantier_record_invalid", why)
    };
    let Some(rec) = Chantier::decode(|k| st.text(k)).map_err(|_| bad())? else {
        return Ok(None);
    };
    let t = |k: &str| st.text(k).unwrap_or_default();
    Ok(Some(Stored {
        key: name.to_string(),
        project: t("project"),
        rec,
        repo: t("repo"),
        source: t("cycle_source"),
        decision: t("decision"),
        question: t("question"),
        freed: t("freed").parse().unwrap_or(0),
        lightened: t("lightened"),
        cap_da: t("cap_da").parse().unwrap_or(0),
        failed_base: t("failed_base").parse().unwrap_or(0),
        launch_refused: refusal_of(st),
    }))
}

/// RG-216-6: the `launch_refused_*` text fields of a work item record, `None` when absent.
fn refusal_of(st: &RecordState) -> Option<StoredRefusal> {
    let t = |k: &str| st.text(&format!("launch_refused_{k}")).unwrap_or_default();
    let id = t("id");
    (!id.is_empty()).then(|| StoredRefusal {
        id,
        message: t("message"),
        at: t("at").parse().unwrap_or(0),
        attempt: t("attempt").parse().unwrap_or(0),
        tries: t("tries").parse().unwrap_or(0),
        not_before: t("not_before").parse().ok(),
        cause: t("cause"),
        after: t("after"),
    })
}

fn served_refusal(r: &StoredRefusal) -> Value {
    let text = |v: &str| Value::Str(v.into());
    let class = match class_of(&r.id) {
        Class::Transient => "transient",
        Class::Terminal => "terminal",
    };
    let mut o = vec![
        ("id", text(&r.id)),
        ("class", text(class)),
        ("message", text(&r.message)),
        ("at", Value::Int(r.at as i64)),
        ("attempt", Value::Int(i64::from(r.attempt))),
        ("tries", Value::Int(i64::from(r.tries))),
    ];
    o.extend(r.not_before.map(|n| ("not_before", Value::Int(n as i64))));
    o.extend((!r.cause.is_empty()).then(|| ("cause", text(&r.cause))));
    o.extend((!r.after.is_empty()).then(|| ("after", text(&r.after))));
    object(o)
}

/// The problem a stored record of `category` raises, if it no longer decodes.
pub(super) fn unreadable(category: &str, st: &RecordState) -> Option<(&'static str, String)> {
    if st.status != Status::Present {
        return None;
    }
    if category == CYCLE {
        let bad = decode_specs(&st.text("phases").unwrap_or_default()).is_err();
        return bad.then(|| {
            (
                PHASE_CYCLE_INVALID,
                "stored cycle is not valid: the built-in cycle is used".into(),
            )
        });
    }
    let bad = Chantier::decode(|k| st.text(k)).is_err();
    bad.then(|| {
        (
            "chantier_record_invalid",
            "phases, history or end do not decode".into(),
        )
    })
}

pub(super) fn writes(
    name: &str,
    rec: &Chantier,
    extra: Vec<(&str, String)>,
) -> Vec<(String, String, Change)> {
    record(CAT, name, [rec.fields(), extra].concat())
}

/// The cycle a new work item gets: its repository's, else the default, else the built-in one.
/// A stored cycle that no longer satisfies RG-ST39-1.2 gives the built-in one.
pub(super) async fn cycle_for<S: Store>(
    view: &ModuleStore<'_, S>,
    repo: &str,
) -> Result<(Vec<Spec>, &'static str), ActionError> {
    let scopes = [("repo", id("r-", repo)), ("default", "default".to_string())];
    for (source, rid) in scopes
        .into_iter()
        .filter(|(s, _)| *s != "repo" || !repo.is_empty())
    {
        if let Some(st) = present(view.state(CYCLE, &rid).await.map_err(map_store)?) {
            let stored = decode_specs(&st.text("phases").unwrap_or_default());
            return Ok(stored.map_or_else(|_| (builtin_full(), "builtin"), |specs| (specs, source)));
        }
    }
    Ok((builtin_full(), "builtin"))
}

/// `NAME=ROLE[,ROLE][:auto]` lines as a phase list.
fn parse_specs(input: &[String]) -> Result<Vec<Spec>, Refusal> {
    let bad = |i: usize| {
        Refusal::new(
            PHASE_INVALID,
            &format!("phase[{i}]"),
            "expected NAME=ROLE[,ROLE][:auto]",
        )
    };
    let mut out = Vec::new();
    for (i, line) in input.iter().enumerate() {
        let (name, rest) = line.split_once('=').ok_or_else(|| bad(i))?;
        let (roles, pilot) = rest
            .strip_suffix(":auto")
            .map_or((rest, true), |r| (r, false));
        let roles = roles.split(',').map(String::from).collect();
        out.push(Spec {
            name: name.into(),
            roles,
            pilot,
        });
    }
    Ok(out)
}

/// RG-216-26: the whole number after the last `#` of a review locator, else `None`.
pub(super) fn pr_of(review: &str) -> Option<u64> {
    let (_, n) = review.rsplit_once('#')?;
    n.bytes()
        .all(|b| b.is_ascii_digit())
        .then(|| n.parse().ok())
        .flatten()
}

fn current_name(c: &Chantier) -> String {
    c.current()
        .map(|i| c.phases[i].name.clone())
        .unwrap_or_default()
}

fn list_of(items: &[String]) -> Value {
    Value::List(items.iter().map(|s| Value::Str(s.clone())).collect())
}

/// What the pilot reads before confirming `sheet` (RG-76-2).
#[derive(Default)]
struct SheetView {
    digest: String,
    commit: String,
    proposal: Option<(bool, Vec<&'static str>)>,
    /// `docs_digest` of the revisions this view was built from.
    docs: String,
}

fn show_of(name: &str, st: &Stored, sheet: &SheetView) -> Output {
    let text = |v: &str| Value::Str(v.into());
    let phases = st.rec.phases.iter().map(|p| {
        object([
            ("name", text(&p.name)),
            ("roles", list_of(&p.roles)),
            ("pilot", Value::Bool(p.pilot)),
            ("state", text(p.state.as_str())),
            ("round", Value::Int(i64::from(p.round))),
        ])
    });
    let history = st.rec.history.iter().map(|e| {
        object([
            ("at", Value::Int(e.at as i64)),
            ("kind", text(&e.kind)),
            ("phase", text(&e.phase)),
            ("by", text(&e.by)),
            ("note", text(&e.note)),
            ("base", text(&e.base)),
            (
                "warnings",
                Value::List(e.warnings.iter().map(|w| text(w)).collect()),
            ),
            ("actor", text(e.actor.as_str())),
            (
                "cites",
                Value::List(e.cites.iter().map(|c| text(&cite_line(c))).collect()),
            ),
            ("event", text(&e.event)),
            ("attempt", Value::Int(i64::from(e.attempt))),
            ("head", text(&e.head)),
            ("digest", text(&e.digest)),
        ])
    });
    let (light, reasons) = sheet.proposal.clone().unwrap_or((false, vec!["no_file"]));
    let proposal = object([
        ("cycle", text(if light { "light" } else { "full" })),
        (
            "reasons",
            Value::List(reasons.iter().map(|r| text(r)).collect()),
        ),
    ]);
    let last = st.rec.history.iter().rev().find(|e| e.kind == "submitted");
    let warnings = last.map_or(Vec::new(), |e| e.warnings.iter().map(|w| text(w)).collect());
    let mut out = object(
        [
            ("chantier", text(name)),
            ("project", text(&st.project)),
            ("cycle", text("enforced")),
            ("source", text(&st.source)),
            ("current", text(&current_name(&st.rec))),
            ("end", text(st.rec.end.as_str())),
            ("alert", text(st.rec.alert.as_str())),
            ("review", text(&st.rec.review)),
            ("freed", Value::Int(st.freed as i64)),
            ("proposal", proposal),
            ("sheet_digest", text(&sheet.digest)),
            ("sheet_commit", text(&sheet.commit)),
            ("warnings", Value::List(warnings)),
            ("decision", text(&st.decision)),
            ("question", text(&st.question)),
            ("rev", Value::Int(st.rec.rev() as i64)),
            ("attempt", Value::Int(i64::from(st.rec.attempt()))),
            ("digest", text(&digest_of(&st.rec, &sheet.docs))),
            ("phases", Value::List(phases.collect())),
            ("history", Value::List(history.collect())),
        ]
        .into_iter()
        .chain(pr_of(&st.rec.review).map(|n| ("pr", Value::Int(n as i64)))),
    );
    // RG-252-1, 9, 10: the delegation and the intention of the work item.
    // RG-253-3: the budget of the work item, absent when none is set.
    if let Value::Object(o) = &mut out {
        o.insert("delegated".into(), Value::Bool(st.rec.delegated()));
        if !st.rec.intent.is_empty() {
            o.insert("intention".into(), Value::Str(st.rec.intent.clone()));
        }
        if let Some(b) = st.rec.budget {
            o.insert("budget".into(), Value::Int(b as i64));
        }
    }
    out
}

/// RG-217-29: the clock budget of the forge reads of one `list` call.
const LIST_FORGE_BUDGET_MS: u64 = 10_000;

/// What one `show` or `list` call reads once, for every item (RG-217-26).
struct Seen {
    all: Vec<Rec>,
    since: Option<u64>,
    limits: BTreeMap<String, (String, u64)>,
    items: Vec<Item>,
}

/// The records of the work item `st` (RG-217-36).
pub(super) fn mine_of<'a>(all: &'a [Rec], reg: &scope::Registry<'_>, st: &Stored) -> Vec<&'a Rec> {
    let of = |x: &&Rec| scope::works_for(reg, x, &st.key, &st.repo);
    all.iter().filter(of).collect()
}

/// RG-254-22/25: whether the item waits for a start — an owed launch (no session of the
/// current attempt holds it) or a pending push of one of its sessions (a queued continuation
/// is a pending push). Shared by the hold derivation of `show` and `list` and by
/// `agents.machine.show`.
pub(super) async fn waiting_for_start<S: Store>(
    view: &ModuleStore<'_, S>,
    reg: &scope::Registry<'_>,
    all: &[Rec],
    st: &Stored,
) -> Result<bool, ActionError> {
    let mine = mine_of(all, reg, st);
    let holders: Vec<Option<u32>> = mine.iter().map(|r| r.attempt).collect();
    if anvil_agents::reconcile::owed(&st.rec, &holders).is_some() {
        return Ok(true);
    }
    let ids: Vec<&str> = mine.iter().map(|r| r.id.as_str()).collect();
    let pushes = super::wake::pushes(view).await?;
    Ok(pushes
        .iter()
        .any(|p| p.state == "pending" && ids.contains(&p.session.as_str())))
}

/// Whether the item's budget is spent (RG-253-4, RG-253-5): a budget is set and the spend of
/// the sessions `scope::works_for` gives reaches it. The hold is derived, never stored.
pub(super) fn budget_spent(
    budget: Option<u64>,
    key: &str,
    repo: &str,
    all: &[Rec],
    reg: &scope::Registry<'_>,
) -> bool {
    let Some(budget) = budget else {
        return false;
    };
    let rows: Vec<anvil_agents::cost::Row> = all
        .iter()
        .filter(|r| scope::works_for(reg, r, key, repo))
        .map(|r| anvil_agents::cost::Row {
            id: r.id.clone(),
            role: r.role.clone(),
            figures: r.figures,
        })
        .collect();
    anvil_agents::cost::budget_hold(Some(budget), anvil_agents::cost::spent_of(&rows))
}

/// The clone the validated change was recorded from: that of the session that submitted the
/// entry holding it (after a `rebind`, of the last submission with a change before it). `None`
/// when that session has no record: unreadable, never the item's repository (RG-208-28).
pub(super) fn change_root<'a>(all: &'a [Rec], st: &'a Stored) -> Option<&'a str> {
    let h = &st.rec.history;
    let Some(held) = validated_entry(&st.rec) else {
        return Some(&st.repo);
    };
    let at = h.iter().rposition(|e| std::ptr::eq(e, held))?;
    let by = if held.kind == "rebound" {
        let mut before = h[..at].iter().rev();
        before.find(|e| e.kind == "submitted" && e.change.is_some())
    } else {
        Some(held)
    }?;
    all.iter().find(|r| r.id == by.by).map(|r| r.repo.as_str())
}

/// `pr_at` in the clone `change_root` names.
pub(super) fn pr_in(
    root: Option<&str>,
    locator: &str,
    o: &anvil_core::ForgeObject,
    old: Option<&anvil_agents::change::Change>,
) -> Result<PrChange, String> {
    let root = root.ok_or("the session that submitted the validated change has no record")?;
    pr_at(Path::new(root), locator, o, old)
}

/// The `change` member of `show`: how the pull request differs from the validated change `what`
/// names, and what `rebind` would accept (RG-208-43).
fn change_value(
    root: Option<&str>,
    st: &Stored,
    what: &str,
    pr: Option<&PrChange>,
    unread: Option<String>,
    mine: &[&Rec],
) -> Value {
    let text = |v: &str| Value::Str(v.into());
    let mut o = vec![("differs", text(what))];
    let mut why = unread;
    if let Some(pr) = pr {
        o.extend([
            ("head", text(&pr.head)),
            ("base", text(&pr.change.merge_base)),
            ("target", text(&pr.change.target)),
        ]);
        let mut sessions: Vec<&&Rec> = mine.iter().filter(|r| !r.branch.is_empty()).collect();
        sessions.sort_by_key(|r| (r.started_at, r.id.clone()));
        let handed = |id: &str| {
            let mut h = st.rec.history.iter();
            h.any(|e| e.kind == "submitted" && e.by == id)
        };
        let sessions: Vec<_> = sessions
            .iter()
            .map(|r| (r.id.clone(), r.branch.clone(), r.released || !handed(&r.id)))
            .collect();
        let read = validated_entry(&st.rec)
            .ok_or_else(|| "no change was recorded when it was validated".to_string())
            .and_then(|old| {
                let root =
                    root.ok_or("the session that submitted the validated change has no record")?;
                moves(Path::new(root), old, pr, &sessions)
            });
        match read {
            Ok(m) => {
                let line = |l: &LineMove| {
                    let side = if l.added { "added" } else { "removed" };
                    object([
                        ("path", text(&l.path)),
                        ("side", text(side)),
                        ("text", text(&l.text)),
                    ])
                };
                let commit = |c: &NewCommit| {
                    object([
                        ("sha", text(&c.sha)),
                        ("merge", Value::Bool(c.merge)),
                        ("session", text(&c.session)),
                        ("fenced", Value::Bool(c.fenced)),
                    ])
                };
                o.push(("lines", Value::List(m.lines.iter().map(line).collect())));
                o.push((
                    "commits",
                    Value::List(m.commits.iter().map(commit).collect()),
                ));
                o.push(("truncated", Value::Bool(m.truncated)));
            }
            Err(e) => why = Some(e),
        }
    }
    o.extend(why.map(|w| ("unreadable", text(&w))));
    object(o)
}

fn gather<'a>(st: &'a Stored, seen: &Seen, reg: &scope::Registry<'_>) -> Gathered<'a> {
    let mine = mine_of(&seen.all, reg, st);
    let sessions = mine.iter().map(|r| ScopedSession {
        id: &r.id,
        attempt: r.attempt,
        lifecycle: r.lifecycle(),
        started_at: r.started_at,
        lost_at: r.lost_at,
        has_ref: r.tool_ref.is_some(),
        adopted: r.adopted,
        limit_until: seen.limits.get(&r.id).map(|(_, until)| *until),
    });
    observe::gather(
        &st.rec,
        st.launch_refused.as_ref(),
        sessions,
        seen.since,
        !close_item(&seen.items, &st.question).is_empty(),
    )
}

fn collect<'a>(
    name: &'a str,
    st: &'a Stored,
    g: &'a Gathered<'_>,
    pr: PrState,
    digest: &'a str,
    now: u64,
) -> ViewFacts<'a> {
    g.collect(name, &st.rec, pr, digest, now)
}

pub(super) fn verb_value(r: &anvil_agents::view::VerbRow) -> Value {
    let text = |v: &str| Value::Str(v.into());
    let x = &r.expects;
    let expects = [
        ("chantier", x.chantier.as_deref().map(text)),
        ("id", x.id.as_deref().map(text)),
        ("phase", x.phase.as_deref().map(text)),
        ("rev", x.rev.map(|n| Value::Int(n as i64))),
        ("digest", x.digest.as_deref().map(text)),
        ("confirm", x.confirm.map(Value::Bool)),
        ("extend_cap", x.extend_cap.as_deref().map(text)),
        ("answer", x.answer.as_deref().map(text)),
        ("head", x.head.as_deref().map(text)),
        ("base", x.base.as_deref().map(text)),
        ("target", x.target.as_deref().map(text)),
        // RG-252-1: the `on` of `delegate` is a boolean on the wire, not the word.
        ("on", x.on.as_deref().map(|w| Value::Bool(w == "true"))),
    ];
    object([
        ("action", text(&r.action)),
        ("label", text(&r.label)),
        ("name", text(r.name)),
        ("option", text(&r.option)),
        ("enabled", Value::Bool(r.enabled)),
        ("reason", text(r.reason)),
        ("takes_note", Value::Bool(r.takes_note)),
        ("confirm", Value::Bool(r.confirm)),
        (
            "expects",
            object(expects.into_iter().filter_map(|(k, v)| Some((k, v?)))),
        ),
    ])
}

/// The wire members of `view` (RG-217-1..3): an absent time or a `None` is an absent key.
fn view_fields(v: &View) -> Vec<(&'static str, Value)> {
    let text = |v: &str| Value::Str(v.into());
    let time = |t: u64| Value::Int(t as i64);
    let mut out = Vec::new();
    if let Some(b) = &v.blocking {
        let members = [
            ("condition", Some(text(b.condition))),
            ("owner", Some(text(&b.owner))),
            ("since", b.since.map(time)),
            ("until", b.until.map(time)),
            (
                "detail",
                Some(Value::List(b.detail.iter().map(|d| text(d)).collect())),
            ),
        ];
        out.push((
            "blocking",
            object(members.into_iter().filter_map(|(k, v)| Some((k, v?)))),
        ));
    }
    if let Some(l) = &v.last_transition {
        out.push((
            "last_transition",
            object([
                ("rev", time(l.rev)),
                ("kind", text(&l.kind)),
                ("phase", text(&l.phase)),
                ("by", text(&l.by)),
                ("at", time(l.at)),
            ]),
        ));
    }
    out.push((
        "actions",
        Value::List(v.actions.iter().map(verb_value).collect()),
    ));
    out.push((
        "other_actions",
        Value::List(v.other_actions.iter().map(verb_value).collect()),
    ));
    out
}

/// `out` plus `view_fields(v)`; `show_of` itself is not edited (RG-217-35).
fn with_view(mut out: Output, v: &View) -> Output {
    if let Value::Object(o) = &mut out {
        o.extend(view_fields(v).into_iter().map(|(k, x)| (k.to_string(), x)));
    }
    out
}

/// The optional output properties `launch_refused`, `blocking`, `last_transition`, `actions`,
/// `other_actions` of `show` and of each `list` row.
fn view_props() -> Vec<Property> {
    let blocking = vec![
        word("condition", "Id of the leading blocking condition.", true),
        word(
            "owner",
            "Who can lift it: pilot, system, provider, event, session <id> or story <id>.",
            true,
        ),
        prop(
            "since",
            "When it started, ms; absent when unknown.",
            false,
            int(),
        ),
        prop(
            "until",
            "When the provider lifts it, ms; only on limit_until.",
            false,
            int(),
        ),
        prop(
            "detail",
            "Ids of the other raised conditions, in priority order.",
            true,
            list(string(None)),
        ),
    ];
    let last = vec![
        prop("rev", "Number of history entries.", true, int()),
        word("kind", "Kind of the last history entry.", true),
        word("phase", "Its phase, if any.", true),
        word("by", "pilot, system or a session id.", true),
        prop("at", "Its time, ms.", true, int()),
    ];
    vec![
        refusal_prop(),
        prop(
            "blocking",
            "What the work item waits for, absent when nothing.",
            false,
            rows(blocking),
        ),
        prop(
            "last_transition",
            "The last history entry, absent when none.",
            false,
            rows(last),
        ),
        prop(
            "actions",
            "The pilot's gestures the engine accepts now.",
            false,
            list(verb_row_schema()),
        ),
        prop(
            "other_actions",
            "The five gestures of the named session, plus settle rows.",
            false,
            list(verb_row_schema()),
        ),
    ]
}

/// The optional `launch_refused` object of `show` and of each `list` row (ST-217, rows of PR B).
fn refusal_prop() -> Property {
    let fields = vec![
        word("id", "Id of the refusal.", true),
        word("class", "transient or terminal.", true),
        word("message", "Its message.", true),
        prop("at", "When it was refused, ms.", true, int()),
        prop("attempt", "Attempt it was refused for.", true, int()),
        prop("tries", "Refusals in a row.", true, int()),
        prop(
            "not_before",
            "When the machine tries again, ms; absent when it does not.",
            false,
            int(),
        ),
        word("cause", "Why a prerequisite blocks it, if any.", false),
        word("after", "Dependency it waits for, if any.", false),
    ];
    prop(
        "launch_refused",
        "The machine's last refused launch of the current attempt, absent when none.",
        false,
        rows(fields),
    )
}

/// The `VerbRow` object schema of `actions` and `other_actions`.
fn verb_row_schema() -> Schema {
    let expects = vec![
        word("chantier", "Work item.", false),
        word("id", "Session id.", false),
        word("phase", "Phase to reopen.", false),
        prop("rev", "Revision the row was read at.", false, int()),
        word("digest", "Digest of the submission to validate.", false),
        prop("confirm", "Must be true.", false, Schema::Boolean),
        word("extend_cap", "`true` to raise the cap, as text.", false),
        word("answer", "release or keep.", false),
        word("head", "With rebind: the head displayed.", false),
        word("base", "With rebind: the merge base displayed.", false),
        word("target", "With rebind: the branch displayed.", false),
        // RG-252-1: the `on` of `delegate`, a boolean on the wire.
        prop(
            "on",
            "True grants, false withdraws the delegation.",
            false,
            Schema::Boolean,
        ),
    ];
    rows(vec![
        word("action", "Gesture id.", true),
        word("label", "Text for the button.", true),
        word("name", "Action to call.", true),
        word("option", "Value of `option`, else empty.", true),
        prop(
            "enabled",
            "True when the engine accepts it now.",
            true,
            Schema::Boolean,
        ),
        word("reason", "Why it is disabled, else empty.", true),
        prop(
            "takes_note",
            "The call takes a note.",
            true,
            Schema::Boolean,
        ),
        prop(
            "confirm",
            "Ask the pilot to confirm first.",
            true,
            Schema::Boolean,
        ),
        prop("expects", "What the call must carry.", true, rows(expects)),
    ])
}

pub(super) fn held_recs(records: &[&Rec]) -> Vec<HeldRec> {
    let held = |r: &&Rec| HeldRec {
        id: r.id.clone(),
        attempt: r.attempt,
        lifecycle: r.lifecycle(),
    };
    records.iter().map(held).collect()
}

/// RG-216-23: what the work item's non-released records hold, through `resume_sessions`.
fn held_of(records: &[&Rec], current: u32) -> Held {
    resume_sessions(&held_recs(records), current)
}

/// The latest `submitted` entry of the current phase.
fn last_submitted(c: &Chantier) -> Option<&Entry> {
    let phase = c.current().map(|i| c.phases[i].name.as_str());
    let sub = |e: &&Entry| e.kind == "submitted" && Some(e.phase.as_str()) == phase;
    c.history.iter().rev().find(sub)
}

/// RG-208-8: `sha256(head ++ "\n" ++ docs)`.
fn digest_text(head: &str, docs: &str) -> String {
    hex(&Sha256::digest(format!("{head}\n{docs}")))
}

/// The digest the pilot is shown: stored by the latest `submitted` entry of the current phase,
/// else computed lazily from its `base` (old entries hold the submitted head there); empty
/// when none was submitted.
fn digest_of(c: &Chantier, docs: &str) -> String {
    match last_submitted(c) {
        Some(e) if !e.digest.is_empty() => e.digest.clone(),
        Some(e) => digest_text(&e.base, docs),
        None => String::new(),
    }
}

/// The latest revision of each kind of the documents of `name`; none for a work item that is no story.
async fn latest_docs<S: Store>(
    ctx: &Context<'_, S>,
    project: &str,
    name: &str,
) -> Result<Vec<Revision>, ActionError> {
    if story_of(name).is_none() {
        return Ok(Vec::new());
    }
    Ok(latest(&revisions(&ctx.store, project, name).await?))
}

/// The text of the `sheet` document of `latest`.
fn sheet_of(latest: &[Revision]) -> Option<&str> {
    let sheet = latest.iter().find(|r| r.doc.kind == DocKind::Sheet);
    sheet.map(|r| r.text.as_str())
}

/// A work item with no record: not enforced (RG-ST39-1.1, assumption).
fn no_cycle(name: &str) -> Output {
    let text = |v: &str| Value::Str(v.into());
    let none = || Value::List(Vec::new());
    object([
        ("chantier", text(name)),
        ("cycle", text("no cycle")),
        ("source", text("")),
        ("current", text("")),
        ("end", text("")),
        ("alert", text("")),
        ("review", text("")),
        ("freed", Value::Int(0)),
        (
            "proposal",
            object([
                ("cycle", text("full")),
                ("reasons", Value::List(vec![text("no_file")])),
            ]),
        ),
        ("sheet_digest", text("")),
        ("sheet_commit", text("")),
        ("warnings", none()),
        ("decision", text("")),
        ("question", text("")),
        ("rev", Value::Int(0)),
        ("attempt", Value::Int(0)),
        ("digest", text("")),
        ("phases", none()),
        ("history", none()),
    ])
}

/// A work item a gesture is tied to: its exact record key, or only the name it declared.
pub(super) struct Tie {
    pub(super) key: Option<String>,
    name: String,
}

impl Tie {
    fn is(&self, key: &str) -> bool {
        self.key
            .as_deref()
            .map_or_else(|| key::unscope(key).1 == self.name, |k| k == key)
    }
}

/// The key of the work item `name` of a session on `repo`.
pub(super) fn key_of(reg: &impl scope::ProjectOf, repo: &str, name: &str) -> String {
    reg.of_repo(repo)
        .map_or_else(|| name.to_string(), |p| key::scoped(&p, name))
}

/// Sessions' and gestures' work items a gesture is tied to (RG-ST39-2.1): its verified
/// depositor's, its copy's marker, the one it declared.
pub(super) fn tied(
    data: &Path,
    ext: &Extension,
    sessions: &[Rec],
    reg: &scope::Registry<'_>,
) -> Vec<Tie> {
    let mut out = Vec::new();
    if ext.verified
        && let Some(r) = sessions.iter().find(|r| r.id == ext.session)
    {
        let key = Some(scope::session_item_key(reg, r));
        out.push(Tie {
            key,
            name: r.chantier.clone(),
        });
    }
    if let Some((prefix, name)) = scoped_chantier_of_path(&data.to_string_lossy(), &ext.copy) {
        let key = Some(prefix.map_or_else(|| name.clone(), |p| format!("{p}/{name}")));
        out.push(Tie { key, name });
    }
    if valid_name(&ext.chantier) {
        out.push(Tie {
            key: None,
            name: ext.chantier.clone(),
        });
    }
    out
}

/// What a launch is allowed to do: the record writes, and its key (RG-76-6).
pub(super) struct Gate {
    pub(super) writes: Vec<(String, String, Change)>,
    pub(super) phase: String,
    pub(super) round: u32,
    /// The attempt this launch is for (ST-208 RG-208-19).
    pub(super) attempt: u32,
    /// The router's inputs for this launch (ST-138 RG-138-4).
    pub(super) route: Route,
    /// The latest `sheet` document.
    pub(super) sheet: Option<String>,
    /// The work item's record key, project and record, for `raise_cap` (RG-138-5).
    pub(super) key: String,
    pub(super) project: String,
    pub(super) rec: Chantier,
}

/// What the router reads about a launch, as `anvil_agents::router::Task` minus the role.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Route {
    pub(super) failed_passes: u32,
    pub(super) has_skeleton: bool,
    pub(super) zone: Option<Zone>,
    pub(super) fan_in: Option<u32>,
}

/// A code-phase session as `failed_passes_of` reads it.
#[derive(Debug, Clone)]
pub(super) struct Pass {
    pub(super) id: String,
    pub(super) phase: String,
    pub(super) ended: bool,
    pub(super) limit_hit: bool,
    /// Stopped by the pilot by hand: a pilot decision, not a failed pass.
    pub(super) pilot_stop: bool,
    /// The class kept of the ended run (RG-253-12); an absent word reads `Unknown`.
    pub(super) class: anvil_agents::delegation::Class,
}

/// Distinct crates among `callers`: nearest enclosing dir of `cargo_dirs` (`crates/a/`), else its own crate `""`.
fn fan_in_of(callers: &[String], cargo_dirs: &[String]) -> u32 {
    let own = |c: &String| {
        cargo_dirs
            .iter()
            .filter(|d| c.starts_with(d.as_str()))
            .max_by_key(|d| d.len())
            .cloned()
            .unwrap_or_default()
    };
    let crates: std::collections::BTreeSet<String> = callers.iter().map(own).collect();
    crates.len() as u32
}

/// `reopened` entries of `code`, plus ended code sessions with no `submitted` by their id, no
/// `LimitHit`, no pilot stop, and a kept class `reasoning` or `red` only (RG-253-12): a
/// transport, quota, permission, budget or unknown end no longer escalates the next launch.
fn failed_passes_of(history: &[anvil_agents::chantier::Entry], sessions: &[Pass]) -> u32 {
    let back = history
        .iter()
        .filter(|e| e.kind == "reopened" && e.phase == "code")
        .count();
    let submitted = |id: &str| history.iter().any(|e| e.kind == "submitted" && e.by == id);
    let plain = sessions
        .iter()
        .filter(|p| p.phase == "code" && p.ended && !p.limit_hit && !p.pilot_stop)
        .filter(|p| !submitted(&p.id))
        .filter(|p| {
            matches!(
                p.class,
                anvil_agents::delegation::Class::Reasoning | anvil_agents::delegation::Class::Red
            )
        })
        .count();
    (back + plain) as u32
}

/// The code-phase sessions as `failed_passes_of` reads them.
fn passes_of<'a>(
    sessions: impl Iterator<Item = (&'a Rec, anvil_agents::session::State)>,
) -> Vec<Pass> {
    sessions
        .map(|(r, state)| Pass {
            id: r.id.clone(),
            phase: r.phase.clone(),
            ended: !state.live(),
            limit_hit: r
                .alerts
                .iter()
                .any(|(a, _)| a.starts_with(anvil_agents::session::Alert::LimitHit.as_str())),
            pilot_stop: matches!(r.stopped_by.as_str(), "pilot" | "system"),
            class: r.class,
        })
        .collect()
}

/// Work item record with the alert `cap_reached` raised, written under the pilot's next decision (RG-138-5).
pub(super) async fn raise_cap<S: Store>(
    ctx: &Context<'_, S>,
    key: &str,
    rec: &Chantier,
    project: &str,
) -> Result<(), ActionError> {
    let mut c = rec.clone();
    c.alert = Alert::CapReached;
    ctx.store
        .apply(&writes(key, &c, with_project(vec![], project)))
        .await
        .map_err(map_apply)
        .map(drop)
}

/// What the router and the code pack read at the validated bases of `rec`: the sheet's text and the story's lock.
pub(super) struct Reads {
    pub num: String,
    pub text: Option<String>,
    pub sheet_base: String,
    pub skeleton_base: Option<String>,
    pub lock: Option<anvil_ctdd::lock::Lock>,
}

/// `None` when `name` is no story or its sheet is not validated; `sheet` is the latest `sheet` document; every git read that fails leaves its field empty.
pub(super) fn reads_of(
    root: &Path,
    name: &str,
    rec: &Chantier,
    sheet: Option<&str>,
) -> Option<Reads> {
    let (_, num) = story_of(name)?;
    let validated = |p| {
        let base = rec.handed_over(p).filter(|b| !b.is_empty());
        base.map(String::from)
    };
    let sheet_base = validated("sheet")?;
    let skeleton_base = validated("skeleton");
    // Recomputed at the skeleton base (ST-197 RG-197-26); a failed read or an empty seal is no lock.
    let lock = skeleton_base
        .as_deref()
        .zip(sheet)
        .and_then(|(b, t)| seal_at(root, b, &cited_of(t, &num)).ok())
        .filter(|l| !l.tests.is_empty() || !l.files.is_empty());
    Some(Reads {
        text: sheet.map(String::from),
        num,
        sheet_base,
        skeleton_base,
        lock,
    })
}

/// The router inputs readable from the validated bases of `rec` (`reads_of`).
// ponytail: fan-in reads the whole base tree and indexes it on every code launch under the launch lock; cache by base sha later.
fn route_in(
    root: &Path,
    name: &str,
    rec: &Chantier,
    sheet: Option<&str>,
    role: &str,
    phase: &str,
    failed_passes: u32,
) -> Route {
    let mut route = Route {
        failed_passes,
        ..Route::default()
    };
    let Some(r) = reads_of(root, name, rec, sheet) else {
        return route;
    };
    if let Some(t) = &r.text {
        route.zone = strictest_zone(&facts_of(root, &r.num, t, Size::L).files);
    }
    route.has_skeleton = r.lock.is_some();
    if role == "codeur" && phase == "code" {
        let files: Vec<String> = r
            .text
            .map(|t| {
                parse_sheet(&t, &r.num)
                    .files()
                    .iter()
                    .map(|f| f.to_string())
                    .collect()
            })
            .unwrap_or_default();
        let base = r.skeleton_base.as_deref().unwrap_or(&r.sheet_base);
        route.fan_in = fan_in_at(root, base, &files);
    }
    route
}

/// Distinct crates among the untouched callers of the symbols of `files` in the tree of `base`.
fn fan_in_at(root: &Path, base: &str, files: &[String]) -> Option<u32> {
    let tree = checkout::read_tree(root, base).ok()?;
    let none = Snapshot::from_files(&[]);
    let r = anvil_diff::radius::radius(&tree, &none, files, &anvil_codegraph::extract_rust)?;
    let dirs: Vec<String> = tree
        .paths
        .iter()
        .filter_map(|p| p.strip_suffix("Cargo.toml"))
        .filter(|d| d.is_empty() || d.ends_with('/'))
        .map(String::from)
        .collect();
    let callers: Vec<String> = r.untouched_callers.into_iter().map(|c| c.file).collect();
    Some(fan_in_of(&callers, &dirs))
}

/// The inputs of `decide`.
struct Ask {
    option: String,
    note: String,
    project: String,
    digest: String,
    cycle: String,
    size: String,
    extend_cap: bool,
    /// The `rev` the pilot saw (required, RG-208-7).
    rev: u64,
    cites: Vec<Cite>,
}

/// `rev` of a pilot write: a whole number, 0 or more; absent or anything else is `input_invalid`
/// (never read as 0). A session reads 0 (`end` as a session carries none); dispatch refuses a session on pilot-only actions.
pub(super) fn rev_of<S: Store>(ctx: &Context<'_, S>, input: &Value) -> Result<u64, ActionError> {
    if ctx.principal.session().is_some() {
        return Ok(0);
    }
    let bad = |why| to_error(Refusal::new(INPUT_INVALID, "rev", why));
    match input {
        Value::Object(o) => match o.get("rev") {
            Some(Value::Int(n)) if *n >= 0 => Ok(*n as u64),
            Some(_) => Err(bad("a whole number, 0 or more")),
            None => Err(bad("required: the `rev` read with `show`")),
        },
        _ => Err(bad("required: the `rev` read with `show`")),
    }
}

/// The `rev` input property of a pilot write.
pub(super) fn rev_input() -> Property {
    prop(
        "rev",
        "The `rev` of the work item the pilot read (`show`): a different one is refused as rev_stale.",
        false,
        int(),
    )
}

/// `digest` of a write, else the older `sheet_digest` (the sheet's own guard). A pilot's
/// `validate` must carry one, 64 lowercase hex: absent or malformed is `input_invalid`
/// (RG-208-8); a wrong one is refused later as `gesture_changed`.
fn digest_in(input: &Value) -> Result<String, ActionError> {
    let d = s(input, "digest");
    let d = if d.is_empty() {
        s(input, "sheet_digest")
    } else {
        d
    };
    if s(input, "option") != "validate" {
        return Ok(d);
    }
    let hex64 = |v: &Value| matches!(v, Value::Str(t) if t.len() == 64 && t.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')));
    let sent = match input {
        Value::Object(o) => o.get("digest").or_else(|| o.get("sheet_digest")),
        _ => None,
    };
    match sent {
        Some(v) if hex64(v) => Ok(d),
        _ => Err(to_error(Refusal::new(
            INPUT_INVALID,
            "digest",
            "required with validate: the 64-hex `digest` read with `show`",
        ))),
    }
}

/// The outcome of one pilot event under the lock.
pub(super) enum Moved {
    /// The event key was already recorded: the answer, nothing written.
    Replay(Output),
    /// The record written and the repository of the work item.
    Done(Chantier, String),
}

/// `cites` of a pilot write (RG-208-45): required, a list of JSON citation lines (`[]` when
/// none); absent, not a list, a non-string item or a malformed line is `input_invalid`.
fn cites_of(input: &Value) -> Result<Vec<Cite>, ActionError> {
    let bad = |f: &str, why| to_error(Refusal::new(INPUT_INVALID, f, why));
    let items = match input {
        Value::Object(o) => match o.get("cites") {
            Some(Value::List(l)) => l,
            Some(_) => return Err(bad("cites", "a list of JSON citation lines")),
            None => {
                return Err(bad(
                    "cites",
                    "required: a list of citations (`[]` when none)",
                ));
            }
        },
        _ => {
            return Err(bad(
                "cites",
                "required: a list of citations (`[]` when none)",
            ));
        }
    };
    let cite = |(i, v): (usize, &Value)| match v {
        Value::Str(l) => {
            cite_from_line(l).ok_or_else(|| bad(&format!("cites[{i}]"), "a JSON citation line"))
        }
        _ => Err(bad(&format!("cites[{i}]"), "a JSON citation line")),
    };
    items.iter().enumerate().map(cite).collect()
}

/// RG-208-17: the one fence helper of the session actions (`submit` now; S-A4, S-A6 later).
pub(super) fn session_fence(st: &Stored, by: &Rec) -> Result<(), ActionError> {
    if matches!(by.lifecycle(), Lifecycle::Ended(_) | Lifecycle::Released) {
        let why = "session ended or released";
        return Err(to_error(Refusal::new(SESSION_FENCED, "session", why)));
    }
    anvil_agents::chantier::fenced(&st.rec, by.attempt, by.released).map_err(to_error)
}

/// RG-197-19: the caller's session record re-read under `lock(&data)`, then `session_fence`.
pub(super) async fn fence_under_lock<S: Store>(
    ctx: &Context<'_, S>,
    st: &Stored,
    by: &Rec,
) -> Result<Rec, ActionError> {
    // M-3: the session's authority is re-read under the lock (a release or fence in the gap).
    let by = recs(&ctx.store)
        .await?
        .into_iter()
        .find(|r| r.id == by.id)
        .unwrap_or_else(|| {
            let mut gone = by.clone();
            gone.released = true;
            gone
        });
    session_fence(st, &by)?;
    Ok(by)
}

fn parse_size(v: &str) -> Result<Size, ActionError> {
    match v {
        "" | "L" => Ok(Size::L),
        "S" => Ok(Size::S),
        "M" => Ok(Size::M),
        _ => Err(to_error(Refusal::new(PHASE_INVALID, "size", "S, M or L"))),
    }
}

/// Story id and number of a work item named after its story (`st-76`: `ST-76`, `76`).
pub(super) fn story_of(name: &str) -> Option<(String, String)> {
    let n = name.strip_prefix("st-")?;
    (!n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
        .then(|| (name.to_uppercase(), n.into()))
}

fn strongest_zone(files: &[String], zones: &zones::Zones) -> &'static str {
    submit::sheet_zone(
        files,
        |f| zones::covered_zone(f, zones).is_some(),
        |f| zone_of(zones::zone_of(f, zones)),
    )
}

/// The `lock` field of a `story_lock` record: `{tests, files}` (ST-197 RG-197-1).
fn lock_json(lock: &anvil_ctdd::lock::Lock) -> String {
    let tests: Vec<_> = lock
        .tests
        .iter()
        .map(|s| serde_json::json!({"symbol": s.symbol, "body_hash": s.body_hash}))
        .collect();
    serde_json::json!({"tests": tests, "files": lock.files}).to_string()
}

/// `Zone` of the cycle rules from the diff crate's.
fn zone_of(z: zones::Zone) -> Zone {
    match z {
        zones::Zone::Full => Zone::Full,
        zones::Zone::Std => Zone::Std,
        zones::Zone::Gen => Zone::Gen,
    }
}

// ponytail: runs git processes on every `show`; cost if the UI polls it, then cache by head.
/// The facts of RG-76-2 for the files named in `text`, read on the base of the repository
/// (`origin/main`, else `main`). A file with no zone there has none; a Full-paths list that
/// does not read counts every file as listed; a repository without one lists nothing.
fn facts_of(root: &Path, num: &str, text: &str, size: Size) -> Facts {
    let base = checkout::default_base(root);
    let on_base = base
        .as_deref()
        .and_then(|b| checkout::zone_files(root, b).ok())
        .and_then(|f| zones::parse(&f).ok());
    let list = "scripts/full-paths.toml";
    let listed = match base.as_deref().map(|b| checkout::blob_at(root, b, list)) {
        Some(Ok(Some(t))) => zones::parse(&[(list, t)]).ok().map(Some),
        Some(Err(_)) => None,
        Some(Ok(None)) | None => Some(None),
    };
    let sheet = parse_sheet(text, num);
    let mut files = Vec::new();
    for path in sheet.files() {
        let zone = on_base
            .as_ref()
            .and_then(|z| zones::covered_zone(path, z))
            .map(zone_of);
        let full_path = match &listed {
            None => true,
            Some(None) => false,
            Some(Some(z)) => zones::covered_zone(path, z) == Some(zones::Zone::Full),
        };
        files.push(FileFact {
            path: path.into(),
            zone,
            full_path,
        });
    }
    Facts { size, files }
}

/// Id and status of the tasks of the work item `name`.
async fn task_states<S: Store>(
    ctx: &Context<'_, S>,
    project: &str,
    name: &str,
) -> Result<Vec<(String, TaskStatus)>, ActionError> {
    let tasks = super::work::tasks_of(&ctx.store, project, name).await?;
    Ok(tasks.into_iter().map(|t| (t.id, t.status)).collect())
}

/// Every test of the `wanted` Rust files of `tree`: `(tags, sealed)`; `Err` on a failed read.
fn tests_at(
    tree: &Snapshot,
    wanted: impl Fn(&str) -> bool,
) -> Result<Vec<(Vec<String>, Sealed)>, String> {
    let mut out = Vec::new();
    let rust = tree.paths.iter().filter(|p| p.ends_with(".rs"));
    for p in rust.filter(|p| wanted(p)) {
        let text = match tree.read(p) {
            Ok(t) => t,
            // no Rust test in these
            Err(FileProblem::NotUtf8 | FileProblem::Symlink) => continue,
            Err(_) => return Err(format!("{p}: cannot be read")),
        };
        for s in anvil_codegraph::extract_rust(&text).symbols {
            if s.is_test {
                // RG-252-6: the seal covers the attributes, the signature and the body
                let sealed = Sealed {
                    symbol: format!("{p}#{}", s.symbol_id),
                    body_hash: anvil_codegraph::rust::items::sha256_hex(
                        format!("{}{}", s.signature_skeleton, s.body_hash).as_bytes(),
                    ),
                };
                out.push((s.tags, sealed));
            }
        }
    }
    Ok(out)
}

/// Skeleton submit: seals the tests the `cited` rules tag at `head`, runs them with `run`, refuses a test that did not fail.
fn seal_skeleton(
    copy: &Path,
    head: &str,
    cited: &[String],
    run: &dyn Fn(&Path, &[Sealed]) -> Vec<RunResult>,
) -> Result<anvil_ctdd::lock::Lock, Vec<Violation>> {
    let lock = seal_at(copy, head, cited).map_err(|why| {
        vec![Violation {
            subject: why,
            kind: Kind::NotRun,
            detail: String::new(),
        }]
    })?;
    let bad = anvil_ctdd::lock::check_red(&lock, &run(copy, &lock.tests));
    if bad.is_empty() { Ok(lock) } else { Err(bad) }
}

/// The lock of the `cited` rules over the tree `head`: nothing is run (ST-197 RG-197-26).
/// `Err` when the tree or a listed blob cannot be read: an unread base never gives an empty lock.
fn seal_at(copy: &Path, head: &str, cited: &[String]) -> Result<anvil_ctdd::lock::Lock, String> {
    let tree = checkout::read_tree(copy, head)?;
    let read = |p: &str| tree.read(p).map_err(|_| format!("{p}: cannot be read"));
    let tagged: Vec<(String, Sealed)> = tests_at(&tree, |_| true)?
        .into_iter()
        .flat_map(|(tags, s)| tags.into_iter().map(move |t| (t, s.clone())))
        .collect();
    let mut domains = Vec::new();
    for spec_path in tree.paths.iter().filter(|p| {
        p.strip_prefix("laws/")
            .is_some_and(|r| r.ends_with(".spec") && !r.contains('/'))
    }) {
        let text = read(spec_path)?;
        let spec =
            anvil_ctdd::spec::parse(&text).map_err(|_| format!("{spec_path}: does not parse"))?;
        let law_path = spec_path.replace(".spec", ".law");
        let mut files = vec![(
            spec_path.clone(),
            anvil_codegraph::rust::items::sha256_hex(text.as_bytes()),
        )];
        if tree.paths.contains(&law_path) {
            let law = read(&law_path)?;
            files.push((
                law_path,
                anvil_codegraph::rust::items::sha256_hex(law.as_bytes()),
            ));
        }
        domains.push(DomainFiles {
            rules: spec.rules.iter().map(|r| r.id.clone()).collect(),
            files,
        });
    }
    Ok(anvil_ctdd::lock::seal(cited, &tagged, &domains))
}

/// Code submit: sealed tests, locked files (`Locked::Bytes`) and files outside `allowed` (plus the story folder and `Cargo.lock`), `base` to `head`; sorted.
fn code_violations(
    copy: &Path,
    story: &str,
    lock: &anvil_ctdd::lock::Lock,
    (base, head): (&str, &str),
    allowed: &[String],
) -> Result<Vec<Violation>, String> {
    let mut out = Vec::new();
    let changed = anvil_diff::repo::changed_between(copy, base, head)
        .map_err(|_| "the files changed since the launch base cannot be read".to_string())?;
    let blob = |rev: &str, p: &str| checkout::blob_at(copy, rev, p).ok().flatten();
    let diff: Vec<Diffed> = changed
        .iter()
        .map(|p| {
            let (before, after) = (blob(base, p), blob(head, p));
            let kind = match (&before, &after) {
                (None, _) => ChangeKind::Added,
                (_, None) => ChangeKind::Deleted,
                _ => ChangeKind::Modified,
            };
            Diffed {
                path: p.clone(),
                kind,
                before,
                after,
            }
        })
        .collect();
    let folder = format!(".ctdd/stories/{story}/");
    let mut globs: Vec<&str> = allowed.iter().map(String::as_str).collect();
    globs.extend([folder.as_str(), "Cargo.lock"]);
    globs.extend(lock.files.iter().map(|(p, _)| p.as_str()));
    let locked: Vec<Locked> = lock
        .files
        .iter()
        .map(|(file, sha256)| {
            Locked::Bytes(LockedBytes {
                file: file.clone(),
                sha256: sha256.clone(),
            })
        })
        .collect();
    if let Err(bounds) = verify_task_bounds(&diff, &globs, &locked) {
        for b in bounds {
            let (subject, kind) = match b {
                Bound::Outside { path } | Bound::BadPath { path } => (path, Kind::FileOutside),
                Bound::LockedChanged { file, .. }
                | Bound::LockedRemoved { file, .. }
                | Bound::LockedFileMoved { file } => (file, Kind::LawLocked),
            };
            out.push(Violation {
                subject,
                kind,
                detail: String::new(),
            });
        }
    }
    let mut files: Vec<String> = lock
        .tests
        .iter()
        .filter_map(|s| s.symbol.split_once('#').map(|x| x.0.to_string()))
        .collect();
    files.sort();
    files.dedup();
    // A failed read gives no test: every sealed one is then reported.
    let now: Vec<Sealed> = checkout::read_tree(copy, head)
        .and_then(|t| tests_at(&t, |p| files.iter().any(|f| f == p)))
        .unwrap_or_default()
        .into_iter()
        .map(|(_, s)| s)
        .collect();
    out.extend(anvil_ctdd::lock::verify(lock, &now));
    out.sort();
    Ok(out)
}

/// The manifest of the package of `symbol` in `copy`: the first `Cargo.toml` above the
/// file. `None` when the copy holds no package above it.
fn package_manifest(copy: &Path, symbol: &str) -> Option<PathBuf> {
    let (file, _) = symbol.split_once('#')?;
    let mut dir = Path::new(file).parent();
    while let Some(d) = dir {
        let manifest = copy.join(d).join("Cargo.toml");
        if manifest.is_file() {
            return Some(manifest);
        }
        dir = d.parent();
    }
    None
}

/// The command that runs the sealed test `symbol` in `copy`: the manifest of its package, then
/// the arguments after `cargo` (RG-252-7). `None` when the symbol names no test or no package.
pub(super) fn sealed_command(copy: &Path, symbol: &str) -> Option<(PathBuf, Vec<String>)> {
    let (file, name) = symbol.split_once('#')?;
    let manifest = package_manifest(copy, symbol)?;
    // Without `-q` the sealed test's own line is in the output (RG-252-7).
    let mut args: Vec<String> = [
        "test",
        "--all-features",
        "--target-dir",
        "target",
        "--manifest-path",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    args.push(manifest.to_string_lossy().into_owned());
    match program_of(copy, &manifest, file) {
        Program::Lib => args.push("--lib".into()),
        Program::Bins => args.push("--bins".into()),
        Program::Test(t) => {
            args.push("--test".into());
            args.push(t);
        }
    }
    args.push("--".into());
    args.push(name.into());
    Some((manifest, args))
}

/// The program that runs `file` of the package of `manifest` (RG-252-7), read once from
/// `cargo metadata`: the target whose `src_path` is the file, `--lib` when the package has a
/// lib target, `all` when no test target holds the file.
enum Program {
    Lib,
    Bins,
    Test(String),
}

fn program_of(copy: &Path, manifest: &Path, file: &str) -> Program {
    let want = std::fs::canonicalize(copy.join(file)).unwrap_or_else(|_| copy.join(file));
    let want_manifest = std::fs::canonicalize(manifest).unwrap_or_else(|_| manifest.to_path_buf());
    let out = std::process::Command::new("cargo")
        .args([
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--manifest-path",
        ])
        .arg(manifest)
        .output();
    let targets = out
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| serde_json::from_slice::<serde_json::Value>(&o.stdout).ok())
        .and_then(|v| {
            // cargo lists every workspace member: keep the package of `manifest`.
            v.get("packages")?
                .as_array()?
                .iter()
                .find(|p| {
                    p.get("manifest_path")
                        .and_then(|m| m.as_str())
                        .is_some_and(|m| {
                            std::fs::canonicalize(m).unwrap_or_else(|_| PathBuf::from(m))
                                == want_manifest
                        })
                })?
                .get("targets")?
                .as_array()
                .cloned()
        })
        .unwrap_or_default();
    let kinds = |t: &serde_json::Value| {
        t.get("kind")
            .and_then(|k| k.as_array())
            .cloned()
            .unwrap_or_default()
    };
    let has = |t: &serde_json::Value, k: &str| kinds(t).iter().any(|x| x.as_str() == Some(k));
    let holds = |t: &serde_json::Value| {
        let p = t
            .get("src_path")
            .and_then(|s| s.as_str())
            .unwrap_or_default();
        std::fs::canonicalize(p).unwrap_or_else(|_| PathBuf::from(p)) == want
    };
    if let Some(t) = targets.iter().find(|t| holds(t)) {
        let name = t
            .get("name")
            .and_then(|n| n.as_str())
            .unwrap_or_default()
            .to_string();
        if has(t, "test") {
            return Program::Test(name);
        }
        return if has(t, "lib") {
            Program::Lib
        } else {
            Program::Bins
        };
    }
    // the file is a module of another target, or the metadata cannot be read
    if file.starts_with("tests/") || file.contains("/tests/") {
        return Program::Test("all".into());
    }
    if targets.iter().any(|t| has(t, "lib")) {
        Program::Lib
    } else {
        Program::Bins
    }
}

/// The outcome of a sealed run, read from the lines of the tests whose path ends with the
/// sealed symbol (RG-252-7): `None` when no test ran. A same-named neighbour does not decide;
/// one failure among the matching lines is `Failed`, `ignored` is not run.
pub(super) fn outcome_of(stdout: &str, ok: bool, name: &str) -> Option<Ran> {
    let mut ran = false;
    let mut ignored = false;
    for line in stdout.lines() {
        let Some(rest) = line.strip_prefix("test ") else {
            continue;
        };
        let Some((path, result)) = rest.split_once(" ... ") else {
            continue;
        };
        // a `should panic` test prints `test a::t - should panic ... ok`
        let path = path.split(" - ").next().unwrap_or(path);
        // the line names the sealed test: its path is `name` or ends with `::name`
        if path != name && !path.ends_with(&format!("::{name}")) {
            continue;
        }
        match result.trim() {
            "ok" => ran = true,
            "ignored" => ignored = true,
            _ => return Some(Ran::Failed),
        }
    }
    // RG-252-7: an ignored sealed test did not run; no same-named neighbour answers for it
    if ignored {
        return None;
    }
    if ran {
        return Some(Ran::Passed);
    }
    // a compile error prevents any test line; a run that started without the sealed test's
    // line leaves it unrun
    if !ok && !stdout.contains("running ") {
        return Some(Ran::NotCompiled);
    }
    None
}

/// Runs each sealed test alone with `cargo test`; a test that did not run has no result.
/// ST-254 RG-254-3 (T-5 option a): the cargo carries the holder's marker, so a nested cargo
/// of a sealed test takes no second turn; the caller holds the lane in process for the whole
/// run (`hold_lane` of `modules::turn` at the call sites), and this signature is unchanged so
/// the sealed REF-01 test stays.
fn run_sealed(copy: &Path, tests: &[Sealed]) -> Vec<RunResult> {
    run_sealed_detail(copy, tests)
        .into_iter()
        .map(|(r, _)| r)
        .collect()
}

/// `run_sealed` with cargo's first error line of each run riding along (RG-253-14, da A3),
/// for the refusal message of a refused hand-over.
fn run_sealed_detail(copy: &Path, tests: &[Sealed]) -> Vec<(RunResult, Option<String>)> {
    let mut out = Vec::new();
    for s in tests {
        let Some((_, args)) = sealed_command(copy, &s.symbol) else {
            continue;
        };
        let mut cmd = std::process::Command::new("cargo");
        // Builds in the copy: another folder can hold another worktree's programs.
        cmd.current_dir(copy)
            .env_remove("CARGO_BUILD_BUILD_DIR")
            .args(&args);
        for (k, v) in anvil_agents::turn::holder_env() {
            cmd.env(k, v);
        }
        let Ok(res) = cmd.output() else {
            continue;
        };
        let text = String::from_utf8_lossy(&res.stdout);
        let err = String::from_utf8_lossy(&res.stderr);
        let name = s
            .symbol
            .rsplit_once('#')
            .map_or(s.symbol.as_str(), |(_, n)| n);
        let Some(outcome) = outcome_of(&text, res.status.success(), name) else {
            continue;
        };
        let line = anvil_agents::precheck::first_error_line(&text, &err);
        out.push((
            RunResult {
                test: s.symbol.clone(),
                outcome,
            },
            line,
        ));
    }
    out
}

/// The lanes of a sealed run (ST-254 RG-254-3): the pilot setting `turn_lanes`, read from
/// the already-open store; absent or invalid reads as the default 1 (RG-254-1).
async fn sealed_lane_lanes<S: Store>(ctx: &Context<'_, S>) -> Result<usize, ActionError> {
    let settings = ctx
        .store
        .state("settings", "pilot")
        .await
        .map_err(map_store)?;
    Ok(anvil_agents::settings::TurnSettings::from_texts(
        settings.and_then(|s| s.text("turn_lanes")).as_deref(),
    )
    .turn_lanes)
}

/// The first 5 uncommitted or untracked paths of `copy`, as `git status --porcelain` gives them,
/// ignored files excepted (RG-252-6); empty when clean. A git failure is a refusal, never "clean".
pub(super) fn dirty_paths(copy: &Path) -> Result<Vec<String>, ActionError> {
    let out = std::process::Command::new("git")
        .current_dir(copy)
        .args(["status", "--porcelain"])
        .output();
    match out {
        Ok(o) if o.status.success() => Ok(String::from_utf8_lossy(&o.stdout)
            .lines()
            .filter_map(|l| l.get(3..))
            .take(5)
            .map(str::to_string)
            .collect()),
        _ => Err(precheck_failed(
            "the copy's state cannot be read: git status failed".into(),
        )),
    }
}

fn violation_findings(v: Vec<Violation>) -> Vec<Finding> {
    v.into_iter()
        .map(|v| Finding {
            rule: v.kind.name(),
            file: v.subject,
            line: 0,
        })
        .collect()
}

// ponytail: two diffs per submit of `sheet` or `code`.
/// Every file changed from `base` to `head` in `copy` (deleted, empty and binary ones too) with its added lines `(line, text)`.
fn added_lines(copy: &Path, base: &str, head: &str) -> Result<Vec<Changed>, String> {
    if !is_commit(base) || !is_commit(head) {
        return Err("the launch base or the head is not a commit id".into());
    }
    let diff = |how: &[&str]| {
        let out = canon_diff_no_renames(copy, how, base, head);
        let out = out.map_err(|e| format!("the diff since the launch base: {}", e.id()))?;
        Ok::<_, String>(String::from_utf8_lossy(&out).into_owned())
    };
    let mut files: Vec<Changed> = diff(&["--name-only", "-z"])?
        .split_terminator('\0')
        .map(|p| Changed {
            path: p.into(),
            added: Vec::new(),
        })
        .collect();
    // The patch lists the same files in the same order; a type change repeats its header.
    let mut seen = 0usize;
    let mut header = String::new();
    let mut line = 0usize;
    let mut in_hunk = false;
    for l in diff(&["--text"])?.lines() {
        if l.starts_with("diff --git ") {
            seen += usize::from(l != header);
            header = l.into();
            in_hunk = false;
        } else if let Some(h) = l.strip_prefix("@@ ") {
            in_hunk = true;
            let plus = h.split(' ').find(|p| p.starts_with('+')).unwrap_or("+0");
            let start = plus[1..].split(',').next().unwrap_or("0");
            line = start.parse().unwrap_or(0);
        } else if in_hunk
            && let Some(text) = l.strip_prefix('+')
            && let Some(f) = files.get_mut(seen - 1)
        {
            f.added.push((line, text.into()));
            line += 1;
        }
    }
    if seen != files.len() {
        return Err("the diff since the launch base cannot be read".into());
    }
    Ok(files)
}

/// The latest `sheet` document, the commit submitted with `sheet` and the proposal. Empty (but
/// `docs`) when there is no such commit or document.
fn sheet_view(name: &str, st: &Stored, docs: &[Revision], size: Size) -> SheetView {
    let none = SheetView {
        docs: docs_digest(docs),
        ..SheetView::default()
    };
    let submitted = |e: &&Entry| e.kind == "submitted" && e.phase == "sheet";
    let last = st.rec.history.iter().rev().find(submitted);
    let commit = last.map(|e| e.base.clone()).filter(|b| !b.is_empty());
    let (Some(commit), Some((_, num)), Some(text)) = (commit, story_of(name), sheet_of(docs))
    else {
        return none;
    };
    let p = propose(&facts_of(Path::new(&st.repo), &num, text, size));
    SheetView {
        digest: hex(&Sha256::digest(format!("{commit}\n{text}"))),
        commit,
        proposal: Some((p.light, p.reasons)),
        ..none
    }
}

impl<R: anvil_core::Repo> Agents<R> {
    /// A `rev_stale` refusal carries the `state` `show` gives (sheet view included, RG-208-7); a read error never replaces it.
    pub(super) async fn restate<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        input: &Value,
        r: Result<Output, ActionError>,
    ) -> Result<Output, ActionError> {
        let Err(e) = r else { return r };
        let Some(Value::Object(mut d)) = e.data().cloned().filter(|_| e.id() == REV_STALE) else {
            return Err(e);
        };
        // the state under the lock stays unless the item is still at that `rev` and readable
        let c = s(input, "chantier");
        let at = d.get("rev").cloned();
        if let Ok(Some(st)) = read_stored(ctx, &c, &s(input, "project")).await
            && at == Some(Value::Int(st.rec.rev() as i64))
            && let Ok(state) = self.shown(ctx, &c, &st).await
        {
            d.insert("state".into(), state);
        }
        Err(e.with_data(Value::Object(d)))
    }

    /// What one call reads once for every item (RG-217-26).
    async fn seen<S: Store>(&self, ctx: &Context<'_, S>) -> Result<Seen, ActionError> {
        let all = recs(&ctx.store).await?;
        let at = self.data().ok().and_then(|d| read_at(&d));
        let since = observed_since(all.iter(), at, ctx.clock.now());
        let limits = super::limit::open_limits(&ctx.store).await?;
        let (items, _) = ctx.store.items().await.map_err(map_store)?;
        Ok(Seen {
            all,
            since,
            limits,
            items,
        })
    }

    /// The `PrState` of `st` (RG-217-29): read for a live item with a review, a pilot principal
    /// and `within` budget; else `Unreadable` without a read.
    async fn pr_for<S: Store>(&self, ctx: &Context<'_, S>, st: &Stored, within: bool) -> PrState {
        let pilot = matches!(
            ctx.principal,
            anvil_core::Principal::Pilot | anvil_core::Principal::LocalCli
        );
        match (
            st.rec.review.as_str(),
            within && pilot && st.rec.live().is_ok(),
        ) {
            ("", _) => PrState::NoReview,
            (review, true) => self.pr_state(&st.repo, review).await,
            _ => PrState::Unreadable,
        }
    }

    /// `show` of a work item with a record: the fields of `show_of`, the decision warnings, the
    /// merged-outside fact, the stored refusal and the blocking view (one forge read).
    async fn shown<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        name: &str,
        st: &Stored,
    ) -> Result<Output, ActionError> {
        let seen = self.seen(ctx).await?;
        let docs = latest_docs(ctx, &st.project, name).await?;
        let sheet = sheet_view(name, st, &docs, Size::L);
        let reg = scope::Registry(ctx.projects);
        let mut pr = self.pr_for(ctx, st, true).await;
        // git is read only when the merge is next: every phase validated, the pull request open
        let mut now = None;
        if pr == PrState::Open && st.rec.all_validated() {
            now = self.pr_now(&ctx.store, st).await;
            if now.as_ref().is_some_and(|(s, _)| *s == ForgeState::Merged) {
                (pr, now) = (PrState::Merged, None);
            }
        }
        let read = now.as_ref().and_then(|(_, r)| r.as_ref().ok());
        let differs = now.as_ref().and_then(|_| patch_differs(&st.rec, read));
        let mut out = show_of(name, st, &sheet);
        let g = gather(st, &seen, &reg);
        let served = g.refusal.map(served_refusal);
        let open = !close_item(&seen.items, &st.decision).is_empty();
        let warn = decision_check(&st.rec, &st.decision, open).id().map(|id| {
            let message = Value::Str(warning_message(id).into());
            object([("id", Value::Str(id.into())), ("message", message)])
        });
        if let Value::Object(o) = &mut out {
            o.insert(
                "decision_warnings".into(),
                Value::List(warn.into_iter().collect()),
            );
            o.insert("merged_outside".into(), Value::Bool(pr == PrState::Merged));
            o.extend(served.map(|v| ("launch_refused".to_string(), v)));
        }
        let digest = digest_of(&st.rec, &sheet.docs);
        let mut facts = collect(name, st, &g, pr, &digest, ctx.clock.now());
        self.review_facts(ctx, st, &mut facts).await?;
        // RG-252-9: what follows the ended run of the held session, before the view is computed
        let mut hold_word: Option<String> = None;
        if let Some(ended) = self.ended_of(ctx, st, &seen.all, &seen.items).await? {
            facts.after = Some(ended.after);
            if let After::Hold(word) = ended.after {
                hold_word = Some(word.to_string());
                // RG-253-13: the question hold names the decision item it waits for.
                if word == "question"
                    && let Some(q) = &ended.question
                    && let Value::Object(o) = &mut out
                {
                    o.insert("hold_request".into(), Value::Str(q.clone()));
                }
            }
        }
        // RG-253-9: the why line of the session holding the current attempt, absent when none.
        let holder = mine_of(&seen.all, &reg, st)
            .into_iter()
            .find(|r| r.attempt == Some(st.rec.attempt()) && !r.released);
        if let Some(h) = holder
            && !h.why.is_empty()
            && let Value::Object(o) = &mut out
        {
            o.insert("why".into(), Value::Str(h.why.clone()));
        }
        // RG-253-4: the budget hold is derived, never stored; it is served even when
        // `ended_of` returns nothing (the item is not delegated, or no session holds the
        // attempt). The display order follows the after_run rows: stopped, quota, budget, runs.
        if hold_word.is_none() && budget_spent(st.rec.budget, &st.key, &st.repo, &seen.all, &reg) {
            hold_word = Some("budget".to_string());
        }
        // RG-254-22: while the item waits for a start (an owed launch, a queued continuation
        // or a pending push) and the gate answers no room, the hold reads machine with its
        // reason — derived at read time from the current facts, never stored, after the budget
        // and before the question; the word flickers with the load between ticks (da A7) and
        // unknown facts serve no hold.
        let mut hold_reason: Option<String> = None;
        if hold_word.is_none() {
            let waiting = waiting_for_start(&ctx.store, &reg, &seen.all, st).await?;
            let verdict = self.room_verdict(ctx, &seen.all, true).await?;
            if let Some((word, reason)) =
                anvil_agents::room::machine_hold(waiting, verdict.map_or(Ok(()), Err))
            {
                hold_word = Some(word.to_string());
                hold_reason = Some(reason.as_str().to_string());
            }
        } else if hold_word.as_deref() == Some("machine") {
            // the machine row of after_run: the reason is the gate's current answer
            hold_reason = self
                .room_verdict(ctx, &seen.all, true)
                .await?
                .map(|r| r.as_str().to_string());
        }
        if let Some(word) = hold_word
            && let Value::Object(o) = &mut out
        {
            o.insert("hold".into(), Value::Str(word));
        }
        if let Some(reason) = hold_reason
            && let Value::Object(o) = &mut out
        {
            o.insert("hold_reason".into(), Value::Str(reason));
        }
        if let Some(what) = differs {
            facts.patch_changed = Some(Since { since: None });
            facts.rebind = read;
            if let Value::Object(o) = &mut out {
                let mine = mine_of(&seen.all, &reg, st);
                let why = now.as_ref().and_then(|(_, r)| r.as_ref().err().cloned());
                let root = change_root(&seen.all, st);
                o.insert(
                    "change".into(),
                    change_value(root, st, what, read, why, &mine),
                );
            }
        }
        Ok(with_view(out, &view(&facts)))
    }

    /// `agents.chantier.budget {chantier, rev, tokens, project?}` (RG-253-3): writes the budget
    /// under the item lock, the record re-read, a stale `rev` refused `rev_stale`, in one apply
    /// with no history entry, no phase move, no decision item; a second call replaces the value.
    async fn budget<S: Store>(
        &self,
        chant: &str,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let Value::Object(o) = input else {
            unreachable!("input conforms to an object schema")
        };
        let Some(&Value::Int(tokens)) = o.get("tokens") else {
            unreachable!("tokens is required")
        };
        if tokens < 1 {
            return Err(to_error(Refusal::new(
                INPUT_INVALID,
                "tokens",
                "an integer of at least 1",
            )));
        }
        let project = s(input, "project");
        let rev = match o.get("rev") {
            Some(&Value::Int(r)) => r as u64,
            _ => 0,
        };
        let data = self.data()?;
        let _lock = lock(&data)?;
        let st = write_stored(ctx, chant, &project)
            .await?
            .ok_or_else(unknown_chantier)?;
        if rev != st.rec.rev() {
            let why = format!("the work item is at rev {} (you sent {rev})", st.rec.rev());
            let stale = Refusal::new(REV_STALE, "rev", why);
            return Err(stale_error(chant, &st, stale));
        }
        let mut next = st.rec.clone();
        next.budget = Some(tokens as u64);
        let w = record(CAT, &st.key, next.fields());
        ctx.store.apply(&w).await.map_err(map_apply)?;
        let mut out = object([("chantier", Value::Str(chant.into()))]);
        if let Value::Object(o) = &mut out {
            o.insert("budget".into(), Value::Int(tokens));
            o.insert("rev".into(), Value::Int(next.rev() as i64));
        }
        Ok(out)
    }

    /// `agents.chantier.cost {chantier, project?}` (RG-253-6), a read open to the same
    /// callers as `show`, dispatched beside it: the kept figures of the item's sessions,
    /// per session, per role and in total, with the `lacking` counts.
    async fn cost<S: Store>(
        &self,
        chant: &str,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        use anvil_agents::cost::{Row as CostRow, sum_of};
        let st = read_stored(ctx, chant, &s(input, "project"))
            .await?
            .ok_or_else(unknown_chantier)?;
        let reg = scope::Registry(ctx.projects);
        let all = recs(&ctx.store).await?;
        let mine = mine_of(&all, &reg, &st);
        let rows: Vec<CostRow> = mine
            .iter()
            .map(|r| CostRow {
                id: r.id.clone(),
                role: r.role.clone(),
                figures: r.figures,
            })
            .collect();
        // Per session.
        let sessions: Vec<Value> = rows
            .iter()
            .map(|r| {
                let f = &r.figures;
                let mut row = vec![
                    ("id".to_string(), Value::Str(r.id.clone())),
                    ("role".to_string(), Value::Str(r.role.clone())),
                ];
                if let Some(runs) = f.runs {
                    row.push(("runs".into(), Value::Int(runs as i64)));
                }
                if let (Some(input), Some(cached)) = (f.input, f.cached) {
                    row.push((
                        "input_not_cached".into(),
                        Value::Int(input.saturating_sub(cached) as i64),
                    ));
                }
                if let Some(cached) = f.cached {
                    row.push(("input_cached".into(), Value::Int(cached as i64)));
                }
                if let Some(output) = f.output {
                    row.push(("output".into(), Value::Int(output as i64)));
                }
                if let Some(cost) = f.cost_usd {
                    row.push(("cost_usd".into(), Value::Str(format!("{cost}"))));
                }
                if let Some(ran_ms) = f.ran_ms {
                    row.push(("ran_ms".into(), Value::Int(ran_ms as i64)));
                }
                Value::Object(row.into_iter().collect())
            })
            .collect();
        // Per role and in total.
        let group = |rows: &[CostRow]| -> Value {
            let s = sum_of(rows);
            let mut g = Vec::new();
            let opt_u64 =
                |k: &str, v: Option<u64>| v.map(|n| (k.to_string(), Value::Int(n as i64)));
            if let Some(v) = opt_u64("runs", s.runs) {
                g.push(v);
            }
            if let Some(v) = opt_u64("input_not_cached", s.input_not_cached) {
                g.push(v);
            }
            if let Some(v) = opt_u64("input_cached", s.input_cached) {
                g.push(v);
            }
            if let Some(v) = opt_u64("output", s.output) {
                g.push(v);
            }
            if let Some(c) = s.cost_usd {
                g.push(("cost_usd".into(), Value::Str(format!("{c}"))));
            }
            if let Some(v) = opt_u64("ran_ms", s.ran_ms) {
                g.push(v);
            }
            let l = &s.lacking;
            g.push((
                "lacking".into(),
                Value::Object(
                    [
                        ("runs", l.runs),
                        ("input_not_cached", l.input_not_cached),
                        ("input_cached", l.input_cached),
                        ("output", l.output),
                        ("cost_usd", l.cost_usd),
                        ("ran_ms", l.ran_ms),
                    ]
                    .into_iter()
                    .map(|(k, n)| (k.to_string(), Value::Int(n as i64)))
                    .collect(),
                ),
            ));
            Value::Object(g.into_iter().collect())
        };
        // Group by role.
        let mut by_role: std::collections::BTreeMap<String, Vec<CostRow>> =
            std::collections::BTreeMap::new();
        for r in &rows {
            by_role.entry(r.role.clone()).or_default().push(r.clone());
        }
        let roles: Vec<Value> = by_role
            .into_iter()
            .map(|(role, rs)| {
                let mut g = group(&rs);
                if let Value::Object(o) = &mut g {
                    o.insert("role".into(), Value::Str(role));
                }
                g
            })
            .collect();
        Ok(object([
            ("chantier", Value::Str(chant.into())),
            ("sessions", Value::List(sessions)),
            ("roles", Value::List(roles)),
            ("total", group(&rows)),
        ]))
    }

    /// `list`: one read of the records, the items and the limits for every row; the forge only as
    /// `pr_for` says, within `LIST_FORGE_BUDGET_MS` (RG-217-26, 29, 36).
    async fn list_chantiers<S: Store>(&self, ctx: &Context<'_, S>) -> Result<Output, ActionError> {
        let who = scope::caller_project(ctx).await?;
        let reg = scope::Registry(ctx.projects);
        let seen = self.seen(ctx).await?;
        let start = ctx.clock.now();
        let (mut out, mut loaded) = (Vec::new(), Vec::new());
        for row in scope::rows(&ctx.store, &reg, scope::Scope::of(&who), CAT).await? {
            let text = |v: &str| Value::Str(v.into());
            let stored = stored_from(&row.key, &row.state).ok().flatten();
            let mut fields = vec![
                ("chantier", text(&row.name)),
                ("project", text(&row.project)),
            ];
            let mut view_part = Vec::new();
            match &stored {
                Some(st) => {
                    let c = &st.rec;
                    // ponytail: documents read only for an old entry with no stored digest
                    let docs = match last_submitted(c).filter(|e| e.digest.is_empty()) {
                        Some(_) => latest_docs(ctx, &st.project, &row.name).await?,
                        None => Vec::new(),
                    };
                    let digest = digest_of(c, &docs_digest(&docs));
                    fields.extend([
                        ("current", text(&current_name(c))),
                        ("end", text(c.end.as_str())),
                        ("alert", text(c.alert.as_str())),
                        ("review", text(&c.review)),
                        ("rev", Value::Int(c.rev() as i64)),
                        ("attempt", Value::Int(i64::from(c.attempt()))),
                        ("digest", text(&digest)),
                        // RG-252-9: the delegation is served on every row.
                        ("delegated", Value::Bool(c.delegated())),
                    ]);
                    // ponytail: one forge read per live item with a review; a short-lived cache if polling cost shows
                    let within = ctx.clock.now().saturating_sub(start) < LIST_FORGE_BUDGET_MS;
                    let pr = self.pr_for(ctx, st, within).await;
                    let g = gather(st, &seen, &reg);
                    let mut facts = collect(&row.name, st, &g, pr, &digest, ctx.clock.now());
                    self.review_facts(ctx, st, &mut facts).await?;
                    // RG-252-9: the hold of an ended run, before the view is computed.
                    // RG-253-4: the budget hold is derived; the display order follows the
                    // after_run rows: stopped, quota, budget, runs.
                    let mut hold_word: Option<String> = None;
                    if let Some(ended) = self.ended_of(ctx, st, &seen.all, &seen.items).await? {
                        facts.after = Some(ended.after);
                        if let After::Hold(word) = ended.after {
                            hold_word = Some(word.to_string());
                        }
                    }
                    if hold_word.is_none()
                        && budget_spent(c.budget, &st.key, &st.repo, &seen.all, &reg)
                    {
                        hold_word = Some("budget".to_string());
                    }
                    // RG-254-22: the machine hold and its reason, derived at read time as in
                    // `shown` — after the budget and before the question, never stored.
                    let mut hold_reason: Option<String> = None;
                    if hold_word.is_none() {
                        let waiting = waiting_for_start(&ctx.store, &reg, &seen.all, st).await?;
                        let verdict = self.room_verdict(ctx, &seen.all, true).await?;
                        if let Some((word, reason)) =
                            anvil_agents::room::machine_hold(waiting, verdict.map_or(Ok(()), Err))
                        {
                            hold_word = Some(word.to_string());
                            hold_reason = Some(reason.as_str().to_string());
                        }
                    } else if hold_word.as_deref() == Some("machine") {
                        hold_reason = self
                            .room_verdict(ctx, &seen.all, true)
                            .await?
                            .map(|r| r.as_str().to_string());
                    }
                    if let Some(word) = hold_word {
                        fields.push(("hold", text(&word)));
                    }
                    if let Some(reason) = hold_reason {
                        fields.push(("hold_reason", text(&reason)));
                    }
                    view_part = view_fields(&view(&facts));
                    fields.extend(pr_of(&c.review).map(|n| ("pr", Value::Int(n as i64))));
                    fields.extend(g.refusal.map(|r| ("launch_refused", served_refusal(r))));
                }
                None => fields.extend([
                    ("current", text("unreadable")),
                    ("end", text("")),
                    ("alert", text("")),
                    ("review", text("")),
                    ("rev", Value::Int(0)),
                    ("attempt", Value::Int(0)),
                    ("digest", text("")),
                ]),
            }
            fields.extend(view_part);
            out.push(object(fields));
            loaded.extend(stored);
        }
        let unrouted = match who {
            None => self.unrouted(&reg, &seen.all, &loaded),
            Some(_) => None,
        };
        let listed = [("chantiers", Value::List(out))];
        let unrouted = unrouted.map(|l| ("unrouted", l));
        Ok(object(listed.into_iter().chain(unrouted)))
    }

    /// RG-217-15, 29: one forge read of `review` as the view's `PrState`. `NoReview` for an
    /// empty locator; `Unreadable` for a failed read; a review closed without merge reads `Open`
    /// (never merged). The one reader: `review_merged` derives from it.
    pub(super) async fn pr_state(&self, repo: &str, review: &str) -> PrState {
        if review.is_empty() {
            return PrState::NoReview;
        }
        match self.forge.read(repo, ForgeKind::Review, review).await {
            Ok(o) if o.state == ForgeState::Merged => PrState::Merged,
            Ok(_) => PrState::Open,
            Err(_) => PrState::Unreadable,
        }
    }

    /// `Some(merged)` of one read of `review`, `None` when there is none or it is unreadable.
    pub(super) async fn review_merged(&self, repo: &str, review: &str) -> Option<bool> {
        match self.pr_state(repo, review).await {
            PrState::Merged => Some(true),
            PrState::Open => Some(false),
            _ => None,
        }
    }

    pub(super) async fn chantier_action<S: Store>(
        &self,
        name: &str,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let c = s(input, "chantier");
        match name {
            SHOW => match read_stored(ctx, &c, &s(input, "project")).await? {
                Some(st) => self.shown(ctx, &c, &st).await,
                None => Ok(no_cycle(&c)),
            },
            BUDGET => self.budget(&c, input, ctx).await,
            COST => self.cost(&c, input, ctx).await,
            LIST => self.list_chantiers(ctx).await,
            SUBMIT => self.submit(&c, input, ctx).await,
            DECIDE => {
                let ask = Ask {
                    option: s(input, "option"),
                    note: s(input, "note"),
                    project: s(input, "project"),
                    digest: digest_in(input)?,
                    cycle: s(input, "cycle"),
                    size: s(input, "size"),
                    extend_cap: s(input, "extend_cap") == "true",
                    rev: rev_of(ctx, input)?,
                    cites: cites_of(input)?,
                };
                self.check_cited(ctx, &c, &ask.project, ask.rev, &ask.cites)
                    .await?;
                self.decide(&c, &ask, ctx).await
            }
            REOPEN => {
                let phase = s(input, "phase");
                let p = s(input, "project");
                let cites = cites_of(input)?;
                let rev = rev_of(ctx, input)?;
                self.check_cited(ctx, &c, &p, rev, &cites).await?;
                let ev = PilotEvent::Reopen {
                    phase: &phase,
                    note: "",
                    cites: &cites,
                    back: false,
                };
                let done = self
                    .pilot_event(ctx, &c, &p, rev_of(ctx, input)?, &ev)
                    .await?;
                let (next, repo) = match done {
                    Moved::Replay(out) => return Ok(out),
                    Moved::Done(next, repo) => (next, repo),
                };
                let mut out = moved(&c, &next);
                self.launch_next(ctx, &c, &repo, &next, &mut out).await;
                Ok(out)
            }
            AMEND => {
                let list = parse_specs(&strings(input, "phase")).map_err(to_error)?;
                let p = s(input, "project");
                let ev = PilotEvent::Amend { list: &list };
                match self
                    .pilot_event(ctx, &c, &p, rev_of(ctx, input)?, &ev)
                    .await?
                {
                    Moved::Replay(out) => Ok(out),
                    Moved::Done(next, repo) => {
                        let mut out = moved(&c, &next);
                        self.launch_next(ctx, &c, &repo, &next, &mut out).await;
                        Ok(out)
                    }
                }
            }
            REBIND => {
                let p = s(input, "project");
                let [head, base, target] = ["head", "base", "target"].map(|k| s(input, k));
                let rev = rev_of(ctx, input)?;
                let st = read_stored(ctx, &c, &p)
                    .await?
                    .ok_or_else(unknown_chantier)?;
                // read outside the lock: `apply` refuses a `rev` that moved since
                let pr = self.pr_now(&ctx.store, &st).await.and_then(|(_, r)| r.ok());
                self.seam("pr_read");
                let ev = PilotEvent::Rebind {
                    head: &head,
                    base: &base,
                    target: &target,
                    pr: pr.as_ref(),
                };
                match self.pilot_event(ctx, &c, &p, rev, &ev).await? {
                    Moved::Replay(out) => Ok(out),
                    Moved::Done(next, _) => Ok(moved(&c, &next)),
                }
            }
            CYCLE_SET => cycle_set(&s(input, "repo"), &strings(input, "phase"), ctx).await,
            _ => {
                let (locator, p) = (s(input, "locator"), s(input, "project"));
                self.review(&c, &locator, &p, rev_of(ctx, input), ctx).await
            }
        }
    }

    /// The pull request of `st`, read now, and the change it brings; `None` without a review or
    /// when the forge cannot be read.
    async fn pr_now<S: Store>(
        &self,
        view: &ModuleStore<'_, S>,
        st: &Stored,
    ) -> Option<(ForgeState, Result<PrChange, String>)> {
        let review = st.rec.review.as_str();
        if review.is_empty() {
            return None;
        }
        let o = self.forge.read(&st.repo, ForgeKind::Review, review).await;
        let o = o.ok()?;
        let old = validated_change(&st.rec);
        let all = recs(view).await.ok()?;
        let root = change_root(&all, st);
        Some((o.state, pr_in(root, review, &o, old)))
    }

    /// The one write path of a pilot event (RG-ST39-1.11, RG-208-6): under the lock, read, one
    /// `apply`, write the record, the decision item and the merge-go withdrawal in one batch.
    pub(super) async fn pilot_event<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        name: &str,
        project: &str,
        rev: u64,
        ev: &PilotEvent<'_>,
    ) -> Result<Moved, ActionError> {
        let data = self.data()?;
        let _lock = lock(&data)?;
        self.seam("locked");
        let st = write_stored(ctx, name, project)
            .await?
            .ok_or_else(unknown_chantier)?;
        let docs = latest_docs(ctx, &st.project, name).await?;
        let lazy = digest_of(&st.rec, &docs_digest(&docs));
        match pilot_apply(name, &st, ev, rev, &lazy, ctx.clock.now())? {
            Applied::Replay { at } => Ok(Moved::Replay(replayed(name, &st.rec, at))),
            Applied::Step(step) => {
                self.write_step(ctx, name, &data, &st, &step).await?;
                Ok(Moved::Done(step.next, st.repo))
            }
        }
    }

    /// `pilot_event` for a closure (the tests' way to run one rule under the lock).
    #[cfg(test)]
    async fn transition<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        name: &str,
        project: &str,
        run: impl FnOnce(&Chantier, u64) -> Result<Step, Refusal>,
    ) -> Result<Chantier, ActionError> {
        let data = self.data()?;
        let _lock = lock(&data)?;
        self.seam("locked");
        let st = write_stored(ctx, name, project)
            .await?
            .ok_or_else(unknown_chantier)?;
        let step = run(&st.rec, ctx.clock.now()).map_err(to_error)?;
        self.write_step(ctx, name, &data, &st, &step).await?;
        Ok(step.next)
    }

    /// `transition` of `decide`, with the push of the note in the same batch (ST-52 RG-ST52-9).
    /// Validating `sheet` is the pilot's confirmation of the cycle, bound to the sheet digest
    /// (RG-76-2); `resume` on an `in_progress` phase needs every session ended (RG-76-6).
    async fn decide<S: Store>(
        &self,
        name: &str,
        ask: &Ask,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let (mut out, next, repo) = self.decide_write(name, ask, ctx).await?;
        self.seam("decided");
        let replay =
            matches!(&out, Value::Object(o) if o.get("already") == Some(&Value::Bool(true)));
        if !replay {
            self.launch_next(ctx, name, &repo, &next, &mut out).await;
        } else if let Value::Object(o) = &mut out {
            // a replay queues no note
            o.extend(["push", "sent_to"].map(|k| (k.to_string(), Value::Str(String::new()))));
        }
        Ok(out)
    }

    /// The machine's launch after a pilot decision, outside the lock the decision took (a launch
    /// takes it again). Its refusal never undoes the decision: the phase stays `in_progress`,
    /// the id and message are returned as `launch_refused`, `launch_refused_message` and the pilot can launch by hand (RG-76-3).
    async fn launch_next<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        name: &str,
        repo: &str,
        next: &Chantier,
        out: &mut Output,
    ) {
        let story = story_of(name).map(|(id, _)| id);
        let (mut started, mut refused, mut why) = (String::new(), String::new(), String::new());
        if let Some(l) = next_launch(next, name, story.as_deref()) {
            let run = self.launch_machine(
                name,
                repo,
                &l.role,
                &l.base,
                &l.message,
                Some(l.attempt),
                ctx,
                None,
            );
            match run.await {
                Ok(o) => started = input_text(&o, "session").unwrap_or_default().to_string(),
                // superseded or the attempt already launched: nothing to do (RG-208-20);
                // the old-shape refusal (RG-208-48) is shown
                Err(e)
                    if e.id() == PHASE_CHANGED
                        || (e.id() == LAUNCH_EXISTS && e.message().ends_with(HAS_SESSION)) => {}
                Err(e) => {
                    let own_lost = e.id() == SESSION_LOST
                        && matches!(
                            self.lost_by_launch(ctx, name, repo, l.attempt).await,
                            Ok(Some(_))
                        );
                    if !own_lost {
                        let _ = self.store_refusal(ctx, name, repo, l.attempt, &e).await;
                    }
                    (refused, why) = (e.id().to_string(), e.message().to_string());
                }
            }
        }
        if let Value::Object(o) = out {
            o.insert("launched".into(), Value::Str(started));
            o.insert("launch_refused".into(), Value::Str(refused));
            o.insert("launch_refused_message".into(), Value::Str(why));
        }
    }

    /// RG-216-6: stores `e` as the `launch_refused_*` fields of `name` for `attempt`, under the
    /// lock with the record re-read (M-3); `tries` counts on from the stored refusal. No history
    /// entry, `rev` unchanged. A hand launch never calls it. RG-253-5: `budget_spent` is never
    /// stored, so nothing accumulates against the item while the budget is spent. RG-253-8
    /// (da A2): `provider_not_allowed` is never stored either, so the owed launch goes once the
    /// provider is allowed again; the id reads `Terminal` in the reconciliation's table.
    pub(super) async fn store_refusal<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        name: &str,
        repo: &str,
        attempt: u32,
        e: &ActionError,
    ) -> Result<(), ActionError> {
        if matches!(
            e.id(),
            BUDGET_SPENT
                | LAUNCH_EXISTS
                | PHASE_CHANGED
                | PHASE_WAITING
                | CHANTIER_ENDED
                | PROVIDER_NOT_ALLOWED
                // RG-254-21: `machine_full` is never stored against the item — the condition is
                // transient, the next tick retries the launch by itself once there is room
                | anvil_agents::room::MACHINE_FULL
        ) {
            return Ok(());
        }
        let _lock = lock(&self.data()?)?;
        let reg = scope::Registry(ctx.projects);
        let Some(st) = load_of(&ctx.store, &reg, repo, name).await? else {
            return Ok(());
        };
        if st.rec.attempt() != attempt {
            return Ok(());
        }
        let cause = e.data().and_then(|d| input_text(d, "cause")).unwrap_or("");
        let now = ctx.clock.now();
        let after = e.data().and_then(|d| input_text(d, "after")).unwrap_or("");
        let r = StoredRefusal::next(
            st.launch_refused.as_ref(),
            e.id(),
            e.message(),
            attempt,
            now,
            cause,
        )
        .with_after(after);
        let fields = vec![
            ("launch_refused_id", r.id),
            ("launch_refused_message", r.message),
            ("launch_refused_at", r.at.to_string()),
            ("launch_refused_attempt", r.attempt.to_string()),
            ("launch_refused_tries", r.tries.to_string()),
            (
                "launch_refused_not_before",
                r.not_before.map_or(String::new(), |n| n.to_string()),
            ),
            ("launch_refused_cause", r.cause),
            ("launch_refused_after", r.after),
        ];
        let w = record(CAT, &st.key, fields);
        ctx.store.apply(&w).await.map_err(map_apply)?;
        Ok(())
    }

    async fn decide_write<S: Store>(
        &self,
        name: &str,
        ask: &Ask,
        ctx: &Context<'_, S>,
    ) -> Result<(Output, Chantier, String), ActionError> {
        let data = self.data()?;
        let _lock = lock(&data)?;
        self.seam("locked");
        let st = write_stored(ctx, name, &ask.project)
            .await?
            .ok_or_else(unknown_chantier)?;
        let reg = scope::Registry(ctx.projects);
        let of = |r: &Rec| scope::works_for(&reg, r, &st.key, &st.repo);
        let now = ctx.clock.now();
        let sessions = recs_now(&ctx.store, &data, now).await?;
        let own: Vec<&Rec> = sessions.iter().map(|(r, _)| r).filter(|r| of(r)).collect();
        // a validate is keyed by what the pilot sent, and a replay is looked up first (RG-208-6, 9)
        let sent = format!("{}\n{}\n{}", ask.digest, ask.cycle, ask.size);
        if ask.option == "validate" {
            let key = format!("{}:validate:{}", ask.rev, hex(&Sha256::digest(&sent)));
            if let Some(at) = st.rec.event_at(&key) {
                return Ok((replayed(name, &st.rec, at), st.rec, st.repo));
            }
        }
        let on_sheet = st.rec.current().is_some_and(|i| {
            let p = &st.rec.phases[i];
            p.name == "sheet" && p.state == Phase::ToValidate
        }) && ask.option == "validate";
        let moves_on = ask.option == "resume" || ask.option.starts_with("back-");
        if ask.extend_cap && !moves_on {
            let why = "extend_cap goes with resume or back-<phase> only";
            return Err(to_error(Refusal::new(PHASE_INVALID, "extend_cap", why)));
        }
        let mut extra = Vec::new();
        let bare_note = ask.option == "validate" && !ask.note.is_empty();
        if bare_note {
            let why = "a note goes with resume or back-<phase> only";
            return Err(to_error(Refusal::new(PHASE_INVALID, "note", why)));
        }
        let docs;
        let mut confirm = None;
        let mut wanted = ask.digest.clone();
        if on_sheet {
            if story_of(name).is_none() {
                let why = "no story sheet for this work item: amend the cycle";
                return Err(to_error(Refusal::new(PHASE_INVALID, "chantier", why)));
            }
            let size = parse_size(&ask.size)?;
            let light = match ask.cycle.as_str() {
                "" | "full" => false,
                "light" => true,
                _ => {
                    return Err(to_error(Refusal::new(
                        PHASE_INVALID,
                        "cycle",
                        "full or light",
                    )));
                }
            };
            let seen = sheet_view(name, &st, &latest_docs(ctx, &st.project, name).await?, size);
            docs = seen.docs.clone();
            let shown = digest_of(&st.rec, &docs);
            // the sheet's own digest or the submission's; a stale one is refused after rev_stale
            let fresh =
                !seen.digest.is_empty() && (ask.digest == seen.digest || ask.digest == shown);
            wanted = if fresh { shown } else { "stale".into() };
            let (proposed_light, reasons) = seen.proposal.clone().unwrap_or((false, Vec::new()));
            let lightened = light && !proposed_light;
            let why = if lightened {
                reasons.join(",")
            } else {
                String::new()
            };
            let mut fields = vec![("lightened", why)];
            if !ask.size.is_empty() {
                fields.push(("size", ask.size.clone())); // read by the forecast (ST-86)
            }
            extra = record(CAT, &st.key, fields);
            confirm = Some(Confirm { light, lightened });
        } else {
            let other = [&ask.cycle, &ask.size].iter().any(|v| !v.is_empty());
            let bad_digest = !ask.digest.is_empty() && ask.option != "validate";
            if other || bad_digest {
                let why = "a digest, cycle or size goes with validate (cycle and size: of the sheet) only";
                return Err(to_error(Refusal::new(PHASE_INVALID, "cycle", why)));
            }
            docs = docs_digest(&latest_docs(ctx, &st.project, name).await?);
        }
        let shown = digest_of(&st.rec, &docs);
        let ev = match ask.option.as_str() {
            "validate" => PilotEvent::Validate {
                digest: &wanted,
                confirm: confirm.as_ref(),
            },
            "resume" => PilotEvent::Resume {
                note: &ask.note,
                cites: &ask.cites,
                held: held_of(&own, st.rec.attempt()),
            },
            o => match o.strip_prefix("back-") {
                Some(phase) => PilotEvent::Reopen {
                    phase,
                    note: &ask.note,
                    cites: &ask.cites,
                    back: true,
                },
                None => {
                    let why = format!("unknown option {o}");
                    return Err(to_error(Refusal::new(
                        PHASE_TRANSITION_REFUSED,
                        "phase",
                        why,
                    )));
                }
            },
        };
        let text = if ask.option == "validate" {
            sent
        } else if ask.extend_cap {
            format!("{}\nextend_cap", ev.canonical())
        } else {
            ev.canonical()
        };
        let step = match pilot_apply_text(name, &st, &ev, ask.rev, &shown, now, &text)? {
            Applied::Step(step) => step,
            Applied::Replay { at } => {
                return Ok((replayed(name, &st.rec, at), st.rec, st.repo));
            }
        };
        if ask.extend_cap {
            let spent = |p: &str| {
                sessions
                    .iter()
                    .filter(|(r, _)| of(r) && r.phase == p)
                    .count()
            };
            if current_name(&step.next) == "da" {
                let n = spent("da").to_string();
                extra.extend(record(CAT, &st.key, vec![("cap_da", n)]));
            }
        }
        let was_capped = st.rec.alert == Alert::CapReached && current_name(&st.rec) == "code";
        if was_capped && moves_on {
            let passes = passes_of(sessions.iter().filter(|(r, _)| of(r)).map(|(r, s)| (r, *s)));
            let n = failed_passes_of(&step.next.history, &passes).to_string();
            extra.extend(record(CAT, &st.key, vec![("failed_base", n)]));
        }
        let mut sent = self
            .note_push(ctx, name, &st, &ask.project, &step.next, now)
            .await?;
        sent.writes.extend(extra);
        self.write_step_with(ctx, name, &data, &st, &step, sent.writes)
            .await?;
        let mut out = moved(name, &step.next);
        if let Value::Object(o) = &mut out {
            o.insert("push".into(), Value::Str(sent.push));
            o.insert("sent_to".into(), Value::Str(sent.to.into()));
        }
        Ok((out, step.next, st.repo))
    }

    /// The push of a note (ST-52 RG-ST52-9): to the orchestrator of `project` when it has a live
    /// one, else to the live session of this work item that handed the phase over, else nothing
    /// (the note stays in the history). The launcher must be able to push.
    async fn note_push<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        name: &str,
        st: &Stored,
        project: &str,
        after: &Chantier,
        now: u64,
    ) -> Result<Sent, ActionError> {
        let before = &st.rec;
        let reg = scope::Registry(ctx.projects);
        let none = Sent::default();
        let Some(e) = after
            .history
            .last()
            .filter(|e| matches!(e.kind.as_str(), "resumed" | "reopened") && !e.note.is_empty())
        else {
            return Ok(none);
        };
        if !self.can_push() {
            return Ok(none);
        }
        let all = recs(&ctx.store).await?;
        let submitter = before.submitter(&e.phase).and_then(|who| {
            all.iter().find(|r| {
                r.id == who && scope::works_for(&reg, r, &st.key, &st.repo) && !r.released
            })
        });
        let (rec, to) = match of_project(&all, project) {
            Some(o) => (o, "orchestrator"),
            None => match submitter {
                Some(s) => (s, "submitter"),
                None => return Ok(none),
            },
        };
        let key = push_key(&st.key, "changes", &now.to_string());
        let said = format!(
            "changes requested on the {} phase of {name}: {}",
            e.phase, e.note
        );
        let body = push_text(&PushKind::Pilot { text: &said }, &key);
        let writes = new_push(&key, &rec.id, "pilot", "pilot", &body, "pending", now);
        Ok(Sent {
            writes,
            push: key,
            to,
        })
    }

    pub(super) async fn write_step<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        name: &str,
        data: &Path,
        st: &Stored,
        step: &Step,
    ) -> Result<(), ActionError> {
        self.write_step_with(ctx, name, data, st, step, Vec::new())
            .await
    }

    async fn write_step_with<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        name: &str,
        data: &Path,
        st: &Stored,
        step: &Step,
        extra: Vec<(String, String, Change)>,
    ) -> Result<(), ActionError> {
        let (items, _) = ctx.store.items().await.map_err(map_store)?;
        let mut ops = close_item(&items, &st.decision);
        let mut decision = String::new();
        if let Some(d) = &step.open {
            decision = d.item_id(&st.key);
            ops.push(ItemOp::Create {
                id: Some(decision.clone()),
                kind: ItemType::PendingDecision,
                title: format!("{name}: phase {} is ready to validate", d.phase),
                recipient: Recipient::Pilot,
                origin_object: None,
                parent: None,
                due: None,
                on_behalf_of_user: false,
                options: d.options.clone(),
            });
        }
        let fields = with_project(vec![("decision", decision)], &st.project);
        let mut own = writes(&st.key, &step.next, fields);
        own.extend(extra);
        if !step.next.all_validated() {
            own.extend(self.withdraw(ctx, data, &st.key, &items).await?);
        }
        pilot::write(ctx, &own, &ops).await
    }

    /// RG-ST39-1.9: the `authorized` mark of the active, not-executing merge gestures tied to
    /// `name` is cleared.
    async fn withdraw<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        data: &Path,
        key: &str,
        items: &[Item],
    ) -> Result<Vec<(String, String, Change)>, ActionError> {
        let sessions = recs(&ctx.store).await?;
        let reg = scope::Registry(ctx.projects);
        let mut out = Vec::new();
        for (gid, st) in ctx.store.records("gesture").await.map_err(map_store)? {
            let active = items
                .iter()
                .any(|i| i.id == gid && i.stored == StoredStatus::Active);
            let ext = Extension::read(|k| st.text(k));
            let held = st.text("authorized").is_some_and(|a| !a.is_empty());
            let mine = tied(data, &ext, &sessions, &reg).iter().any(|t| t.is(key));
            if active && held && !ext.executing && ext.scope == "merge" && mine {
                out.extend(pilot::fields(&gid, vec![("authorized", String::new())]));
            }
        }
        Ok(out)
    }

    /// RG-ST39-1.5: the proven session of the work item, in a role of the current phase.
    async fn submit<S: Store>(
        &self,
        name: &str,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let by = caller(&ctx.store, ctx.principal.session()).await?;
        let Some(by) = by.filter(|b| b.chantier == name) else {
            let why = "only a session of this work item hands a phase over";
            return Err(to_error(Refusal::new(
                PHASE_TRANSITION_REFUSED,
                "caller",
                why,
            )));
        };
        // RG-252-2: the verdict and the note the session says about the phase.
        self.submit_said_by(&by, name, &s(input, "verdict"), &s(input, "note"), ctx)
            .await
    }

    /// `submit_by` without a verdict (the tests' way to hand a phase over).
    #[cfg(test)]
    async fn submit_by<S: Store>(
        &self,
        by: &Rec,
        name: &str,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        self.submit_said_by(by, name, "", "", ctx).await
    }

    /// `submit` of the proven session `by` (RG-208-21): step 1 fences and prechecks outside the
    /// lock; step 2, under it, re-checks and writes the entry and the closing push in one batch.
    async fn submit_said_by<S: Store>(
        &self,
        by: &Rec,
        name: &str,
        verdict: &str,
        note: &str,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let before = write_stored(ctx, name, "")
            .await?
            .ok_or_else(unknown_chantier)?;
        let by = &self.adopt_if_lost(ctx, by).await?;
        session_fence(&before, by)?;
        let rev0 = before.rec.rev();
        let phase = current_name(&before.rec);
        // One read of the documents feeds the prechecks and the digest (ST-197 RG-197-20).
        let docs = latest_docs(ctx, &before.project, name).await?;
        // RG-252-5: a contest (`code` with `back-skeleton`) skips the code prechecks and the
        // clean copy check; the domain stores no commit on the entry.
        let contest = phase == "code" && verdict == "back-skeleton";
        // RG-253-15: a contest stores no commit on the entry; the head of the session's copy
        // is read best-effort and kept on the session record, the fallback of the next range.
        let contest_head = if contest {
            self.repo
                .head(&by.copy)
                .await
                .ok()
                .filter(|h| !h.is_empty())
        } else {
            None
        };
        let (
            head,
            Checked {
                warnings,
                lock: sealed,
                zone,
            },
        ) = if contest {
            (String::new(), Checked::default())
        } else {
            self.check_submit(by, name, &before, &phase, &docs, verdict, ctx)
                .await?
        };
        let digest = digest_text(&head, &docs_digest(&docs));
        let change = if head.is_empty() {
            None
        } else {
            let read = self.change_of(&before, &by.copy, &head).await;
            let why = |e| format!("the change identity cannot be read: {e}");
            Some(read.map_err(|e| precheck_failed(why(e)))?)
        };
        self.seam("prechecked");
        let data = self.data()?;
        let ready = submit::Ready {
            phase: &phase,
            story: story_of(name).is_some(),
            docs: docs.into_iter().map(|r| r.doc).collect(),
            submission: Submission {
                expected_rev: rev0,
                head: &head,
                digest: &digest,
                warnings: &warnings,
                change: change.as_ref(),
            },
            said: Said { verdict, note },
            clock: ctx.clock,
        };
        let step = submit::submit_by(
            ready,
            || lock(&data),
            async || {
                let st = write_stored(ctx, name, "")
                    .await?
                    .ok_or_else(unknown_chantier)?;
                let by = fence_under_lock(ctx, &st, by).await?;
                Ok((st, by))
            },
            |(st, by): &(Stored, Rec)| submit::Current {
                item: &st.rec,
                project: &st.project,
                has_copy: !by.copy.is_empty(),
                by: Submitter {
                    role: &by.role,
                    id: &by.id,
                    attempt: by.attempt,
                    released: by.released,
                },
            },
            async |project: &str| task_states(ctx, project, name).await,
            async |project: &str| {
                Ok(latest_docs(ctx, project, name)
                    .await?
                    .into_iter()
                    .map(|r| r.doc)
                    .collect())
            },
            async |pair: &(Stored, Rec), step: &Step, now: u64| {
                let (st, by) = pair;
                // RG-252-12: a Vibe session ends by itself after a hand-over: no closing push.
                let mut extra = Vec::new();
                if by.tool != Provider::Vibe.as_str() {
                    let key = push_key(&st.key, "handover", &step.next.rev().to_string());
                    let body = push_text(&PushKind::Handover, &key);
                    extra = new_push(&key, &by.id, "system", "handover", &body, "pending", now);
                }
                // Lock and zone go in the entry's batch (ST-197 RG-197-23, RG-197-26).
                let story = |category: &str, field: &str, value: String| {
                    let fields = vec![
                        (field, value),
                        ("story", name.to_string()),
                        ("project", st.project.clone()),
                    ];
                    record(category, &key::scoped(&st.project, name), fields)
                };
                if let Some(l) = &sealed {
                    extra.extend(story("story_lock", "lock", lock_json(l)));
                }
                if let Some(z) = zone {
                    extra.extend(story("story_plan", "zone", z.to_string()));
                }
                self.write_step_with(ctx, name, &data, st, step, extra)
                    .await
            },
        )
        .await?;
        // RG-253-15: the contested hand-over's head is kept on the session record.
        if let Some(h) = contest_head {
            let w = record(super::session::CAT, &by.id, vec![("head", h)]);
            ctx.store.apply(&w).await.map_err(map_apply)?;
        }
        // RG-252-13: the seam right after the submit's write, before the output is returned.
        self.seam("submitted");
        let next = step.next;
        let state = next
            .phases
            .iter()
            .find(|p| p.name == phase)
            .map_or("", |p| p.state.as_str());
        Ok(object([
            ("chantier", Value::Str(name.into())),
            ("phase", Value::Str(phase)),
            ("state", Value::Str(state.into())),
            ("warnings", list_of(&warnings)),
        ]))
    }

    /// The change `head` brings to the target of the work item's pull request, read from the
    /// forge now, or to the default branch without one (T-a).
    async fn change_of(&self, st: &Stored, copy: &str, head: &str) -> Result<AChange, String> {
        let copy = Path::new(copy);
        if st.rec.review.is_empty() {
            return submitted_change(copy, head, None);
        }
        let pr = st.rec.review.as_str();
        let read = self.forge.read(&st.repo, ForgeKind::Review, pr).await;
        let read = read.map_err(|_| "the pull request cannot be read")?;
        let branch = read.base.ok_or("the target branch is unknown")?;
        submitted_change(copy, head, Some((pr, &branch)))
    }

    #[allow(clippy::too_many_arguments)] // ponytail: group the submit inputs into a struct at the next change to check_submit
    async fn check_submit<S: Store>(
        &self,
        by: &Rec,
        name: &str,
        st: &Stored,
        phase: &str,
        docs: &[Revision],
        verdict: &str,
        ctx: &Context<'_, S>,
    ) -> Result<(String, Checked<anvil_ctdd::lock::Lock>), ActionError> {
        let story = story_of(name);
        submit::require_document(
            &st.rec,
            story.is_some(),
            phase,
            docs.iter().map(|r| (r.doc.kind, r.at)),
        )?;
        if by.copy.is_empty() {
            return Ok((String::new(), Checked::default()));
        }
        let head = self
            .repo
            .head(&by.copy)
            .await
            .map_err(|_| precheck_failed("the copy's head cannot be read".into()))?;
        let (Some((story, num)), "sheet" | "skeleton" | "code") = (story, phase) else {
            return Ok((head, Checked::default()));
        };
        let copy = Path::new(&by.copy);
        let sheet = sheet_of(docs).unwrap_or_default();
        let root = Path::new(&st.repo);
        let on_base = checkout::default_base(root)
            .and_then(|b| checkout::zone_files(root, &b).ok())
            .and_then(|f| zones::parse(&f).ok());
        let own = if phase == "sheet" {
            let path = format!(".ctdd/stories/{story}/zones.toml");
            checkout::blob_at(copy, &head, &path)
                .ok()
                .flatten()
                .and_then(|t| zones::parse(&[("zones.toml", t)]).ok())
        } else {
            None
        };
        // RG-252-6: a skeleton or code submit refuses a copy with uncommitted or untracked
        // files, ignored files excepted.
        let dirty = if phase == "sheet" {
            Vec::new()
        } else {
            dirty_paths(copy)?
        };
        if !dirty.is_empty() {
            let why = format!(
                "{}: uncommitted or untracked files: {}; commit them, or take a scratch file away with `git add <path>` then `git rm -f <path>`",
                by.copy,
                dirty.join(", ")
            );
            return Err(ActionError::refusal(COPY_NOT_CLEAN, why));
        }
        // ST-254 RG-254-3 (T-5 option a): the sealed run of a hand-over takes a turn — the
        // caller holds the lowest free lane in process for the whole run, and run_sealed
        // marks its cargo, so a nested cargo takes no second turn. The facts of the lane
        // (the data dir, the lanes of the pilot setting) are read here, before the checks.
        let lane_data = self.data()?;
        let lane_lanes = sealed_lane_lanes(ctx).await?;
        let checked = submit::check_submit(
            submit::Check {
                item: &st.rec,
                phase,
                story: &story,
                num: &num,
                sheet,
                lightened: !st.lightened.is_empty(),
                asks_pilot: verdict == "pilot",
                has_zone: &|path| {
                    on_base
                        .iter()
                        .chain(own.iter())
                        .any(|z| zones::covered_zone(path, z).is_some())
                },
                is_full: &|path| {
                    on_base
                        .as_ref()
                        .is_none_or(|z| zones::zone_of(path, z) == zones::Zone::Full)
                },
                sheet_zone: &|files| own.as_ref().map_or("", |z| strongest_zone(files, z)),
            },
            || added_lines(copy, &by.base, &head),
            || law_findings(copy, &head, &by.base, sheet, &num),
            |cited| {
                // ST-254 RG-254-3: the lane is held in process while the sealed tests run.
                let _lane =
                    crate::modules::turn::hold_lane(&lane_data, lane_lanes, &mut std::io::stderr())
                        .map_err(|why| {
                            vec![Finding {
                                rule: Kind::NotRun.name(),
                                file: why,
                                line: 0,
                            }]
                        })?;
                seal_skeleton(copy, &head, cited, &run_sealed).map_err(violation_findings)
            },
            async || task_states(ctx, &st.project, name).await,
            |base, cited, named| {
                let lock = seal_at(copy, base, cited)?;
                code_violations(copy, &story, &lock, (&by.base, &head), named)
                    .map(violation_findings)
            },
        )
        .await?;
        // RG-252-6: under a delegation a skeleton that seals no test is refused.
        if phase == "skeleton"
            && st.rec.delegated()
            && checked.lock.as_ref().is_some_and(|l| l.tests.is_empty())
        {
            let cited = cited_of(sheet, &num);
            let rules = cited
                .iter()
                .take(20)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ");
            let first = cited.first().cloned().unwrap_or_default();
            let why = format!(
                "{name}: the skeleton seals no test of the cited rules ({rules}): tag each test with its rule, `// CTDD: {first}`, on the line right above `#[test]`, not inside the function"
            );
            return Err(ActionError::refusal(NOTHING_SEALED, why));
        }
        // RG-252-6: after the lock check, the sealed tests run in the copy and each must pass.
        if phase == "code" {
            let cited = cited_of(sheet, &num);
            if !cited.is_empty()
                && let Some(skel) = st.rec.handed_over("skeleton")
            {
                let lock = seal_at(copy, skel, &cited).map_err(precheck_failed)?;
                // ST-254 RG-254-3: the lane is held in process for the whole sealed run.
                let _lane =
                    crate::modules::turn::hold_lane(&lane_data, lane_lanes, &mut std::io::stderr())
                        .map_err(precheck_failed)?;
                // a sealed test that cannot run here is `not_run`: it refuses the hand-over
                let runs = run_sealed_detail(copy, &lock.tests);
                let results: Vec<RunResult> = runs.iter().map(|(r, _)| r.clone()).collect();
                let bad = anvil_ctdd::lock::check_green(&lock, &results);
                if !bad.is_empty() {
                    let what: Vec<_> = bad.iter().map(|v| v.subject.as_str()).collect();
                    let why = format!("sealed tests not green: {}", what.join(", "));
                    let kind = bad[0].kind;
                    // RG-253-14: `not_compiling` and `not_run` carry cargo's first error line
                    // of the first failing test, bounded; `test_not_green` keeps today's
                    // message, the failing test names say why.
                    let line = runs
                        .iter()
                        .find(|(r, _)| r.test == bad[0].subject)
                        .and_then(|(_, l)| l.clone());
                    let why = match (kind, line) {
                        (Kind::NotCompiling | Kind::NotRun, Some(line)) => {
                            format!("{why} ({line})")
                        }
                        _ => why,
                    };
                    // RG-253-11: the refusal id is kept on the session record, so the class
                    // `red` stays readable after the run ends.
                    if matches!(kind, Kind::NotCompiling | Kind::NotRun | Kind::NotGreen) {
                        let w = record(
                            super::session::CAT,
                            &by.id,
                            vec![("hand_over_refused", kind.name().to_string())],
                        );
                        ctx.store.apply(&w).await.map_err(map_apply)?;
                    }
                    return Err(ActionError::refusal(kind.name(), why));
                }
            }
        }
        Ok((head, checked))
    }

    /// RG-ST39-2.3: a session sets the main review once, the pilot may change it (with `rev`,
    /// as an entry of the history, RG-208-6).
    async fn review<S: Store>(
        &self,
        name: &str,
        locator: &str,
        project: &str,
        rev: Result<u64, ActionError>,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let ok = !locator.is_empty()
            && locator.chars().count() <= LOCATOR_MAX
            && !locator.chars().any(char::is_control);
        if !ok {
            let why = "1 to 200 characters, no control character";
            return Err(to_error(Refusal::new(PHASE_INVALID, "locator", why)));
        }
        let locator = &*as_locator(locator);
        let by = caller(&ctx.store, ctx.principal.session()).await?;
        let data = self.data()?;
        let _lock = lock(&data)?;
        let st = write_stored(ctx, name, project)
            .await?
            .ok_or_else(unknown_chantier)?;
        let reply = |review: &str, rev: u64| {
            object([
                ("chantier", Value::Str(name.into())),
                ("review", Value::Str(review.into())),
                ("rev", Value::Int(rev as i64)),
            ])
        };
        if let Some(b) = &by {
            session_fence(&st, b)?;
            let moved = !st.rec.review.is_empty() && as_locator(&st.rec.review) != locator;
            if b.chantier != name || moved {
                let why = "a session gives the review of its own work item once";
                return Err(to_error(Refusal::new(REVIEW_SET, "locator", why)));
            }
            let w = record(CAT, &st.key, vec![("review", locator.to_string())]);
            ctx.store.apply(&w).await.map_err(map_apply)?;
            return Ok(reply(locator, st.rec.rev()));
        }
        // read after the item and the session branch: both surfaces answer an unknown item alike
        let rev = rev?;
        let key = format!("{rev}:review:{}", hex(&Sha256::digest(locator)));
        if let Some(at) = st.rec.event_at(&key) {
            return Ok(reply(locator, at)); // the key hashes the locator: it is the keyed one
        }
        st.rec.live().map_err(to_error)?;
        if rev != st.rec.rev() {
            let why = format!("the work item is at rev {} (you sent {rev})", st.rec.rev());
            let stale = Refusal::new(REV_STALE, "rev", why);
            return Err(stale_error(name, &st, stale));
        }
        let mut next = st.rec.clone();
        next.review = locator.to_string();
        next.history.push(Entry {
            at: ctx.clock.now(),
            kind: "reviewed".into(),
            by: "pilot".into(),
            actor: Actor::Pilot,
            event: key,
            attempt: next.attempt(),
            ..Entry::default()
        });
        let w = record(CAT, &st.key, next.fields());
        ctx.store.apply(&w).await.map_err(map_apply)?;
        Ok(reply(locator, next.rev()))
    }

    /// RG-ST39-1.1, 1.4, under the launch lock and before the cap: the stored phases allow
    /// `role`, the key (work item, phase, round) has no session yet (RG-76-6), the caps hold.
    /// Returns the writes that create the record when this launch is the first (nothing
    /// is written until the launch's own record is, so a refusal leaves nothing), and the key.
    pub(super) async fn launch_gate<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        name: &str,
        repo: &str,
        role: &str,
        expected: Option<u32>,
    ) -> Result<Gate, ActionError> {
        let reg = scope::Registry(ctx.projects);
        let project = scope::project_of_repo(&reg, repo)?;
        scope::adopt_now(ctx).await?;
        let key = key::scoped(&project, name);
        if let Some(st) = load(&ctx.store, &key).await? {
            let attempt = st.rec.attempt();
            if expected.is_some_and(|n| n != attempt) {
                let why = format!(
                    "attempt {attempt} of {name} is current, not {}",
                    expected.unwrap_or_default()
                );
                return Err(to_error(Refusal::new(PHASE_CHANGED, "attempt", why)));
            }
            st.rec.launch_allowed(role).map_err(to_error)?;
            let i = st.rec.current().unwrap_or_default();
            let (phase, round) = (st.rec.phases[i].name.clone(), st.rec.phases[i].round + 1);
            let now = ctx.clock.now();
            let all = recs_now(&ctx.store, &self.data()?, now).await?;
            let mine = || {
                all.iter()
                    .filter(|(r, _)| scope::works_for(&reg, r, &key, repo))
                    .map(|(r, s)| (r, *s))
            };
            // RG-208-48: a live session of an old record holds no attempt; end it first
            if mine().any(|(r, s)| r.attempt.is_none() && !r.released && s.live()) {
                let why = format!("a session of {name} predates the attempt count: end it first");
                return Err(ActionError::refusal(LAUNCH_EXISTS, why));
            }
            // One session per attempt: a session of the current attempt holds it, ended or not.
            if mine().any(|(r, _)| r.attempt == Some(attempt)) {
                let why = format!("attempt {attempt} of {name}{HAS_SESSION}");
                return Err(ActionError::refusal(LAUNCH_EXISTS, why));
            }
            if let Some((r, _)) = mine().find(|(r, _)| r.lifecycle() == Lifecycle::Lost) {
                let why = format!("{} may still be running: declare it ended first", r.id);
                return Err(ActionError::refusal(SESSION_LOST, why));
            }
            let launched = |p: &str| mine().filter(|(r, _)| r.phase == p).count();
            if phase == "da" && launched("da").saturating_sub(st.cap_da) >= 3 {
                raise_cap(ctx, &key, &st.rec, &project).await?;
                let why =
                    format!("{phase} of {name}: the launch cap is reached, the pilot decides");
                return Err(to_error(Refusal::new(CYCLE_CAP_REACHED, "phase", why)));
            }
            let failed = failed_passes_of(&st.rec.history, &passes_of(mine()));
            let failed = failed.saturating_sub(st.failed_base);
            let docs = latest_docs(ctx, &project, name).await?;
            let sheet = sheet_of(&docs);
            let route = route_in(Path::new(repo), name, &st.rec, sheet, role, &phase, failed);
            let sheet = sheet.map(String::from);
            return Ok(Gate {
                writes: Vec::new(),
                phase,
                round,
                attempt,
                route,
                sheet,
                key,
                project,
                rec: st.rec,
            });
        }
        let now = ctx.clock.now();
        let (specs, source) = cycle_for(&ctx.store, repo).await?;
        let rec = Chantier::create(&specs, "system", now);
        rec.launch_allowed(role).map_err(to_error)?;
        let extra = vec![
            ("repo", repo.to_string()),
            ("cycle_source", source.to_string()),
            ("decision", String::new()),
            ("created_at", now.to_string()),
            ("project", project.clone()),
        ];
        let phase = rec.phases[0].name.clone();
        Ok(Gate {
            writes: writes(&key, &rec, extra),
            phase,
            round: 1,
            attempt: rec.attempt(),
            route: Route::default(),
            sheet: None,
            key,
            project,
            rec,
        })
    }

    /// A failed launch deletes the record `key` it created when no session of its project
    /// references the work item.
    pub(super) async fn forget_chantier<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        key: &str,
        data: &Path,
    ) -> Result<(), ActionError> {
        let _lock = lock(data)?;
        let reg = scope::Registry(ctx.projects);
        let held = |r: &Rec| scope::session_item_key(&reg, r) == key;
        if recs(&ctx.store).await?.iter().any(held) {
            return Ok(());
        }
        let gone = vec![(CAT.to_string(), key.to_string(), Change::Delete)];
        ctx.store.apply(&gone).await.map_err(map_apply)?;
        Ok(())
    }

    /// RG-ST39-2.2: a merge go needs every phase of every work item the gesture is tied to; then
    /// the pull request is read, `None` for a gesture that merges nothing.
    pub(super) async fn merge_read<S: Store>(
        &self,
        view: &ModuleStore<'_, S>,
        projects: &[anvil_core::ProjectRef],
        ext: &Extension,
    ) -> Result<Option<MergeRead>, ActionError> {
        if ext.scope != "merge" {
            return Ok(None);
        }
        // a gesture deposited before merges stopped carrying a command
        if !ext.command.is_empty() {
            return Err(to_error(anvil_agents::gesture::merge_with_command()));
        }
        let sessions = recs(view).await?;
        let reg = scope::Registry(projects);
        let mut ties: Vec<(String, String, Stored)> = Vec::new();
        for tie in tied(&self.data()?, ext, &sessions, &reg) {
            for (key, _) in view.records(CAT).await.map_err(map_store)? {
                if !tie.is(&key) || ties.iter().any(|(k, ..)| *k == key) {
                    continue;
                }
                if let Some(st) = load(view, &key).await? {
                    st.rec.gate(&tie.name).map_err(to_error)?;
                    ties.push((key, tie.name.clone(), st));
                }
            }
        }
        let unread = |why: &str| to_error(Refusal::new(PATCH_UNREADABLE, "object", why));
        let pull = self.forge.read(&ext.repo, ForgeKind::Review, &ext.review);
        let pull = pull.await;
        let pull = pull.map_err(|_| unread("the pull request cannot be read"))?;
        let branch = pull.base.clone().filter(|b| !b.is_empty());
        let branch = branch.ok_or_else(|| unread("the target branch is unknown"))?;
        let head = pull.head.clone().filter(|h| !h.is_empty());
        let head = head.ok_or_else(|| unread("the head commit is unknown"))?;
        Ok(Some(MergeRead {
            branch,
            head,
            pull,
            ties,
        }))
    }

    /// RG-208-40, 41: the pull request read in `m` brings the validated change of every tied work
    /// item, and none of them moved meanwhile.
    pub(super) async fn merge_holds<S: Store>(
        &self,
        view: &ModuleStore<'_, S>,
        ext: &Extension,
        m: &MergeRead,
    ) -> Result<(), ActionError> {
        let all = recs(view).await?;
        for (key, name, st) in &m.ties {
            let old = validated_change(&st.rec);
            let root = change_root(&all, st);
            let pr = pr_in(root, &ext.review, &m.pull, old);
            let pr = pr.map_err(|why| {
                to_error(Refusal::new(
                    PR_PATCH_CHANGED,
                    "unreadable",
                    format!("{name}: {why}"),
                ))
            })?;
            cycle_gate(&st.rec, name, Some(&pr), NOT_REQUIRED_YET)
                .map_err(|mut all| to_error(all.swap_remove(0)))?;
            let now = load(view, key).await?;
            if now.is_none_or(|now| now.rec.rev() != st.rec.rev()) {
                let why = format!("{name} changed while its pull request was read");
                return Err(to_error(Refusal::new(PHASE_CHANGED, "phase", why)));
            }
        }
        let unread = |_| {
            let why = "what holds the merge back cannot be read, or the pull request just moved";
            to_error(Refusal::new(PATCH_UNREADABLE, "object", why))
        };
        let held = self.forge.held_back(&ext.repo, &ext.review, &m.branch);
        match held.map_err(unread)? {
            Some(r) => Err(ActionError::refusal(r.id(), r.message())),
            None => Ok(()),
        }
    }
}

/// A merge gesture's pull request as read now, and the work items it is tied to.
pub(super) struct MergeRead {
    /// The branch it merges into, never empty.
    pub(super) branch: String,
    /// The commit it would merge, never empty.
    pub(super) head: String,
    pull: anvil_core::ForgeObject,
    /// `(key, name, record)`.
    ties: Vec<(String, String, Stored)>,
}

/// `SetStatus done` of the item `id` when it is still active.
pub(super) fn close_item(items: &[Item], id: &str) -> Vec<ItemOp> {
    let open = !id.is_empty()
        && items
            .iter()
            .any(|i| i.id == id && i.stored == StoredStatus::Active);
    let to = StoredStatus::Done;
    open.then(|| ItemOp::SetStatus { id: id.into(), to })
        .into_iter()
        .collect()
}

pub(super) fn moved(name: &str, next: &Chantier) -> Output {
    object([
        ("chantier", Value::Str(name.into())),
        ("current", Value::Str(current_name(next))),
        ("rev", Value::Int(next.rev() as i64)),
        ("already", Value::Bool(false)),
    ])
}

/// RG-208-9: the event is already recorded at position `at`; nothing else happens.
pub(super) fn replayed(name: &str, c: &Chantier, at: u64) -> Output {
    object([
        ("chantier", Value::Str(name.into())),
        ("current", Value::Str(current_name(c))),
        ("rev", Value::Int(at as i64)),
        ("already", Value::Bool(true)),
    ])
}

/// RG-208-6, 7: one `apply` of a pilot event; `rev_stale` carries the current state.
pub(super) fn pilot_apply(
    name: &str,
    st: &Stored,
    ev: &PilotEvent<'_>,
    rev: u64,
    lazy: &str,
    now: u64,
) -> Result<Applied, ActionError> {
    pilot_apply_text(name, st, ev, rev, lazy, now, &ev.canonical())
}

/// `pilot_apply` keyed by `text` instead of the event's canonical payload.
fn pilot_apply_text(
    name: &str,
    st: &Stored,
    ev: &PilotEvent<'_>,
    rev: u64,
    lazy: &str,
    now: u64,
    text: &str,
) -> Result<Applied, ActionError> {
    let payload = hex(&Sha256::digest(text));
    let call = Call {
        actor: Actor::Pilot,
        rev,
        payload: &payload,
        lazy_digest: lazy,
        now,
    };
    st.rec
        .apply(ev, &call)
        .map_err(|r| stale_error(name, st, r))
}

/// Ends the `launch_exists` message of an attempt that already has a session.
pub(super) const HAS_SESSION: &str = " already has a session";

/// `r` as an error; `rev_stale` carries `{rev, state}` (RG-208-7).
pub(super) fn stale_error(name: &str, st: &Stored, r: Refusal) -> ActionError {
    let stale = r.id == REV_STALE;
    let e = to_error(r);
    if !stale {
        return e;
    }
    let Some(Value::Object(mut d)) = e.data().cloned() else {
        return e;
    };
    d.insert("rev".into(), Value::Int(st.rec.rev() as i64));
    d.insert("state".into(), show_of(name, st, &SheetView::default()));
    e.with_data(Value::Object(d))
}

async fn cycle_set<S: Store>(
    repo: &str,
    input: &[String],
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let specs = parse_specs(input).map_err(to_error)?;
    validate_cycle(&specs).map_err(to_error)?;
    let rid = if repo.is_empty() {
        "default".to_string()
    } else {
        id("r-", repo)
    };
    let w = record(CYCLE, &rid, vec![("phases", encode_specs(&specs))]);
    ctx.store.apply(&w).await.map_err(map_apply)?;
    let scope = if repo.is_empty() { "default" } else { repo };
    Ok(object([
        ("scope", Value::Str(scope.into())),
        ("phases", Value::Int(specs.len() as i64)),
    ]))
}

/// Law checks of a sheet (ST-132 AC-4): laws at the copy's head, `.spec` at the launch base.
fn law_findings(
    copy: &Path,
    head: &str,
    base: &str,
    sheet: &str,
    num: &str,
) -> Result<Vec<Finding>, String> {
    let tree = checkout::read_tree(copy, head)
        .map_err(|_| "the tree of the head cannot be read".to_string())?;
    let laws: Vec<(String, String)> = tree
        .paths
        .iter()
        .filter(|p| {
            p.strip_prefix("laws/")
                .is_some_and(|r| r.ends_with(".law") && !r.contains('/'))
        })
        .map(|p| {
            let text = tree.read(p);
            Ok((p.clone(), text.map_err(|_| format!("{p}: cannot be read"))?))
        })
        .collect::<Result<_, String>>()?;
    if laws.is_empty() {
        return Ok(Vec::new());
    }
    let unread = std::cell::Cell::new(false);
    let base_spec = |domain: &str| {
        let path = format!("laws/{domain}.spec");
        checkout::blob_at(copy, base, &path).unwrap_or_else(|_| {
            unread.set(true);
            None
        })
    };
    let sheet = parse_sheet(sheet, num);
    let found = crate::modules::law::plan_findings(&laws, &base_spec, &sheet);
    match unread.get() {
        true => Err("a law of the launch base cannot be read".into()),
        false => Ok(found),
    }
}

#[cfg(test)]
#[path = "agents_chantier_tests.rs"]
pub(super) mod tests;

#[cfg(test)]
#[path = "agents_bound_tests.rs"]
mod bound_tests;
