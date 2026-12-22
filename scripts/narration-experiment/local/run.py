#!/usr/bin/env python3
"""Local narration run (docs/experiments/narration-local-2026-12-21.md). Standard library only; run with python3 -I.
Usage: run.py <inputs-dir> <out-dir> [--dry-run] [--pull] [--only B,C,A]
Starts `ollama serve` in the foreground of this script (127.0.0.1, no cloud, one slot), stops it at the end.
Inputs: A<n>.json, B<n>.user.txt/.units.json, C<n>.user.txt/.units.json for n in 505 549 539."""
import json, os, re, signal, socket, subprocess, sys, threading, time, urllib.request
HERE = os.path.dirname(os.path.abspath(__file__)); EXP = os.path.dirname(HERE)
TAG = "qwen3:8b-q4_K_M"          # set per block in main()
HOST = "127.0.0.1:11434"; URL = "http://" + HOST
PRS = ["539", "549", "505"]; NUM_PREDICT = {"A": 2500, "B": 1500, "C": 1800, "D": 2500}; MAX_CTX = 40960
KV_PER_TOKEN = 36 * 8 * 128 * 2 * 2   # layers * kv heads * head dim * (K,V) * f16 bytes; re-read from `ollama show` at run time
OPTS = {"temperature": 0.3, "seed": 1}
SWAP_ABORT_MB = 1024

def sh(*a, **k): return subprocess.run(a, capture_output=True, text=True, **k).stdout.strip()
def level(): return int(sh("sysctl", "-n", "kern.memorystatus_vm_pressure_level") or 0)   # 1 normal, 2 warn, 4 critical
def swap_mb():
    m = re.search(r"used = ([\d.]+)M", sh("sysctl", "-n", "vm.swapusage")); return float(m.group(1)) if m else -1
def free_pct():
    m = re.search(r"free percentage: (\d+)%", sh("memory_pressure")); return int(m.group(1)) if m else -1
def cargo_running(): return subprocess.run(["pgrep", "-x", "rustc|cargo|cargo-nextest"], capture_output=True).returncode == 0
def ollama_rss_mb():
    t = 0
    for l in sh("ps", "-axo", "rss=,comm=").splitlines():
        if "ollama" in l: t += int(l.split()[0])
    return t / 1024
def load(): return os.getloadavg()[0]

def schema(v):
    if v == "A": return json.load(open(EXP + "/schema.json"))
    refs = {"type": "string"}
    s = {"type": "object", "additionalProperties": False, "required": ["summary", "units", "interpretations"], "properties": {
        "summary": {"type": "array", "maxItems": 3, "items": {"type": "string", "maxLength": 300}},
        "units": {"type": "array", "items": {"type": "object", "additionalProperties": False, "required": ["ref", "text"], "properties": {"ref": refs, "text": {"type": "string", "maxLength": 300}}}},
        "interpretations": {"type": "array", "maxItems": 3, "items": {"type": "object", "additionalProperties": False, "required": ["type", "refs", "text"], "properties": {
            "type": {"enum": ["hypothese", "risque", "question"]}, "refs": {"type": "array", "items": refs}, "text": {"type": "string", "maxLength": 300}}}}}}
    return s

def d_schema(data):
    refs = [u["ref"] for u in data["units"]] + list(data["elements"])
    return {"type": "object", "additionalProperties": False, "required": ["summary", "items"], "properties": {
        "summary": {"type": "array", "maxItems": 3, "items": {"type": "string", "maxLength": 400}},
        "items": {"type": "array", "items": {"type": "object", "additionalProperties": False, "required": ["ref", "text"],
                  "properties": {"ref": {"enum": refs}, "text": {"type": "string", "maxLength": 450}}}}}}

def with_enums(s, v, data):  # refs and sources constrained to ids that exist: an invented ref cannot be generated
    if v == "A": return s
    s = json.loads(json.dumps(s)); refs = [u["ref"] for u in data["units"]]
    p = s["properties"]; p["units"]["items"]["properties"]["ref"] = {"enum": refs}; p["interpretations"]["items"]["properties"]["refs"]["items"] = {"enum": refs}
    if v == "C":
        p["purpose"] = {"type": "array", "maxItems": 4, "items": {"type": "object", "additionalProperties": False, "required": ["source", "text"],
                        "properties": {"source": {"enum": list(data["context"])}, "text": {"type": "string", "maxLength": 300}}}}
        s["required"].append("purpose")
    return s

def build(v, n, d):
    """-> (system, user, schema, units-data)"""
    if v == "A":
        return open(EXP + "/prompt.txt").read().strip(), open(f"{d}/A{n}.json", encoding="utf-8").read(), schema("A"), None
    data = json.load(open(f"{d}/{v}{n}.units.json"))
    if v == "D": return open(HERE + "/prompt_d.txt").read().strip(), open(f"{d}/D{n}.user.txt", encoding="utf-8").read(), d_schema(data), data
    sysm = open(HERE + "/prompt_bc.txt").read().strip() + ("\n" + open(HERE + "/prompt_c_extra.txt").read().strip() if v == "C" else "")
    return sysm, open(f"{d}/{v}{n}.user.txt", encoding="utf-8").read(), with_enums(schema(v), v, data), data

def est_tokens(*texts): return int(sum(len(t.encode()) for t in texts) / 2.2) + 64   # deliberately high: bytes/2.2
def plan(v, n, d):
    sysm, user, sc, data = build(v, n, d)
    est = est_tokens(sysm, user, json.dumps(sc)); need = est + NUM_PREDICT[v]
    ctx = max(4096, -(-need // 1024) * 1024)
    return {"v": v, "n": n, "bytes": len((sysm + user).encode()), "est_tokens": est, "num_predict": NUM_PREDICT[v], "num_ctx": ctx,
            "fits": ctx <= MAX_CTX, "kv_gib": round(ctx * KV_PER_TOKEN / 2**30, 2)}

class Monitor(threading.Thread):
    def __init__(self, base_swap):
        super().__init__(daemon=True); self.stop = threading.Event(); self.abort = None; self.base = base_swap
        self.max_level = 1; self.max_swap = base_swap; self.max_rss = 0; self.max_load = 0; self.cargo = False; self.min_free = 100; self.n = 0
    def run(self):
        k = 0
        while not self.stop.wait(2):
            k += 1; self.n += 1
            lv, sw = level(), swap_mb()
            self.max_level = max(self.max_level, lv); self.max_swap = max(self.max_swap, sw)
            self.max_rss = max(self.max_rss, ollama_rss_mb()); self.max_load = max(self.max_load, load()); self.cargo |= cargo_running()
            if k % 5 == 0: self.min_free = min(self.min_free, free_pct())
            if lv >= 2: self.abort = f"memory pressure level {lv}"
            elif sw - self.base > SWAP_ABORT_MB: self.abort = f"swap grew {sw - self.base:.0f} MB"
    def summary(self):
        return {"max_pressure_level": self.max_level, "swap_start_mb": self.base, "swap_max_mb": self.max_swap, "max_ollama_rss_mb": round(self.max_rss),
                "max_load1": round(self.max_load, 2), "cargo_seen_running": self.cargo, "min_free_pct": self.min_free, "samples": self.n, "abort": self.abort}

def post(path, body, timeout=60):
    r = urllib.request.Request(URL + path, json.dumps(body).encode(), {"Content-Type": "application/json"})
    return urllib.request.urlopen(r, timeout=timeout)
def get(path): return json.load(urllib.request.urlopen(URL + path, timeout=30))
def unload(): 
    try: post("/api/generate", {"model": TAG, "keep_alive": 0}).read()
    except Exception as e: print("unload:", e)
def wait_ready(ok_when, what, limit=900):
    t0 = time.time()
    while not ok_when():
        if time.time() - t0 > limit: return False
        time.sleep(20)
    return True

def generate(v, n, d, p, nonce):
    sysm, user, sc, data = build(v, n, d)
    body = {"model": TAG, "stream": True, "think": False, "format": sc, "keep_alive": "10m",
            "options": {**OPTS, "num_ctx": p["num_ctx"], "num_predict": p["num_predict"]},
            "messages": [{"role": "system", "content": f"Run id: {nonce}.\n" + sysm}, {"role": "user", "content": user}]}
    mon = Monitor(swap_mb()); mon.start(); t0 = time.time(); content, last = "", {}; err = None
    try:
        resp = post("/api/chat", body, timeout=900)
        for line in resp:
            if mon.abort: resp.close(); err = "aborted: " + mon.abort; break
            c = json.loads(line); content += c.get("message", {}).get("content", ""); 
            if c.get("done"): last = c
            if time.time() - t0 > 1800: resp.close(); err = "deadline"; break
    except Exception as e: err = repr(e)
    wall = time.time() - t0; mon.stop.set(); mon.join()
    ps = sh("ollama", "ps"); psj = get("/api/ps")
    return {"v": v, "n": n, "nonce": nonce, "wall_s": round(wall, 2), "error": err, "content": content, "done_reason": last.get("done_reason"),
            "prompt_eval_count": last.get("prompt_eval_count"), "eval_count": last.get("eval_count"),
            "prompt_eval_s": (last.get("prompt_eval_duration") or 0) / 1e9, "eval_s": (last.get("eval_duration") or 0) / 1e9, "load_s": (last.get("load_duration") or 0) / 1e9,
            "total_s": (last.get("total_duration") or 0) / 1e9, "tok_per_s": round(last["eval_count"] / (last["eval_duration"] / 1e9), 2) if last.get("eval_duration") else None,
            "ps": ps, "ps_json": psj, "monitor": mon.summary(), "plan": p, "load_end": load(), "free_pct_end": free_pct()}

MODELS = {"4b": "qwen3:4b-q4_K_M", "8b": "qwen3:8b-q4_K_M"}   # the only two models the pilot authorised
BLOCKS = [("4b", ["B", "C"], PRS), ("8b", ["B", "C"], PRS), ("4b", ["A"], ["539", "549"]), ("8b", ["A"], ["539", "549"])]   # A on #505 not executable here
GATE_HOURS = 12

def claudes(): return int(sh("sh", "-c", "pgrep -x claude | wc -l") or 0)
def gate():
    """Pressure level 1 held 600 s (polled every 60 s) and at most 10 `claude` processes (pgrep -x claude); False after GATE_HOURS."""
    t0 = time.time(); since = None
    while time.time() - t0 < GATE_HOURS * 3600:
        if level() == 1 and claudes() <= 10:
            since = since or time.time()
            if time.time() - since >= 600: return True
        else: since = None
        time.sleep(60)
    return False

def serve(out):
    env = {**os.environ, "OLLAMA_HOST": HOST, "OLLAMA_NO_CLOUD": "1", "OLLAMA_NUM_PARALLEL": "1", "OLLAMA_MAX_LOADED_MODELS": "1", "OLLAMA_KEEP_ALIVE": "0"}
    log = open(out + "/serve.log", "ab"); srv = subprocess.Popen(["ollama", "serve"], env=env, stdout=log, stderr=log, start_new_session=True)
    for _ in range(60):
        try: get("/api/version"); return srv
        except Exception: time.sleep(1)
    srv.kill(); sys.exit("server did not start")

def stop(srv):
    try: unload()
    except Exception: pass
    sh("ollama", "stop", TAG); srv.terminate()
    try: srv.wait(20)
    except Exception: srv.kill()

def main():
    global TAG, BLOCKS
    d, out = sys.argv[1], sys.argv[2]; dry = "--dry-run" in sys.argv
    quick = "--d" in sys.argv   # variant D: one generation per model and PR, no hold, no warm series; guards unchanged
    if quick: BLOCKS = [("4b", ["D"], PRS), ("8b", ["D"], PRS)]
    os.makedirs(out + "/runs", exist_ok=True)
    plans = {(v, n): plan(v, n, d) for _, vs, ns in BLOCKS for v in vs for n in ns}
    for k, p in plans.items(): print(k, {x: p[x] for x in ("bytes", "est_tokens", "num_ctx", "kv_gib", "fits")})
    print("ollama on PATH:", sh("which", "ollama") or "no", "| pressure level:", level(), "| swap MB:", swap_mb(), "| claude procs:", claudes(), "| cargo running:", cargo_running(), "| load:", load())
    if dry:
        import render
        for (v, n), p in plans.items():
            if v == "D": render.render_d(json.load(open(f"{d}/D{n}.units.json")))
            elif v != "A": render.render(json.load(open(f"{d}/{v}{n}.units.json")), {"summary": [], "units": [], "interpretations": [], "purpose": []}, v)
        json.dump(list(plans.values()), open(out + "/plans.json", "w"), indent=1); print("dry run ok (no server, no model call)"); return
    if not socket.socket().connect_ex(("127.0.0.1", 11434)): sys.exit("port 11434 already served: refusing to run next to another server")
    for m, vs, ns in BLOCKS:
        TAG = MODELS[m]
        if not (wait_ready(lambda: level() == 1 and claudes() <= 10, "quick", 600) if quick else gate()):
            json.dump({"limit": f"gate not met within {GATE_HOURS} h, run stopped", "level": level(), "claude": claudes(), "swap_mb": swap_mb()}, open(f"{out}/runs/{m}-gate-limit.json", "w")); print("GATE NOT MET, stopping"); return
        srv = serve(out)
        try:
            show = json.loads(sh("curl", "-s", URL + "/api/show", "-d", json.dumps({"model": TAG})))
            json.dump({k: show.get(k) for k in ("details", "parameters", "model_info")}, open(f"{out}/show-{m}.json", "w"), indent=1)
            for v in vs:
                for n in ns:
                    p = plans[(v, n)]; base = f"{out}/runs/{m}-{v}{n}"
                    if os.path.exists(base + ("-cold.json" if quick else "-warm.json")): continue
                    if not p["fits"]: json.dump({"limit": "input does not fit MAX_CTX", "plan": p}, open(base + "-limit.json", "w")); continue
                    if not wait_ready(lambda: not cargo_running(), "cargo", 300 if quick else 3600) and not quick: print("cargo never idle"); continue
                    if level() != 1 and not gate(): print("gate lost"); return
                    for phase in (("cold",) if quick else ("cold", "warm")):
                        if phase == "cold": unload(); time.sleep(3)
                        init = {"level": level(), "swap_mb": swap_mb(), "claude_procs": claudes(), "free_pct": free_pct(), "load1": load()}
                        r = generate(v, n, d, p, phase); r.update(phase=phase, model=TAG, initial=init)
                        r["truncation_in_server_log"] = bool(re.search(r"truncated = [1-9]|truncating input", open(out + "/serve.log", errors="replace").read()[-200000:], re.I))
                        json.dump(r, open(f"{base}-{phase}.json", "w"), ensure_ascii=False, indent=1)
                        print(m, v, n, phase, r["wall_s"], r["prompt_eval_count"], r["eval_count"], r["tok_per_s"], r["error"], r["monitor"]["max_pressure_level"], flush=True)
                        unload() if phase == "warm" or quick or r["error"] else None
                        if r["error"]:
                            json.dump({"limit": r["error"], "plan": p}, open(base + "-limit.json", "w")); gate(); break
        finally:
            stop(srv); print("ollama processes left:", sh("pgrep", "-fl", "ollama") or "none", flush=True)

if __name__ == "__main__": sys.path.insert(0, HERE); main()
