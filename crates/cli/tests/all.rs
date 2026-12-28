//! One program for the test files that share a process safely: docs/decisions/test-programs.md.

#![allow(clippy::duplicate_mod)]

#[path = "../../core/tests/support/grouped_tests.rs"]
mod grouped_tests;

mod support;

#[cfg(feature = "test-actions")]
#[path = "agents_chantier.rs"]
mod agents_chantier;
#[path = "agents_deposit.rs"]
mod agents_deposit;
#[path = "agents_epic.rs"]
mod agents_epic;
#[cfg(feature = "test-actions")]
#[path = "agents_exec.rs"]
mod agents_exec;
#[path = "agents_orchestrator.rs"]
mod agents_orchestrator;
#[cfg(feature = "test-actions")]
#[path = "agents_progress.rs"]
mod agents_progress;
#[path = "agents_reply.rs"]
mod agents_reply;
#[path = "agents_report.rs"]
mod agents_report;
#[path = "agents_setup.rs"]
mod agents_setup;
#[path = "agents_triage.rs"]
mod agents_triage;
#[path = "agents_wake.rs"]
mod agents_wake;
#[cfg(feature = "test-actions")]
#[path = "ai_adapter.rs"]
mod ai_adapter;
#[cfg(feature = "test-actions")]
#[path = "calendar.rs"]
mod calendar;
#[cfg(feature = "test-actions")]
#[path = "codes.rs"]
mod codes;
#[cfg(feature = "test-actions")]
#[path = "diff.rs"]
mod diff;
#[path = "diff_base.rs"]
mod diff_base;
#[path = "diff_excerpt.rs"]
mod diff_excerpt;
#[path = "diff_report.rs"]
mod diff_report;
#[path = "diff_report_cache.rs"]
mod diff_report_cache;
#[path = "diff_summary.rs"]
mod diff_summary;
#[path = "docs.rs"]
mod docs;
#[path = "gate_repo_reads.rs"]
mod gate_repo_reads;
#[cfg(feature = "test-actions")]
#[path = "inbox.rs"]
mod inbox;
#[path = "item_project.rs"]
mod item_project;
#[cfg(feature = "test-actions")]
#[path = "items.rs"]
mod items;
#[cfg(feature = "test-actions")]
#[path = "location.rs"]
mod location;
#[cfg(feature = "test-actions")]
#[path = "mcp.rs"]
mod mcp;
#[cfg(feature = "test-actions")]
#[path = "modules.rs"]
mod modules;
#[path = "mvp_store_snapshot.rs"]
mod mvp_store_snapshot;
#[path = "one_dispatcher.rs"]
mod one_dispatcher;
#[cfg(feature = "test-actions")]
#[path = "output.rs"]
mod output;
#[cfg(feature = "test-actions")]
#[path = "pilot.rs"]
mod pilot;
#[path = "pilot_only.rs"]
mod pilot_only;
#[cfg(feature = "test-actions")]
#[path = "plan.rs"]
mod plan;
#[path = "project.rs"]
mod project;
#[path = "repo_reads.rs"]
mod repo_reads;
#[cfg(feature = "test-actions")]
#[path = "sandbox.rs"]
mod sandbox;
#[cfg(feature = "test-actions")]
#[path = "serve.rs"]
mod serve;
#[cfg(feature = "test-actions")]
#[path = "serve_agent.rs"]
mod serve_agent;
#[path = "serve_compute.rs"]
mod serve_compute;
#[path = "serve_law.rs"]
mod serve_law;
#[cfg(feature = "test-actions")]
#[path = "signals.rs"]
mod signals;
#[cfg(feature = "test-actions")]
#[path = "source.rs"]
mod source;
#[path = "status_line.rs"]
mod status_line;
#[cfg(feature = "test-actions")]
#[path = "usage.rs"]
mod usage;
