# ST-45 throwaway interface prototype (never merged)

Open: http://127.0.0.1:15173 (Vite, desktop layout). Vite proxies `/api` to a temporary `arbitre serve` on port 18406.

v2: Tailwind CSS, Radix (drawer, popovers), dnd-kit (Today), lucide icons.

Real data: requests from agents (`agents.gesture.list/show`) and your own tasks (`plan.list`), polled every 3 s. Project = the repo name given at deposit.
Stubbed: every action (authorize, refuse, answer, defer, merge, hand to an agent), Touch ID / presence window, sessions, pull requests, knowledge notes, my-agent chat, notifications, calendar events, settings and the file editor.

Deep links (for screenshots): `#p=<project>&page=today|prs|knowledge|settings&g=<rank>&s=<session id>`, e.g. `#p=bulq-app&g=0` opens the top request of bulq-app in its drawer. Headless capture: `"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --window-size=1440,960 --virtual-time-budget=8000 --screenshot=out.png "http://127.0.0.1:15173/#p=bulq-app"`.

All commands from the worktree root.

## Start

```sh
export PATH="$HOME/.cargo/bin:$PATH"; cargo build -p arbitre
prototype/seed.sh                      # (re)creates prototype/data; run it with serve stopped
export ARBITRE_STORE=$PWD/prototype/data/arbitre.db
nohup target/debug/arbitre serve --port 18406 > prototype/serve.log 2>&1 & echo $! > prototype/serve.pid
(cd prototype/ui && npm install && nohup npx vite --host 127.0.0.1 > ../vite.log 2>&1 & echo $! > ../vite.pid)
```

## Stop

```sh
kill $(cat prototype/serve.pid) $(cat prototype/vite.pid)
```

No launchd agent is installed; nothing outside this worktree is touched.
