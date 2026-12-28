//! One program for the test files that share a process safely: docs/decisions/test-programs.md.

#![allow(clippy::duplicate_mod)]

#[path = "../../core/tests/support/grouped_tests.rs"]
mod grouped_tests;

#[path = "adapter_launch.rs"]
mod adapter_launch;
#[path = "adapter_resume.rs"]
mod adapter_resume;
#[path = "bound.rs"]
mod bound;
#[path = "change.rs"]
mod change;
#[path = "chantier.rs"]
mod chantier;
#[path = "claude_last_sign.rs"]
mod claude_last_sign;
#[path = "claude_model.rs"]
mod claude_model;
#[path = "delivery.rs"]
mod delivery;
#[path = "docker.rs"]
mod docker;
#[path = "exec.rs"]
mod exec;
#[path = "gesture.rs"]
mod gesture;
#[path = "key.rs"]
mod key;
#[path = "launcher.rs"]
mod launcher;
#[path = "lease.rs"]
mod lease;
#[path = "limit.rs"]
mod limit;
#[path = "limit_event.rs"]
mod limit_event;
#[path = "mvp_fault_launcher.rs"]
mod mvp_fault_launcher;
#[path = "orchestrator.rs"]
mod orchestrator;
#[path = "pilot.rs"]
mod pilot;
#[path = "reconcile_owed.rs"]
mod reconcile_owed;
#[path = "reconcile_plan.rs"]
mod reconcile_plan;
#[path = "reply.rs"]
mod reply;
#[path = "report.rs"]
mod report;
#[path = "resource.rs"]
mod resource;
#[path = "result.rs"]
mod result;
#[path = "role.rs"]
mod role;
#[path = "router.rs"]
mod router;
#[path = "session.rs"]
mod session;
#[path = "session_verbs.rs"]
mod session_verbs;
#[path = "view.rs"]
mod view;
#[path = "view_props.rs"]
mod view_props;
#[path = "view_ties.rs"]
mod view_ties;
#[path = "wake.rs"]
mod wake;
