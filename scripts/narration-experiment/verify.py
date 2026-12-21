#!/usr/bin/env python3
"""Deterministic verifier. Usage: verify.py <input.json> <call-output.json>. Prints one line per sentence and a summary."""
import json, re, sys
inp_text = open(sys.argv[1], encoding="utf-8").read()
inp = json.loads(inp_text)
call = json.load(open(sys.argv[2]))
env = json.loads(call["stdout"])
ans = env.get("structured_output") or env.get("answer") or json.loads(env["result"])
ids = set(re.findall(r'"(?:id|ref)": "([^"]+)"', inp_text))
TAGS = {"fait", "interprétation"}
rows, bad = [], 0
for sec in ("summary", "consequences", "uncertainties"):
    for s in ans.get(sec, []):
        br = re.findall(r"\[([^\]]+)\]", s)
        tags = [b for b in br if b in TAGS]
        cites = [c.strip() for b in br if b not in TAGS for c in b.split(",")]
        prob = []
        if not cites: prob.append("no citation")
        prob += [f"unknown id {c}" for c in cites if c not in ids]
        if len(tags) != 1: prob.append(f"tags={tags}")
        if tags == ["fait"]:
            body = re.sub(r"\[[^\]]+\]", "", s)
            toks = set(re.findall(r"`([^`]+)`", body))
            toks |= set(re.findall(r"[\w.-]+(?:/[\w.-]+)+", body))      # paths
            toks |= set(re.findall(r"\b\w+(?:::\w+)+\b|\b[a-z]+_[a-z_0-9]+\b", body))  # symbols
            for t in toks:
                if t not in inp_text: prob.append(f"not in report: {t}")
            for n in set(re.findall(r"\b\d+\b", body)):
                if not re.search(r"(?<![\w.])" + n + r"(?![\w.])", inp_text): prob.append(f"number not in report: {n}")
        bad += bool(prob)
        rows.append((sec, bool(prob), prob, s))
for sec, b, prob, s in rows:
    print(("REJECT " if b else "ok     ") + f"[{sec}] {s}" + (f"\n        -> {'; '.join(prob)}" if b else ""))
print(f"sentences={len(rows)} rejected={bad}")
