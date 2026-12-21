#!/usr/bin/env python3
"""Tables and the side-by-side reading page from run results. Usage: evaluate.py <inputs-dir> <out-dir> <html> <metrics.md> [judgments.json]
Haiku narrations are parsed from docs/experiments/narration-2026-12-21.md (the #559 results, no new call)."""
import glob, html, json, os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import render
d, out, htmlp, mdp = sys.argv[1:5]
judg = json.load(open(sys.argv[5])) if len(sys.argv) > 5 else {}
PRS = ["505", "549", "539"]; NAMES = {"505": "#505 (métier)", "549": "#549 (architecture)", "539": "#539 (maintenance)"}

def haiku():
    t = open(os.path.join(HERE, "../../../docs/experiments/narration-2026-12-21.md")).read(); res = {}
    for n in PRS:
        m = re.search(rf"### #{n} \([a-z]+\), narration verbatim(.*?)(?=\n### #|\n## )", t, re.S)
        secs = {}
        for name, body in re.findall(r"\*\*(summary|consequences|uncertainties)\*\*\n(.*?)(?=\n\*\*|\Z)", m.group(1), re.S):
            secs[name] = [l[2:].strip() for l in body.splitlines() if l.startswith("> -")]
        res[n] = secs
    return res

def a_text(ans):
    return "\n".join(f"## {k}\n" + "\n".join("- " + s for s in ans.get(k, [])) for k in ("summary", "consequences", "uncertainties"))

runs = {}
for f in sorted(glob.glob(out + "/runs/*-cold.json")) + sorted(glob.glob(out + "/runs/*-warm.json")):
    r = json.load(open(f)); runs[(re.match(r".*/(4b|8b)-", f).group(1), r["v"], r["n"], r["phase"])] = r
rows, cards = [], {}
for (m, v, n, ph), r in sorted(runs.items()):
    if ph != "cold": continue
    w = runs.get((m, v, n, "warm")); body, extra = "", ""
    try:
        ans = json.loads(r["content"])
        if v == "A":
            body = a_text(ans); import subprocess, tempfile
            with tempfile.TemporaryDirectory() as td:
                json.dump({"stdout": json.dumps({"structured_output": ans})}, open(td + "/o.json", "w"))
                extra = subprocess.run(["python3", "-I", HERE + "/../verify.py", f"{d}/A{n}.json", td + "/o.json"], capture_output=True, text=True).stdout.splitlines()[-1]
        else:
            body, meta = render.render(json.load(open(f"{d}/{v}{n}.units.json")), ans, v)
            extra = f'dropped={len(meta["dropped"])} missing_units={meta["missing_units"]}'
    except Exception as e: body = f"(no usable answer: {r['error'] or e})"
    mon, ini = r["monitor"], r.get("initial", {})
    rows.append(f"| {m} | {v} {n} | {ini.get('level')} / {ini.get('swap_mb')} / {ini.get('claude_procs')} | {r['plan']['num_ctx']} | {r['prompt_eval_count']} (est {r['plan']['est_tokens']}) | {r['eval_count']} | "
                f"{r['wall_s']} / {('aborted ' if w and w['error'] else '') + str(w['wall_s']) if w else '-'} | {r['load_s']:.1f} | {r['tok_per_s']} | {mon['max_ollama_rss_mb']} | {r['ps'].splitlines()[-1].split()[2:4] if 'GB' in r['ps'] else '-'} | "
                f"{mon['max_pressure_level']} / {mon['swap_max_mb']:.0f} | {mon['max_load1']} | {r['done_reason']} {r['error'] or ''} | {extra} |")
    cards[(m, v, n)] = (body, r, extra)
hdr = ("| Model | Variant, PR | Start: level / swap MB / claude procs | `num_ctx` | Prompt tokens | Output tokens | Wall cold / warm s | Load s | tok/s | RSS peak MB | `ollama ps` size | Peak level / swap MB | Peak load | End | Gate checks |\n"
       "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n")
open(mdp, "w").write(hdr + "\n".join(rows) + "\n")

H = haiku()
def md2html(t):
    o = []
    for l in t.splitlines():
        e = html.escape(l)
        e = re.sub(r"\*\*(.+?)\*\*", r"<b>\1</b>", e); e = re.sub(r"`(.+?)`", r"<code>\1</code>", e)
        o.append(f"<h4>{e[3:]}</h4>" if l.startswith("## ") else f"<h3>{e[2:]}</h3>" if l.startswith("# ") else f"<p class=b>{e[2:]}</p>" if l.startswith("- ") else f"<p class=s>{e.strip()}</p>" if l.startswith("  ") else f"<p>{e}</p>" if e else "")
    return "\n".join(o)
page = ["<!doctype html><meta charset=utf-8><title>Narration locale, 2026-12-21</title><style>body{font:14px/1.45 system-ui;margin:1em;color:#222}.g{display:flex;gap:10px;overflow-x:auto;align-items:flex-start}.c{flex:0 0 420px;border:1px solid #bbb;padding:8px;border-radius:6px}.c h2{font-size:15px;margin:0 0 4px}.m{font:11px monospace;color:#555;border-top:1px dashed #bbb;margin-top:6px;padding-top:4px}p{margin:3px 0}.b{margin-left:12px}.s{margin-left:24px;color:#666;font-size:12px}h3{font-size:14px}h4{font-size:13px;margin:8px 0 2px}code{background:#eee}</style><h1>Narrations côte à côte</h1><p>Haiku (résultats #559, aucun nouvel appel), Qwen3 4B et 8B en local. A: entrée Haiku; B: entrée compactée; C: B plus contexte humain. Pour B et C, les chiffres, états et identifiants sont écrits par le code, pas par le modèle. Texte tel que généré.</p>"]
for n in PRS:
    page.append(f"<h2>{NAMES[n]}</h2><div class=g>")
    hh = H[n]; page.append("<div class=c><h2>Haiku (A, #559)</h2>" + md2html(a_text(hh)) + "<div class=m>coût CLI estimé: 0,004 à 0,010 USD; quota abonnement: non observable; équivalent API: inconnu</div></div>")
    for (m, v, nn), (body, r, extra) in sorted(cards.items(), key=lambda kv: (kv[0][1], kv[0][0])):
        if nn != n: continue
        j = judg.get(f"{m}-{v}{n}", "")
        page.append(f"<div class=c><h2>Qwen3 {m.upper()} · variante {v}</h2>{md2html(body)}<div class=m>prompt {r['prompt_eval_count']} tok, sortie {r['eval_count']} tok, {r['tok_per_s']} tok/s, froid {r['wall_s']} s, mémoire modèle {r['monitor']['max_ollama_rss_mb']} Mo RSS; départ: niveau {r.get('initial',{}).get('level')}, swap {r.get('initial',{}).get('swap_mb')} Mo, {r.get('initial',{}).get('claude_procs')} processus claude; contrôles: {html.escape(extra)}</div>" + (f"<div class=m><b>Jugement:</b> {html.escape(j)}</div>" if j else "") + "</div>")
    page.append("</div>")
open(htmlp, "w").write("\n".join(page))
print(f"{len(rows)} cold trials, tables and page written")
