#!/usr/bin/env bash
# Re-shoot the annotated journey screenshots (1440x960, Light theme). Needs the prototype running (see ../README.md).
set -euo pipefail
cd "$(dirname "$0")"
CHROME="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
shot() { # name hash
  local prof; prof=$(mktemp -d)
  "$CHROME" --headless=new --disable-gpu --user-data-dir="$prof" --hide-scrollbars --virtual-time-budget=9000 \
    --window-size=1440,960 --screenshot="$PWD/$1.png" "http://127.0.0.1:15173/#theme=light&$2" >/dev/null 2>&1
  rm -rf "$prof"; echo "$1.png"
}
shot 01a-overview          "ann=kpis,agent,projects"
shot 01b-project-needs-you "p=bulq-app&ann=orch,strip,needs,row1"
shot 01c-decide            "p=bulq-app&g=2&ann=risk,also,impact,actions,command,why,session,knowledge"
shot 02a-critical-touch-id "p=bulq-app&g=0&tid=1&ann=touchid"
shot 02b-unknown-outcome   "p=bulq-app&g=0&rs=unknown&ann=actions"
shot 03a-session-waits     "p=bulq-app&s=s2&ann=tabs,state,log"
shot 03b-answer-decision   "p=docs-site&g=1&ann=actions,options,why"
shot 04-reorganize-day     "page=today&ann=capacity,slipped,filters,list,calendar"
shot 04b-push-overflow     "page=today&push=1&ann=push"
shot 05a-pr-merge          "page=prs&pr=215&ann=window,decisions,rules,checks,mergestate,merge,hand"
shot 05b-pr-window-open    "page=prs&pr=215&win=1&ann=window,merge"
shot 05c-pr-agent-merge    "page=prs&pr=212&ann=mergestate"
shot 06-plan-review        "p=search-api&page=story&story=SA-9&ann=steps,plan,approve,tasks"
shot 07a-stale-request     "p=bulq-app&g=3&ann=command,actions"
shot 07b-service-down      "p=bulq-app&sim=down"
shot 08-capture-friction   "p=bulq-app&cap=1&ann=where,capture"
shot 09-progress           "p=openarbitre&page=progress&ann=waiting,stories"
shot 10a-subgestures-pinned "p=openarbitre&ticks=c-oa-0,c-oa-1,c-oa-2&ann=pin,pinned"
shot 10b-subgestures-panel  "p=openarbitre&g=0&ticks=c-oa-0,c-oa-1,c-oa-2&ann=checklist"
./gallery.py
