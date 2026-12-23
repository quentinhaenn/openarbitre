#!/usr/bin/env python3
"""Who may call what, on which surface: writes map.md beside this file.

Usage: map.py <anvil binary>   (macOS or Linux; the binary runs on a throwaway sandbox store and an empty HOME)

Read from the binary: the catalogue (`/api/actions`) and the role cards (`agents.card.list`).
Read from the source: the files that look at the caller, to catch one missing from RULES.
Written by hand: RULES, what a handler decides by itself. The script cannot see a handler's meaning;
it only fails when a rule names an action or a function that no longer exists.
"""
import json, os, re, subprocess, sys, tempfile, urllib.request
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
W = "crates/cli/src/wiring/"
OPEN, NO = "yes", "no"

# (actions, terminal and page headers, MCP without a name, what the handler does, file, function)
RULES = [
    ("agents.chantier.submit", NO, NO, "only a session of this work item", W + "agents_chantier.rs", "submit"),
    ("agents.chantier.review", OPEN, OPEN, "a session: its own item; no name: the pilot's path, needs `rev`; the PR is looked up for the pilot and a terminal only", W + "agents_chantier.rs", "review"),
    ("agents.chantier.end", OPEN, OPEN, "a session is refused (`not_pilot_action`), a caller with no name is not", W + "agents_end.rs", "end_run"),
    ("agents.story.plan.set agents.story.task.set", NO, NO, "a proven session or the pilot", W + "agents_work.rs", "work_action"),
    ("agents.story.doc.submit", NO, NO, "a proven session", W + "agents_docs.rs", "docs_action"),
    ("agents.setup.submit", NO, NO, "a proven setup session", W + "agents_setup.rs", "setup_action"),
    ("agents.orchestrator.say", NO, NO, "a proven orchestrator", W + "agents_orchestrator.rs", "orchestrator_say"),
    ("agents.session.launch", "yes, past the quota stop", "yes, under the quota stop", "a session: in any project, its own is not checked; a terminal counts as the pilot; parent and sandbox come from the caller's name, so no name means neither", W + "agents_session.rs", "session_launch"),
    ("agents.session.stop", "yes, any session", "yes, any session", "a session: its own work item only", W + "agents_session.rs", "session_stop"),
    ("agents.session.resume", "yes, any session, with a prompt", "yes, any session, with a prompt", "a session: its own work item only; `agents.session.send` is pilot only", W + "agents_wake.rs", "session_resume"),
    ("agents.usage.ingest", OPEN, OPEN, "a report from a caller with no name is taken as the pilot's", W + "agents_limit.rs", "usage_ingest"),
    ("agents.reconcile", OPEN, OPEN, "a session is refused, a caller with no name is not", W + "agents_reconcile.rs", "reconcile"),
    ("agents.report agents.gesture.authorize agents.gesture.by-hand agents.gesture.decide", OPEN, OPEN, "recorded as `verified` or not", W + "agents.rs", "deposit"),
    ("agents.gesture.resolve", "a declared session and copy", "a declared session and copy", "compares names the caller types", W + "agents_pilot.rs", "resolve_gesture"),
    ("agents.gesture.run", "a declared work item", "a declared work item", "pilot, depositing session, or a work item name the caller types (#618 changes this)", W + "agents_exec_ticket.rs", "for_call"),
    ("agents.push.list", "all rows, with text", "all rows, with text", "a session: its own rows", W + "agents_wake.rs", "push_list"),
    ("agents.reply", "a declared session", "a declared session", "compares names the caller types", W + "agents_reply.rs", "reply"),
    ("agents.chantier.list agents.chantier.show agents.session.list agents.progress.list agents.story.doc.show agents.story.documents agents.epic.list", "every project", "every project", "a session: its project", W + "agents_scope.rs", "caller_project"),
    ("anvil.kg.node.add anvil.kg.link anvil.kg.unlink anvil.kg.supersede anvil.kg.withdraw anvil.kg.restore", "yes, every project", NO, "a session: its project", W + "kg.rs", "may_write"),
    ("anvil.kg.search anvil.kg.read anvil.kg.context-for anvil.kg.lineage anvil.kg.question.list anvil.kg.question.show", "every project", "nothing private", "a session: its project; HTTP without page headers: as MCP", "crates/memory/src/kg/reach.rs", "may_write"),
    ("inbox.propose", OPEN, OPEN, "records `pilot` as the author when the caller has no name", "crates/inbox/src/lib.rs", "propose"),
    ("plan.edit", OPEN, "yes, not the project", "changing the project is refused to MCP and to sessions", "crates/plan/src/lib.rs", "edit"),
    ("plan.now plan.done plan.delete plan.move", OPEN, OPEN, "a caller with no name also clears the shown item, as the pilot", "crates/plan/src/actions.rs", "clear_shown"),
    ("plan.blocks.preview", "as the pilot", "as an agent", "only a caller that is neither MCP nor a session counts as the pilot", "crates/plan/src/calendarsync.rs", "run"),
    ("anvil.memory.project.list", "every project", "every project", "a session: its project", W + "anvil_memory.rs", "project_list"),
    ("law.verify", "terminal: any folder; page headers: declared repositories", "declared repositories", "a session: its own copy; one more case in serve/routes.rs", W + "repo.rs", "verifiable"),
]

# commands that are no action: they never pass the door
COMMANDS = [
    ("calendar connect, disconnect, status", "no check of the caller; Google's own consent for connect"),
    ("sandbox init (`--copy-from` copies a store)", "no check of the caller"),
    ("serve, serve install, serve uninstall", "no check of the caller"),
    ("mcp", "the door, at each call"),
    ("status-line", "through the door as `agents.usage.ingest`"),
    ("exec-envelope", "a one-use ticket on its input"),
]


def catalogue(binary):
    with tempfile.TemporaryDirectory() as tmp:
        env = {"HOME": tmp, "TMPDIR": tmp, "PATH": "/usr/bin:/bin"}
        store = f"{tmp}/sb/anvil.db"

        def run(*args):
            r = subprocess.run([binary, *args], env=env, cwd=tmp, capture_output=True, text=True)
            if r.returncode:
                sys.exit(f"{args}: {r.stdout}{r.stderr}")
            return r.stdout

        run("sandbox", "init", "--store", f"{tmp}/sb")
        for m in json.loads(run("module", "list", "--json", "--store", store))["data"]["modules"]:
            run("module", "enable", "--module", m["id"], "--store", store)
        cards = json.loads(run("agents", "card", "list", "--project", "p", "--json", "--store", store))["data"]["cards"]
        srv = subprocess.Popen([binary, "serve", "--port", "0", "--store", store], env=env, cwd=tmp, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        try:
            port = re.search(r":(\d+)", srv.stdout.readline()).group(1)
            with urllib.request.urlopen(f"http://localhost:{port}/api/actions") as r:
                return json.load(r)["data"]["actions"], cards
        finally:
            srv.terminate()
            srv.wait()


def main():
    actions, cards = catalogue(str(Path(sys.argv[1]).resolve()))
    names = {a["name"] for a in actions}
    rule = {}
    for r in RULES:
        src = (ROOT / r[4]).read_text()
        assert re.search(rf"fn {r[5]}\b", src), f"{r[5]} is no longer in {r[4]}"
        for n in r[0].split():
            assert n in names, f"{n} is no longer an action"
            rule[n] = r
    roles = defaultdict(list)
    for c in cards:
        for n in c["actions"]:
            roles[n].append(c["role"])

    pilot = [a["name"] for a in actions if a["pilot_only"]]
    writes = [a["name"] for a in actions if a["mutating"] and not a["pilot_only"]]
    reads = [a["name"] for a in actions if not a["mutating"]]
    n_roles = len(cards)

    def row(n, write):
        r = rule.get(n)
        term, mcp, note, where = (r[1], r[2], r[3], f"{Path(r[4]).name} `{r[5]}`") if r else (OPEN, OPEN, "", "")
        held = roles[n]
        who = "no role" if not held else "all roles" if len(held) == n_roles else ", ".join(sorted(held))
        marks = []
        if term != NO and (len(held) < n_roles or (r and "a session" in note)):
            marks.append("D")
        if term != mcp or n == "law.verify":
            marks.append("S")
        if write and term != NO:
            marks.append("W")
        return marks, f"| `{n}` | {who} | {term} | {mcp} | {'no' if write else 'yes'} | {note} | {where} | {' '.join(marks)} |"

    head = "| Action | Started session | Terminal, or HTTP with the page's headers | MCP without a name | HTTP without them | What the handler adds | Where | Marks |\n|---|---|---|---|---|---|---|---|"
    w = [row(n, True) for n in writes]
    r = [row(n, False) for n in reads]
    count = lambda rows, m: sum(m in x[0] for x in rows)

    looks = re.compile(r"Principal::|\.principal\b|is_pilot\(\)")
    files = sorted(str(p.relative_to(ROOT)) for p in ROOT.glob("crates/*/src/**/*.rs")
                   if "test" not in p.name and looks.search(p.read_text().split("#[cfg(test)]")[0]))
    named = {x[4] for x in RULES}
    out = [
        "# Who may call what, on which surface",
        "",
        "Generated by `map.py`; do not edit. The meaning and the limits are in `01_story.md`.",
        "",
        f"{len(actions)} actions: {len(pilot)} for the pilot only, {len(writes)} other writes, {len(reads)} reads. {n_roles} role cards.",
        "",
        "Marks: **D** a session gains the action, or a wider one, by dropping its name. **S** the surfaces disagree. **W** a write with no proof of who asks.",
        "",
        f"| | D | S | W |\n|---|---|---|---|\n| Other writes | {count(w, 'D')} | {count(w, 'S')} | {count(w, 'W')} |\n| Reads | {count(r, 'D')} | {count(r, 'S')} | 0 |",
        "",
        "Where every row is decided first: `check_principal` (`crates/core/src/module.rs`), then the role card (`confined`, `crates/cli/src/dispatch.rs`), for proven sessions only. \"Where\" names a second decision, in the handler.",
        "",
        "## Writes that are not reserved to the pilot", "", head, *[x[1] for x in w], "",
        "## Reads", "", head, *[x[1] for x in r], "",
        "## Reserved to the pilot", "",
        "Refused at the door on every surface, except the page with the presence secret: " + ", ".join(f"`{n}`" for n in pilot) + ".", "",
        "## Commands that are no action", "", "| Command | Who is checked |\n|---|---|", *[f"| `{a}` | {b} |" for a, b in COMMANDS], "",
        "## Files that look at the caller", "",
        "By text search, tests left out. Marked * when a rule above comes from it; the others were read by hand.", "",
        *[f"- `{f}`{' *' if f in named else ''}" for f in files], "",
    ]
    (HERE / "map.md").write_text("\n".join(out))
    print(out[4], out[8], f"{len(files)} files look at the caller", sep="\n")


main()
