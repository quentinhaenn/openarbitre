#!/usr/bin/env python3
"""Variants B and C of the local narration experiment (docs/experiments/narration-local-2026-12-21.md).
Usage: compact.py <report.json> <pr.json|-> <head> <out-prefix> [--context]
Writes <prefix>.units.json (code-owned facts, rendered by render.py) and <prefix>.user.txt (what the model sees).
The model never sees counters, states or real ids: code keeps them (units.json) and renders them."""
import json, re, subprocess, sys, collections

def sh(*a):
    return subprocess.run(a, capture_output=True, text=True).stdout

def leaf(sym):  # crates/x/y.rs::A::b -> b
    return sym.rsplit("::", 1)[-1]

def build_units(j):
    r, c = j["report"], j["comparison"]
    obs = {o["id"]: o for o in c["observations"]}
    addressed = {i for d in r["decisions"] for i in d["observations"]}
    units, mods = [], []
    for d in r["decisions"]:
        o = obs.get(d["observations"][0]) if d["observations"] else None
        kind = o["kind"] if o else "decision"
        if kind == "module":
            mods.append(d); continue
        units.append({"kind": kind, "label": {"config": "configuration ajoutée", "public-api": "API publique modifiée"}.get(kind, kind),
                      "subject": (d["evidence"][0]["path"] if d["evidence"] else d["after"]["text"].split(" of ")[-1].split(":")[0].split()[-1]),
                      "facts": d["after"]["text"], "ids": [d["id"]] + d["observations"],
                      "rationale": d["rationale"], "importance": d["importance"]})
    if mods:
        units.insert(0, {"kind": "module", "label": "modules créés", "subject": ", ".join(m["after"]["text"].replace("creates module ", "") for m in mods),
                         "facts": f"{len(mods)} module(s) créé(s)", "ids": [m["id"] for m in mods] + [i for m in mods for i in m["observations"]], "rationale": mods[0]["rationale"], "importance": "mixed"})
    for o in c["observations"]:
        if o["id"] not in addressed and o["kind"] in ("law-changed", "test-removed"):
            units.append({"kind": o["kind"], "label": {"law-changed": "fichier de loi modifié", "test-removed": "test supprimé"}[o["kind"]],
                          "subject": o["text"], "facts": o["text"], "ids": [o["id"]], "rationale": "n/a", "importance": ""})
    byfile = collections.defaultdict(list)  # impact observations grouped by file
    for o in c["observations"]:
        if o["kind"] in ("callers", "tests"):
            sym = o["evidence"][0]["claim"] if False else re.match(r"(\S+) changed", o["text"]).group(1)
            n = int(re.search(r": (\d+) untouched", o["text"]).group(1))
            byfile[sym.split("::")[0]].append((o["kind"], sym, n, o["id"]))
    for f, L in byfile.items():
        syms = collections.OrderedDict()
        for k, s, n, i in L:
            syms.setdefault(s, {"callers": 0, "tests": 0, "ids": []})[k] = n; syms[s]["ids"].append(i)
        top = sorted(syms.items(), key=lambda kv: -(kv[1]["callers"] + kv[1]["tests"]))
        units.append({"kind": "impact", "label": "appelants et tests non modifiés des symboles changés", "subject": f,
                      "symbols": [{"name": leaf(s), "full": s, **v} for s, v in top], "facts": "", "ids": [i for _, v in top for i in v["ids"]],
                      "rationale": "n/a", "importance": ""})
    ev = {d["id"]: [e["path"] for e in d["evidence"]] for d in r["decisions"]}
    un = set(r["unaddressed"])
    for i, u in enumerate(units, 1):
        u["ref"] = f"u{i}"
        u["paths"] = sorted({p for k in u["ids"] for p in ev.get(k, [])} | ({u["subject"]} if u["kind"] == "impact" else set()))
        u["blocks"] = {b: v for b, v in r["block_states"].items() if b.split("#")[0] in u["paths"]}
        oids = [k for k in u["ids"] if k.startswith("o-")]
        u["obs_unaddressed"], u["obs_total"] = sum(k in un for k in oids), len(oids)
    return units

def model_view(u):
    s = f'{u["ref"]} | {u["label"]} | {u["subject"]}'
    if u["kind"] == "impact":
        s += " | symboles: " + ", ".join(x["name"] for x in u["symbols"][:12])
    return s

def story_need(n):
    t = open(f".ctdd/stories/ST-{n}/01_story.md").read()
    m = re.search(r"## Need\n(.*?)(?=\n## )", t, re.S)
    need = m.group(1).strip()[:1500] if m else ""
    ac = re.search(r"## Acceptance criteria\n(.*?)(?=\n## )", t, re.S) if n == "215" else None
    return need + ("\nAcceptance criteria:\n" + ac.group(1).strip()[:1500] if ac else "")

def context(pr, head, units, story):
    ctx = collections.OrderedDict()
    body = pr["body"].replace("🤖 Generated with [Claude Code](https://claude.com/claude-code)", "").strip()
    cut = f"\n[truncated: {len(body) - 4000} more characters not shown]" if len(body) > 4000 else ""
    ctx["pr-body"] = f'PR title: {pr["title"]}\n{body[:4000]}{cut}'
    cs = [c["messageHeadline"] for c in pr["commits"] if not c["messageHeadline"].startswith("Merge")]
    ctx["commits"] = "\n".join("- " + h for h in cs[:30]) + (f"\n(+{len(cs) - 30} more not shown)" if len(cs) > 30 else "")
    if story: ctx["story"] = story
    kw = set()
    for u in units:
        for w in re.split(r"[^A-Za-z0-9_]+", u["subject"]):
            if len(w) >= 5 and w not in {"crates", "agents", "anvil", "rust", "wiring", "tests", "diff", "analyzers"}: kw.add(w)
    n = re.search(r"ST-(\d+)", pr["title"]).group(1)
    try: rows = [l for l in open(f"docs/contract/ST-{n}.md") if l.startswith("|")]
    except FileNotFoundError: rows = []
    sc = sorted(((sum(1 for w in kw if re.search(r"\b" + re.escape(w) + r"\b", l)), l) for l in rows), key=lambda x: -x[0])
    for i, (s, l) in enumerate([x for x in sc if x[0] > 0][:6], 1):
        ctx[f"spec-{i}"] = f"docs/contract/ST-{n}.md row: " + l.strip()[:450]
    ex = 0
    for u in units:  # strictly necessary: definition lines of the 2 biggest impact symbols, or the public-api range
        if ex >= 2: break
        if u["kind"] == "impact":
            nm = next((x["name"] for x in u["symbols"] if f"`{x['name']}`" in pr["body"]), u["symbols"][0]["name"]); path = u["subject"]
            for ln, line in enumerate(sh("git", "show", f"{head}:{path}").splitlines(), 1):
                if re.search(r"\b(fn|struct|enum|trait)\s+" + re.escape(nm) + r"\b", line):
                    txt = "\n".join(sh("git", "show", f"{head}:{path}").splitlines()[ln - 1: ln + 9])
                    ex += 1; ctx[f"code-{ex}"] = f"{path} line {ln}:\n{txt}"; break
    return ctx

if __name__ == "__main__":
    rep, prj, head, pre = sys.argv[1:5]
    j = json.load(open(rep))["data"]; r = j["report"]
    units = build_units(j)
    pr = json.load(open(prj)) if prj != "-" else None
    ctx = {}
    if "--context" in sys.argv:
        n = re.search(r"ST-(\d+)", pr["title"]).group(1)
        ctx = context(pr, head, units, story_need(n))
    res, fr = r["residuals"], r["residuals"]["fragments"]
    expl = sorted(k for k, v in r["block_states"].items() if v == "explained")
    unexpl = sorted(k for k, v in r["block_states"].items() if v == "unexplained")
    facts = {"pr": f'{r["repo"]}#{r["pr"]}', "profile": r["profile"], "status": r["status"], "decisions": len(r["decisions"]),
             "observations": len(j["comparison"]["observations"]), "unaddressed": len(r["unaddressed"]),
             "blocks": res["blocks"], "explained_blocks": expl, "unexplained_blocks": unexpl, "fragments": fr,
             "limits": collections.Counter(l["code"] for l in r["limits"]),
             "unreadable_files": [l["text"] for l in r["limits"] if l["code"] == "file_unreadable"],
             "rationales": dict(collections.Counter(d["rationale"] for d in r["decisions"]))}
    json.dump({"facts": facts, "units": units, "context": ctx}, open(pre + ".units.json", "w"), ensure_ascii=False, indent=1)
    txt = f'Pull request {facts["pr"]}. Units to narrate (ref | kind | subject):\n' + "\n".join(model_view(u) for u in units)
    if ctx:
        txt += "\n\nContext written by humans (not computed by the tool). Each block has a source id:\n" + "\n".join(f"[{k}]\n{v}" for k, v in ctx.items())
    open(pre + ".user.txt", "w").write(txt)
    print(f"units={len(units)} user_bytes={len(txt.encode())} context={list(ctx)}")
