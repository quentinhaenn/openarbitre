#!/usr/bin/env python3
"""Renders the narration of variants B and C: code owns counters, states, ids and evidence; the model owns the words.
Usage: render.py <units.json> <answer.json> -> prints the French document; also importable (render()).
A model sentence breaking a hard rule (digit, state word, unknown path) is dropped and counted, never edited."""
import json, re, sys

STATE = re.compile(r"expliqu|couvert|garanti|vérifi|verifi|testé|teste |résidu|résiduel|prouv|sécuris|sûr", re.I)
NUMWORD = re.compile(r"\b(deux|trois|quatre|cinq|six|sept|huit|neuf|dix|onze|douze|treize|quatorze|quinze|seize|vingt|trente|cent|mille|z[ée]ro)\b", re.I)
FILENAME = re.compile(r"\b[\w-]+\.(?:rs|toml|law|md|json|ts|tsx)\b")
PATHLIKE = re.compile(r"[\w.-]+(?:/[\w.-]+)+|\b\w+(?:::\w+)+\b")

def check(text, allowed_text, ctx_text):
    """Returns the rule broken by a model sentence, or None."""
    if STATE.search(text): return "state word"
    known = set(re.findall(r"\w*\d+\w*", ctx_text))
    for d in re.findall(r"\w*\d+\w*", text):
        if d not in known: return f"digit {d}"
    if NUMWORD.search(text): return "number word"
    for f in FILENAME.findall(text):
        if f not in allowed_text: return f"file name {f} not in this unit"
    for p in (x.rstrip(".,;:") for x in PATHLIKE.findall(text)):
        if p not in allowed_text and p not in ctx_text: return f"unknown path {p}"
    return None

def api_fr(t):  # "adds 22, removes 0, changes 1"
    m = re.search(r"adds (\d+), removes (\d+), changes (\d+)", t)
    if not m: return t
    a, r, c = map(int, m.groups())
    return f"{a} ajout{'s' * (a > 1)}, {r} suppression{'s' * (r > 1)}, {c} modification{'s' * (c > 1)}"

def unit_facts(u):
    f = []
    if u["kind"] == "public-api": f.append(api_fr(u["facts"]))
    elif u["kind"] == "module": f.append(u["facts"])
    if u["kind"] == "impact":
        s = ", ".join(f'{x["name"]} ({x["callers"]} appelants, {x["tests"]} tests)' for x in u["symbols"][:6])
        f.append(s + (f", et {len(u['symbols']) - 6} autres symboles" if len(u["symbols"]) > 6 else ""))
    if u["kind"] != "impact":
        f.append("raison déclarée dans le rapport : " + {"unknown": "inconnue"}.get(u["rationale"], u["rationale"]))
    if u["obs_total"]: f.append(f'{u["obs_unaddressed"]} observation(s) sur {u["obs_total"]} sans décision associée')
    if u["blocks"]:
        c = {}
        for v in u["blocks"].values(): c[v] = c.get(v, 0) + 1
        f.append("blocs : " + ", ".join(f"{n} {'expliqué(s)' if k == 'explained' else 'non expliqué(s)'}" for k, n in sorted(c.items())))
    return "; ".join(f)

def render(data, ans, variant):
    F, U, C = data["facts"], data["units"], data["context"]
    allowed = " ".join(u["subject"] + " " + " ".join(s["name"] for s in u.get("symbols", [])) for u in U)
    ctx = " ".join(C.values()); dropped = []
    def ok(txt, where, own=None):  # own: the unit's subject and symbols, so a sentence cannot name another unit's file
        why = check(txt, own or allowed, ctx if variant == "C" else "")
        if why: dropped.append((where, why, txt)); return False
        return True
    bl, fr = F["blocks"], F["fragments"]
    out = [f'# {F["pr"]} (profil {F["profile"]}, statut {F["status"]})', "", "## Chiffres du rapport (calculés par le code)",
           f'- {F["decisions"]} décisions, {F["observations"]} observations dont {F["unaddressed"]} sans décision associée.',
           f'- Blocs : {bl["explained"]} expliqués, {bl["unexplained"]} non expliqués. Fragments : {fr["cited"]} cités sur {fr["total"]}.',
           "- Limites : " + (", ".join(f"{k} ({v})" for k, v in F["limits"].items()) or "aucune") + ".",
           f'- Fichiers illisibles : {len(F["unreadable_files"])}' + (" (" + ", ".join(F["unreadable_files"]) + ")" if F["unreadable_files"] else "") + ".",
           "- Raison déclarée des décisions : " + (", ".join(f'{n} « {k} »' for k, n in F["rationales"].items()) or "sans décision") + ".", ""]
    out += ["## Résumé (rédigé par le modèle)"] + [f"- {s}" for s in ans.get("summary", []) if ok(s, "summary")] + [""]
    out += ["## Détail"]
    by = {x.get("ref"): x.get("text", "") for x in ans.get("units", [])}
    missing = 0
    for u in U:
        t = by.get(u["ref"], "")
        t = t if t and ok(t, u["ref"], u["subject"] + " " + " ".join(x["name"] for x in u.get("symbols", []))) else None
        missing += t is None
        out.append(f'- **{u["label"]}** : `{u["subject"]}` {"— " + t if t else "(pas de texte du modèle)"}')
        out.append(f'  - Fait (rapport) : {unit_facts(u)}. Réf : {", ".join(u["ids"][:3])}{"…" if len(u["ids"]) > 3 else ""}')
    if variant == "C":
        out += ["", "## Contexte déclaré (rédigé par le modèle, source humaine citée)"]
        out += [f'- {p["text"]} (source : {p["source"]})' for p in ans.get("purpose", []) if ok(p.get("text", ""), "purpose")]
    names = {"hypothese": "Hypothèse", "risque": "Risque", "question": "Question"}
    out += ["", "## Interprétations (modèle, non vérifiées)"]
    out += [f'- {names.get(i.get("type"), i.get("type"))} : {i["text"]} ({", ".join(i.get("refs", []))})' for i in ans.get("interpretations", []) if ok(i["text"], "interp")]
    return "\n".join(out), {"dropped": dropped, "missing_units": missing}

BLOCKS = [("before", "État avant le changement"), ("target", "État visé par le changement"), ("justification", "Justification déclarée"), ("unknown", "Inconnues et limites déclarées")]

def render_d(data, ans=None):
    """Variant D. ans=None: deterministic rendering (element texts quoted as written, French frame). Else the model's rephrasing."""
    F, U, E = data["facts"], data["units"], data["elements"]
    allowed = " ".join(u["subject"] + " " + " ".join(s["name"] for s in u.get("symbols", [])) for u in U) + " " + " ".join(e["text"] for e in E.values())
    ctx = " ".join(e["text"] for e in E.values()); dropped = []
    by = {i.get("ref"): i.get("text", "") for i in (ans or {}).get("items", [])}
    def say(ref, own):
        t = by.get(ref)
        if t:
            why = check(t, own, ctx)
            if why: dropped.append((ref, why, t)); return None
        return t
    bl, fr = F["blocks"], F["fragments"]
    out = [f'# {F["pr"]} — rendu {"déterministe, sans modèle" if ans is None else "reformulé par le modèle"} (préparation manuelle des blocs, voir la doc)', "",
           "## Faits observés (calculés par le code)",
           f'- {F["decisions"]} décisions, {F["observations"]} observations dont {F["unaddressed"]} sans décision associée.',
           f'- Blocs : {bl["explained"]} expliqués, {bl["unexplained"]} non expliqués. Fragments : {fr["cited"]} cités sur {fr["total"]}.',
           f'- Fichiers illisibles : {len(F["unreadable_files"])}.']
    if ans is not None:
        out += ["", "## En bref (modèle)"] + [f"- {x}" for x in ans.get("summary", []) if not check(x, allowed, ctx) or dropped.append(("summary", check(x, allowed, ctx), x))]
    for u in U:
        t = say(u["ref"], u["subject"] + " " + " ".join(x["name"] for x in u.get("symbols", [])))
        out.append(f'- **{u["label"]}** : `{u["subject"]}`' + (f" — {t}" if t else ""))
        out.append(f'  - Fait (rapport) : {unit_facts(u)}.')
    for k, title in BLOCKS:
        out += ["", f"## {title}"]
        for i, e in E.items():
            if e["block"] != k: continue
            t = say(i, e["text"]) if ans is not None else None
            out.append(f'- {t}' if t else f'- « {e["text"]} »')
            out.append(f'  - Source : {e["prov"]}' + ("" if t or ans is None else " (texte du modèle absent ou écarté: citation d'origine)"))
        if k == "unknown":
            if F["rationales"].get("unknown"): out.append(f'- Le rapport ne donne aucune raison pour {F["rationales"]["unknown"]} décision(s) (code).')
            else: out.append("- Le rapport ne contient aucune décision, donc aucune raison déclarée (code).")
            if F["unreadable_files"]: out.append(f'- Fichiers que l\'analyse n\'a pas pu lire : {", ".join(F["unreadable_files"])} (code).')
    return "\n".join(out), {"dropped": dropped}

if __name__ == "__main__":
    d = json.load(open(sys.argv[1])); a = json.load(open(sys.argv[2]))
    t, m = render(d, a, "C" if d["context"] else "B"); print(t); print("\n<!--", json.dumps(m, ensure_ascii=False), "-->")
