#!/usr/bin/env python3
"""Narration input from a `diff report --json` document, ST-207 data policy applied by hand.
Usage: build_input.py <report.json> <out.json>. Sends ids, texts, paths, line ranges: no file content, no fragment lists."""
import json, sys
DENY_COMP = {".git", ".claude", ".ssh", ".gnupg", ".aws", ".env"}
KEYS = {"id_rsa", "id_ed25519", "id_ecdsa", "id_dsa"}
DENY_NAMES = {"secrets.toml", "secrets.json", "secrets.yaml", "secrets.yml", "credentials", "credentials.json", ".netrc", ".npmrc", ".pypirc"}
DENY_SUF = (".pem", ".key", ".p12", ".pfx", ".keystore", ".jsonl")
withheld = []
def path_invalid(p):  # RG-ST207-18
    return (not p) or p[0] in "/~" or "\\" in p or "\0" in p or p[1:2] == ":" or ".." in p.split("/")
def excluded(p):      # RG-ST207-22
    p = p.lower(); base = p.rsplit("/", 1)[-1]
    return (any(c in DENY_COMP for c in p.split("/")) or base.startswith(".env")
        or (base[:-4] if base.endswith(".pub") else base) in KEYS or base in DENY_NAMES
        or base.endswith(DENY_SUF) or "transcript" in base)
def ok(p, what):
    if p is None: return True
    if path_invalid(p) or excluded(p):
        withheld.append({"what": what, "path": p}); return False
    return True
def ev(e):
    if not ok(e.get("path"), "evidence"): return None
    r = e.get("range") or {}
    return {"path": e.get("path"), "lines": f'{r.get("start")}-{r.get("end")}', "role": e.get("role"), "claim": e.get("claim")}
def evs(L, cap=5):
    out = [x for x in map(ev, L) if x]
    return out[:cap] + ([{"more": len(out) - cap}] if len(out) > cap else [])
j = json.load(open(sys.argv[1]))["data"]; r, c = j["report"], j["comparison"]
decs = []
for d in r["decisions"]:
    if not any(ok(e.get("path"), "decision") for e in d["evidence"]) and d["evidence"]: continue
    decs.append({"id": d["id"], "category": d["category"], "importance": d["importance"], "before": d["before"]["text"], "after": d["after"]["text"],
      "rationale": d["rationale"], "questions": d["questions"], "risks": d["risks"], "observations": d["observations"], "evidence": evs(d["evidence"])})
obs = []
for o in c["observations"]:
    obs.append({"id": o["id"], "kind": o["kind"], "analyzer": o["analyzer"], "text": o["text"], "evidence": evs(o["evidence"], 3)})
unexpl = sorted(k for k, v in r["block_states"].items() if v == "unexplained" and ok(k.split("#")[0], "block"))
doc = {"pr": {"repo": r["repo"], "number": r["pr"]}, "status": r["status"], "profile": r["profile"],
  "counts": {"decisions": len(decs), "observations": len(obs), "unaddressed_observations": len(r["unaddressed"]), "blocks_unexplained": r["residuals"]["blocks"]["unexplained"],
             "blocks_explained": r["residuals"]["blocks"]["explained"], "fragments_total": r["residuals"]["fragments"]["total"], "fragments_cited": r["residuals"]["fragments"]["cited"]},
  "decisions": decs, "observations": obs, "unaddressed": r["unaddressed"],
  "limits": [{"id": f"lim-{i+1}", "code": l["code"], "text": l["text"]} for i, l in enumerate(r["limits"])],
  "unexplained_blocks": [{"id": f"b:{k}"} for k in unexpl[:40]] + ([{"more": len(unexpl) - 40}] if len(unexpl) > 40 else [])}
s = json.dumps(doc, ensure_ascii=False, indent=1)
open(sys.argv[2], "w", encoding="utf-8").write(s)
print(f"bytes={len(s.encode())} decisions={len(decs)} obs={len(obs)} withheld={withheld}")
