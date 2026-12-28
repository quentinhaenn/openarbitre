//! One program for the test files that share a process safely: docs/decisions/test-programs.md.

#![allow(clippy::duplicate_mod)]

#[path = "../../core/tests/support/grouped_tests.rs"]
mod grouped_tests;

mod eval_support;

#[path = "account.rs"]
mod account;
#[path = "analyzers_files.rs"]
mod analyzers_files;
#[path = "analyzers_fixtures.rs"]
mod analyzers_fixtures;
#[path = "analyzers_misc.rs"]
mod analyzers_misc;
#[path = "analyzers_rules.rs"]
mod analyzers_rules;
#[path = "analyzers_tests.rs"]
mod analyzers_tests;
#[path = "base.rs"]
mod base;
#[path = "bounds.rs"]
mod bounds;
#[path = "carry.rs"]
mod carry;
#[path = "changes.rs"]
mod changes;
#[path = "checkout.rs"]
mod checkout;
#[path = "compare.rs"]
mod compare;
#[path = "compose.rs"]
mod compose;
#[path = "declared.rs"]
mod declared;
#[path = "determinism.rs"]
mod determinism;
#[path = "digest_st149.rs"]
mod digest_st149;
#[path = "dogfood.rs"]
mod dogfood;
#[path = "eval_case.rs"]
mod eval_case;
#[path = "eval_cli.rs"]
mod eval_cli;
#[path = "eval_score.rs"]
mod eval_score;
#[path = "eval_tools.rs"]
mod eval_tools;
#[path = "evidence.rs"]
mod evidence;
#[path = "extract_cases.rs"]
mod extract_cases;
#[path = "extract_coverage.rs"]
mod extract_coverage;
#[path = "extract_digest.rs"]
mod extract_digest;
#[path = "extract_facts.rs"]
mod extract_facts;
#[path = "extract_run.rs"]
mod extract_run;
#[path = "f476.rs"]
mod f476;
#[path = "fake.rs"]
mod fake;
#[path = "hook.rs"]
mod hook;
#[path = "interpret_policy.rs"]
mod interpret_policy;
#[path = "interpret_record.rs"]
mod interpret_record;
#[path = "interpret_validate.rs"]
mod interpret_validate;
#[path = "lineage_rules.rs"]
mod lineage_rules;
#[path = "mechanical.rs"]
mod mechanical;
#[path = "merge_rules.rs"]
mod merge_rules;
#[path = "one_analyser.rs"]
mod one_analyser;
#[path = "read_tree_st119.rs"]
mod read_tree_st119;
#[path = "repo.rs"]
mod repo;
#[path = "report_engine.rs"]
mod report_engine;
#[path = "report_fixtures.rs"]
mod report_fixtures;
#[path = "request_rules.rs"]
mod request_rules;
#[path = "review_rules.rs"]
mod review_rules;
#[path = "review_st149.rs"]
mod review_st149;
#[path = "revision.rs"]
mod revision;
#[path = "rules.rs"]
mod rules;
#[path = "rust_reader.rs"]
mod rust_reader;
#[path = "stored.rs"]
mod stored;
#[path = "summarize_st118.rs"]
mod summarize_st118;
#[path = "summarize_st119.rs"]
mod summarize_st119;
#[path = "summary.rs"]
mod summary;
#[path = "summary_st118.rs"]
mod summary_st118;
#[path = "unsafe_attributes.rs"]
mod unsafe_attributes;
#[path = "untested_st163.rs"]
mod untested_st163;
#[path = "verdict.rs"]
mod verdict;
#[path = "zones.rs"]
mod zones;
#[path = "zones_st115.rs"]
mod zones_st115;
#[path = "zones_st119.rs"]
mod zones_st119;
#[path = "zones_summary.rs"]
mod zones_summary;
