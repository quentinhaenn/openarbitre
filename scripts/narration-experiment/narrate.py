#!/usr/bin/env python3
"""One Haiku call through the Claude subscription (ST-207's argv, own prompt/schema). Usage: narrate.py <input.json> <out.json>"""
import json, os, subprocess, sys, time
here = os.path.dirname(os.path.abspath(__file__))
inp, out = sys.argv[1:3]
if os.environ.get("ANTHROPIC_API_KEY") or os.environ.get("ANTHROPIC_AUTH_TOKEN"):
    sys.exit("STOP: ANTHROPIC_* set")
data = open(inp, encoding="utf-8").read()
if len(data.encode()) > 200_000:  # MAX_REQUEST_BYTES (ST-207)
    sys.exit("STOP: request over 200000 bytes")
# Deviation from ST-207: the isolated env finds no login here (OAuth token is not exported), so the parent env is inherited, never ANTHROPIC_* (checked above).
env = dict(os.environ)
env.update({"CLAUDE_CODE_DISABLE_CLAUDE_MDS":"1","CLAUDE_CODE_DISABLE_AUTO_MEMORY":"1","ENABLE_CLAUDEAI_MCP_SERVERS":"false","CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC":"1","CLAUDE_CODE_MAX_RETRIES":"1","MAX_STRUCTURED_OUTPUT_RETRIES":"1","CLAUDE_CODE_MAX_OUTPUT_TOKENS":"65536"})
argv = ["claude","-p","--output-format","json","--json-schema",open(here+"/schema.json").read().strip(),
 "--system-prompt",open(here+"/prompt.txt").read().strip(),"--tools=","--restricted","--safe-mode",
 "--strict-mcp-config","--mcp-config",'{"mcpServers":{}}',"--permission-mode","dontAsk","--permission-prompts","none",
 "--disallowedTools","Bash,Edit,Write,Read,Glob,Grep,WebFetch,WebSearch,NotebookEdit,Task","--disable-slash-commands",
 "--no-session-persistence","--max-budget-usd","1.00","--model","haiku","--effort","medium"]
cwd = os.path.dirname(os.path.abspath(out))
t = time.time()
p = subprocess.run(argv, input=data, capture_output=True, text=True, env=env, cwd=cwd, timeout=120)
dt = time.time() - t
json.dump({"wall_s": round(dt,2), "exit": p.returncode, "stdout": p.stdout, "stderr": p.stderr[-2000:]}, open(out,"w"))
print("exit", p.returncode, "wall_s", round(dt,2))
