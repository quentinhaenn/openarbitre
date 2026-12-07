# Review: ST-30 (phase 8)

## PR 1: T-1, T-2, T-3 (`crates/ai`)

Reviewers invoked: `reviewer` (conformity to specs, plan, DA) and `ponytail:ponytail-review` (over-engineering), run on the branch `st-30/pr1` against `origin/main`.

### Verdict: APPROVED after the fixes below

### Conformity to the specs and DA

| Rule | Status | Where |
|---|---|---|
| RG-ST30-1 (providers, port, no URL) | covered | `provider.rs` tests: cases 1, 2, table, settings codec |
| RG-ST30-2 (consent codec, `confirmed`, `may_prompt`, read-time trust) | covered, one gap | `consent.rs` tests: cases 10, 11, 12, 21, 32; the foreign-uid branch only runs as root |
| RG-ST30-3 (`permitted`) | covered | `consent.rs` `cases_4_to_9_permitted_table`, exhaustive 4 x 3 |
| RG-ST30-4 (adapter order) | covered | `tests/adapter.rs` `no_process_unless_permitted...` (counter 0) |
| RG-ST30-5 (shapes, limits) | covered | `wire.rs` `request_limits`, cases 13 to 17 |
| RG-ST30-6, 7 (key, curl call) | covered | cases 18, 27, 29, 34 in `tests/adapter.rs` |
| F-15 constants-only config, body file 0600 | covered | `wire.rs` `case_29_config_refuses_hostile_pieces`; shim test reads `ls -l` of the body file |
| F-16 `-q` first, env allow-list, `--proto-redir`, no `-L` | covered; stderr null **not** tested | argv and env asserted by the shim; no test observes curl's stderr |
| F-18 constant 127.0.0.1 + port | covered | `provider.rs` `table`, shim test checks the URL |
| F-19 real curl, hostile `.curlrc` | covered | `case_18_*`, `case_27_*` (HOME holds `header`, `location`, `fail`, `proxy`) |
| F-20 truth table | covered | `case_21_may_prompt_truth_table` |
| F-22 clamp, deadline, plumbing | covered | `case_34_plumbing_never_panics_and_ends` |

### Findings and what was done

- **Deviation, kept and flagged (minor)**: the body-file path charset is "no `"`, `\`, control character" instead of `[A-Za-z0-9._/-]`. The macOS data directory is `~/Library/Application Support/arbitre`; the narrow charset would make every call `Unreachable` there. Inside a quoted curl string only those characters are special. Test: `case_29_config_refuses_hostile_pieces`. To confirm with the planner (question Q-2 in the PR).
- **Deviation, kept and flagged (minor)**: `anthropic-version` is `2026-10-21`, the value of the vendor's current quickstart, not the older `2023-06-01`. Verified from the documentation on 2026-12-07.
- **Deviation (minor)**: OpenAI-style bodies use the `system` role (case 14); OpenAI's current page shows `developer`. Kept as specified; the live test (PR 2, DA F-13) decides.
- **Dependency (minor)**: `libc` (workspace, already in `Cargo.lock`, already used by `arbitre`) for `geteuid` and `O_NOFOLLOW`; INV-ST30-6 said "core and serde_json only". Question Q-1 in the PR.
- **Fixed (ponytail)**: a hollow assertion in `case_18_hostile_prompts...` (`!contains(SECRET) || p.contains(SECRET)`) removed; the dedicated `case_18_the_secret_file_is_not_read_through_at` test holds the real check.
- **Open, listed (minor)**: curl's stderr going to null (F-16) has no test: a test would need to capture the child's inherited stderr from the harness; the line is one `Stdio::null()` in `adapter.rs`. The 1 MiB cap is partly covered (a 1.1 MB answer is `Unreachable`, but it would also be `Unreachable` through the status parse, so the cap itself is an equivalent mutant at this level). The owner-uid check in `consent::trusted` is only exercised as root; a mutant deleting it survives on a normal run.
- **Open, listed (minor)**: `tests/adapter.rs` uses `std::os::unix` and `sh` shims, so it is Unix-only; `arbitre`'s own serve code already calls `libc` directly.
- **ponytail-review**: no dead abstraction found. `Adapter::curl()` and `with_curl` / `with_base` are used by PR 2 (printing the path, test seams), kept. `permitted` then `settings.ok_or` in `adapter.rs` is redundant by one line; kept for the type, not worth a signature change.

### Mutation (suspended in sprint v4.1)

Catch-up on `crates/ai/src/provider.rs`, `consent.rs` (Full, 85 %) and `crates/ai/src/wire.rs`, `adapter.rs` (Std, 70 %). Expected survivors to look at first: the uid comparison in `consent::trusted`, the `MAX_OUT` comparison in `adapter::run`.

### Independent review of PR 1 (#255)

Verdict: no hole in the shipped code; two security tests were hollow. Findings and fixes:

| # | Finding | Fix |
|---|---|---|
| 1 (major) | Removing `m.uid() == me &&` left every test green | `consent::trusted_by(m, me)` split out; `owner_check_compares_the_uid` tests `uid` (true) and `uid + 1` (false), no root needed. Wrong case: the comparison removed, the test fails |
| 2 (major) | The environment test compared the child's variables with `ENV_ALLOW` itself | `tests/adapter.rs` holds the spec list as a literal (`SPEC_ENV`) and asserts `ENV_ALLOW` equals it; `init` sets canaries `CURL_HOME`, `XDG_CONFIG_HOME`, `ALL_PROXY`, `SSL_CERT_FILE`, another vendor's key; the shim must see the proxy and certificate ones and none of the others. Wrong case: `CURL_HOME` or `XDG_CONFIG_HOME` added to `ENV_ALLOW`, the test fails |
| 3 (major, unverified) | OpenAI-style bodies may need `max_completion_tokens` and the `developer` role | `ponytail:` note in `wire::body`; plan T-5 and `state.json` require the live test on `gpt`, `claude` and `mistral` before PR 2 merges, with a per-provider body fix if refused |
| 4 | No real-curl case with a space in the device directory | `case_18_a_device_directory_with_a_space_in_its_name` (`Application Support/arbitre`). Wrong case: space refused in `valid_path`, the test fails |
| 5 | INV-ST30-6 said core and `serde_json` only | Amended in `02_specs.md` ("core, `serde_json` and `libc` (euid, `O_NOFOLLOW`)"); `// SAFETY:` on the `geteuid` call |
| 6 | The output cap was not isolated | `case_34` adds a valid answer padded past 1 MiB then `\n200`. Wrong case: `MAX_OUT` raised to 1 GiB, the test fails |
| 7 | Timing bounds too tight for loaded runners | `case_34` upper bound 20 s (shim sleeps 30 s), `case_27` 15 s (stub sleeps 20 s) |

Follow-ups for PR 2 (minor): `ARBITRE_CURL` / `ARBITRE_TEST_AI_ENDPOINT` seams gated by `cfg(feature = "test-actions")`; a stale body file left after SIGKILL of the parent; the spec wording "random" names (the name is pid, nanoseconds and a counter; `O_EXCL` is what matters).
