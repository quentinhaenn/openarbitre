# ST-45 throwaway interface prototype (never merged)

Open: http://127.0.0.1:15173 (Vite, desktop layout). Vite proxies `/api` to a temporary `arbitre serve` on port 18406.

v3: Tailwind CSS, Radix (drawer, popovers), dnd-kit (Today), xterm.js (terminal dock, fake shell), lucide icons, local fonts (@fontsource). Themes switch by remapping the palette variables (`ui/src/index.css`).

Real data: requests from agents (`agents.gesture.list/show`) and your own tasks (`plan.list`), polled every 3 s. Project = the repo name given at deposit.
C-TDD progress of the `openarbitre` project is a real snapshot of this repo: `prototype/ctdd_snapshot.py` reads `.ctdd/stories/*/state.json`, the ST-41 branch and `gh pr list` into `ui/src/progress.json` (rerun it to refresh).
Stubbed: orchestrators and their chats, terminals (no PTY), the other projects' progress, global notes, every action (authorize, refuse, answer, defer, merge, hand to an agent), Touch ID / presence window, sessions, pull requests, knowledge notes, my-agent chat, notifications, calendar events, settings and the file editor.

The URL hash is the navigation state (browser Back works): `p`, `page` (also `story`), `story=<id>`, `note=<id>`, `gid=<request id>`, `ses=<session id>`, `pr=<number>`. Press F anywhere to note a friction (Inbox). Plan tasks of openarbitre stories come from their real `04_plan.md` (done when the story's PR is merged).

Deep links (for screenshots): `#p=<project>&page=today|prs|knowledge|progress|settings&g=<rank>&s=<session id>&theme=light|tokyo|dracula|solarized&term=1` (term opens a terminal from the drawer), e.g. `#p=bulq-app&g=0` opens the top request of bulq-app in its drawer. Headless capture: `"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --window-size=1440,960 --virtual-time-budget=8000 --screenshot=out.png "http://127.0.0.1:15173/#p=bulq-app"`.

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

Wireframe deliverable (annotated screenshots, plain words, notifications): `prototype/wireframe/` (re-shoot with `prototype/wireframe/shoot.sh`).
