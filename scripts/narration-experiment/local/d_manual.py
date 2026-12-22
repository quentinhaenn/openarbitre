#!/usr/bin/env python3
"""Variant D input, MANUAL preparation (not automated; waits for B.2). Usage: d_manual.py <inputs-dir>
Reads <dir>/B<n>.units.json (code-built units and facts), adds hand-written elements in four blocks, each with its provenance.
Writes <dir>/D<n>.units.json and <dir>/D<n>.user.txt. Anything not established by a cited source is left out."""
import json, sys
ST = ".ctdd/stories/ST-208/01_story.md Need"
E = {
"505": {
 "before": [("The pilot's decisions on a phase carry no revision: a validation prepared before the agent resubmitted, before `resume`, or in a second tab, is applied to whatever the record is now.", ST),
            ("Sessions are keyed by `(phase, round)`, so an old session can still submit, a replayed event acts twice, and an `amend` that re-adds a phase already run reuses a key.", ST),
            ("A PR whose change was edited after the pilot validated it merges as \"validated\".", ST)],
 "target": [("Every transition is bound to what the pilot saw: the revision (`rev`), the attempt, the submission digest, the validated patch and its anchors.", ST),
            ("Pure core: `transition.rs` table, `rev`/`attempt`, `apply`, `submit_as`, fence; the full payload hash is the replay key.", "PR #505 body, T-1..T-4"),
            ("Pilot routes carry `rev`; two-step submit; closing push; `launch_gate` by attempt; `cycle.law` (TR-04 only); the UI sends `rev` and digest.", "PR #505 body, T-5..T-8")],
 "justification": [("A stale validation (prepared before a resubmit, a `resume` or in a second tab) must not be applied to a record that has changed.", ST)],
 "unknown": [("The report runs no test; the PR body declares the checks it ran, which this report does not establish.", "PR #505 body, Checks; diff.report limits")]},
"549": {
 "before": [("PR 2 left `Fragment.symbol` and `Block.symbols` empty, and the plan had no owner for `symbols` (RG-22).", "PR #549 body"),
            ("`radius` excludes whole files from callers and tests; with that rule PR #33 yields nothing because the caller `may_share` sits in the same file.", "PR #549 body, Spec refinement to sign")],
 "target": [("Library only: six analyzers (`files`, `impact`, `laws`, `rules`, `structural`, `tests`), `symbols`, capped tree reads, `radius::per_symbol`, and `comparison::build_with`. No action, no wiring, no store (that is PR 3b).", "PR #549 body"),
            ("`impact` counts a caller or test as untouched when its own text is unchanged, even in a touched file.", "PR #549 body, Spec refinement to sign"),
            ("The contract section `docs/contract/ST-206.md` \"PR 3a\" is proposed; the pilot's signature is pending.", "PR #549 body")],
 "justification": [("Symbols were added as a new task (T-20) because the plan had no owner for them.", "PR #549 body"),
                   ("A reviewer must get facts that depend on no model: the PR cut into blocks and fragments, observations from six analyzers, and references verified before they are published.", ".ctdd/stories/ST-206/01_story.md Need")],
 "unknown": [("Declared limits: `generated` is detected by marker only for head files of at most 1 MiB and UTF-8; the speed-up of `impact` is not measured yet.", "PR #549 body, Limits")]},
"539": {
 "before": [("After a normal exit, `run` joined two drain threads without bound. The `claude` daemon, after `claude --bg`, inherits the pipes, so `list`, `launch`, `resume` and `stop` could block forever.", "PR #539 body; .ctdd/stories/ST-215/01_story.md Need")],
 "target": [("`run` gives the child two private temp files (mode 0600, created exclusively), unlinked right after opening: no pipe and no reader thread. After the main process exits, each file is read up to its size.", "PR #539 body, Change"),
            ("Each stream is capped at 1 MiB; over the cap, or on any read error, the result is the new `Ran::Unreadable`, never a truncated result.", "PR #539 body, Trade-offs"),
            ("`list`, `launch`, `resume` and `stop` each get one new arm, mapped to their existing failure variant.", "PR #539 body, Trade-offs")],
 "justification": [("The daemon must not be killed.", "PR #539 body; ST-215 story Need"),
                   ("A regular file has no read end, so the daemon's next write cannot fail with SIGPIPE; closing the read end of a pipe could kill it.", "PR #539 body, Trade-offs"),
                   ("The 1 MiB cap is a decision of the pilot.", "PR #539 body, Trade-offs")],
 "unknown": [("Declared residual risk: a daemon holding the unlinked file can keep growing it until it exits or the disk fills, and nobody can see or delete it.", "PR #539 body, Trade-offs"),
             ("Known: `stop` with exit 0 and over-cap output reports an error; `launch` and `resume` over the cap lose the session id.", "PR #539 body, Trade-offs")]}}
d = sys.argv[1]
for n, blocks in E.items():
    data = json.load(open(f"{d}/B{n}.units.json")); el = {}
    for k, pre in (("before", "b"), ("target", "t"), ("justification", "j"), ("unknown", "x")):
        for i, (txt, prov) in enumerate(blocks[k], 1):
            el[f"{pre}{i}"] = {"block": k, "text": txt, "prov": prov}
    data["elements"] = el; data["manual"] = True
    json.dump(data, open(f"{d}/D{n}.units.json", "w"), ensure_ascii=False, indent=1)
    t = f'Pull request {data["facts"]["pr"]}. Observed units (ref | kind | subject), computed by the tool:\n' + "\n".join(
        f'{u["ref"]} | {u["label"]} | {u["subject"]}' + (" | symboles: " + ", ".join(x["name"] for x in u["symbols"][:12]) if u["kind"] == "impact" else "") for u in data["units"])
    t += "\n\nElements written by hand, each with its block and source. Rephrase each one:\n" + "\n".join(f'[{k}] block={v["block"]} source={v["prov"]}\n{v["text"]}' for k, v in el.items())
    open(f"{d}/D{n}.user.txt", "w").write(t); print(n, len(el), "elements", len(t.encode()), "bytes")
