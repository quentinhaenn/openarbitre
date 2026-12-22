#!/usr/bin/env python3
"""Variant D section: deterministic | 4B | 8B side by side per PR, appended to the reading page.
Usage: evaluate_d.py <inputs-dir> <out-dir> <page.html> <metrics-d.md> [judgments-d.json]"""
import html, json, os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import render
from evaluate_lib import md2html
d, out, page, mdp = sys.argv[1:5]; judg = json.load(open(sys.argv[5])) if len(sys.argv) > 5 else {}
rows = []; sec = ["<h1>Variante D: blocs séparés avec provenance (préparation MANUELLE), rendu déterministe contre reformulation par le modèle</h1><p><b>Les blocs avant, état visé, justification et inconnues ont été écrits à la main à partir des sources citées (corps de PR, story, spec): ce n'est pas automatisé.</b> Les faits observés et les inconnues du rapport sont produits par le code. Le modèle ne fait que reformuler en français courant.</p>"]
for n in ("505", "549", "539"):
    data = json.load(open(f"{d}/D{n}.units.json")); det, _ = render.render_d(data)
    sec.append(f"<h2>#{n}</h2><div class=g><div class=c><h2>Déterministe, sans modèle</h2>{md2html(det)}<div class=m>aucun calcul de modèle</div></div>")
    for m in ("4b", "8b"):
        f = f"{out}/runs/{m}-D{n}-cold.json"
        if not os.path.exists(f): continue
        r = json.load(open(f))
        try: txt, meta = render.render_d(data, json.loads(r["content"])); dr = len(meta["dropped"])
        except Exception as e: txt, dr = f"(pas de réponse exploitable: {r['error'] or e})", "-"
        mon, ini = r["monitor"], r.get("initial", {})
        rows.append(f"| {m} | D {n} | {ini.get('level')} / {ini.get('swap_mb')} / {ini.get('claude_procs')} | {r['plan']['num_ctx']} | {r['prompt_eval_count']} | {r['eval_count']} | {r['wall_s']} | {r['tok_per_s']} | {mon['max_ollama_rss_mb']} | {mon['max_pressure_level']} | {dr} | {r['done_reason']} {r['error'] or ''} |")
        j = judg.get(f"{m}-D{n}", "")
        sec.append(f"<div class=c><h2>Qwen3 {m.upper()} · reformulation</h2>{md2html(txt)}<div class=m>prompt {r['prompt_eval_count']} tok, sortie {r['eval_count']} tok, {r['tok_per_s']} tok/s, {r['wall_s']} s, RSS {mon['max_ollama_rss_mb']} Mo, niveau de pression max {mon['max_pressure_level']}, phrases écartées {dr}</div>" + (f"<div class=m><b>Jugement:</b> {html.escape(j)}</div>" if j else "") + "</div>")
    sec.append("</div>")
open(mdp, "w").write("| Model | Variant, PR | Start: level / swap MB / claude procs | `num_ctx` | Prompt tokens | Output tokens | Wall s | tok/s | RSS peak MB | Peak level | Dropped | End |\n|---|---|---|---|---|---|---|---|---|---|---|---|\n" + "\n".join(rows) + "\n")
t = open(page).read()
t = re.sub(r"<h1>Variante D.*", "", t, flags=re.S)
open(page, "w").write(t + "\n".join(sec) + "\n")
print(len(rows), "D trials")
