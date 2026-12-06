import { useEffect, useMemo, useState } from 'react'

// THROWAWAY prototype for ST-45. Reads are real (/api), actions and everything marked "stub" are fake.

type G = {
  id: string; title: string; project: string; tool: string; form: string; category: string
  scope: string; command: string; object?: { kind: string; locator: string }
  options: string[]; steps: string[]; mine?: boolean; score: number; stub?: boolean
}
type Run = { state: 'running' | 'success' | 'failed' | 'refused'; text: string }

const api = async (a: string, input: object = {}) =>
  (await (await fetch(`/api/${a}?input=${encodeURIComponent(JSON.stringify(input))}`)).json()).data

const SCOPE_RISK: Record<string, [string, number, string]> = {
  production: ['HIGH risk: changes the live product', 100, 'high'],
  merge: ['MEDIUM risk: changes the main branch', 70, 'med'],
  preprod: ['LOW risk: test environment only', 40, 'low'],
  draft: ['LOW risk: draft, nothing is published', 20, 'low'],
}
const PRIO: Record<string, number> = { high: 30, normal: 10, low: 0 }
const TOOLS: Record<string, string> = { claude: 'Claude agent', codex: 'Codex agent' }

async function load(): Promise<G[]> {
  const [gl, pl] = await Promise.all([api('agents.gesture.list'), api('plan.list')])
  const agents: G[] = await Promise.all(
    (gl.gestures as { id: string; title: string; waiting: string }[]).map(async (g) => {
      const s = await api('agents.gesture.show', { id: g.id })
      const [riskText, sc] = s.scope ? SCOPE_RISK[s.scope] ?? ['', 30, ''] : ['', 30, '']
      const by = s.form === 'by_hand' ? 55 : s.form === 'decision' ? 50 : 0
      return {
        id: g.id, title: g.title, project: (s.copy as string).split('/').pop()!, tool: g.waiting.split(' ')[0],
        form: s.form, category: s.category, scope: s.scope ?? '', command: s.command ?? s.question ?? '',
        object: s.objects?.[0], options: (s.options ?? []).map((o: { key: string; label: string }) => `${o.key.toUpperCase()}: ${o.label}`), steps: s.steps ?? [],
        score: Math.max(sc, by) + (riskText ? 0 : 0),
      }
    }),
  )
  const mine: G[] = (pl.items as { id: string; title: string; priority: string; urgent?: boolean; due?: string }[])
    .filter((i) => !i.id.startsWith('g-'))
    .map((i) => ({
      id: i.id, title: i.title, project: 'No project', tool: 'me', form: 'mine', category: 'mine',
      scope: '', command: i.due ? `due ${i.due}` : '', options: [], steps: [], mine: true,
      score: PRIO[i.priority] + (i.urgent ? 60 : 0) + (i.due ? 15 : 0),
    }))
  return [...agents, ...mine].sort((a, b) => b.score - a.score)
}

const SESSIONS = [
  { p: 'bulq-app', name: 'login hotfix', st: 'Waiting for permission', note: 'wants to run ./deploy.sh' },
  { p: 'bulq-app', name: 'supplier filters', st: 'Working', note: 'writing tests' },
  { p: 'search-api', name: 'ranking change', st: 'Waiting for your answer', note: 'which boost value?' },
  { p: 'search-api', name: 'index migration', st: 'Idle', note: 'finished 20 min ago' },
  { p: 'docs-site', name: 'release notes', st: 'Working', note: 'reading the changelog' },
  { p: 'docs-site', name: 'search engine study', st: 'Stopped', note: 'stopped by you yesterday' },
]
const NOTES: Record<string, [string, string][]> = {
  'bulq-app': [['Supplier filters design', 'Filters are applied server side; the front only sends the query.'], ['Release rules', 'Hotfixes go to production only after a preprod check.']],
  'search-api': [['Ranking notes', 'Boost values are tuned on the 50-query benchmark.'], ['Index layout', 'One index per tenant, rebuilt nightly.']],
  'docs-site': [['Writing style', 'Short sentences, one idea each.'], ['Search options', 'Two candidates: built-in or hosted.']],
}
const PROJECTS = Object.keys(NOTES)
const NAV = ['Today', 'Merge', 'Sessions', 'Projects', 'My agent', 'Calendar', 'Settings'] as const
type Page = (typeof NAV)[number] | 'Knowledge'

export default function App() {
  const [gs, setGs] = useState<G[]>([])
  const [err, setErr] = useState('')
  const [page, setPage] = useState<Page>('Today')
  const [proj, setProj] = useState('')        // project filter / current project
  const [runs, setRuns] = useState<Record<string, Run>>({})
  const [toast, setToast] = useState('')
  const [bell, setBell] = useState(false)
  const [extra, setExtra] = useState<G[]>([])  // stub: gestures deposited from the prototype

  useEffect(() => {
    const t = () => load().then((g) => { setGs(g); setErr('') }).catch((e) => setErr(String(e)))
    t(); const i = setInterval(t, 3000); return () => clearInterval(i)
  }, [])
  const say = (m: string) => { setToast(m); setTimeout(() => setToast(''), 6000) }
  const all = useMemo(() => [...extra, ...gs].filter((g) => !runs[g.id] || runs[g.id].state === 'running').sort((a, b) => b.score - a.score), [gs, extra, runs])
  const goKnowledge = (p: string) => { setProj(p); setPage('Knowledge') }

  const act = (g: G, verb: string, detail = '') => {
    if (verb === 'refuse') { setRuns((r) => ({ ...r, [g.id]: { state: 'refused', text: 'Refused. The agent is told.' } })); return say(`STUB: refuse "${g.title}" (no presence needed)`) }
    say(`STUB: Touch ID window would be checked, then: ${verb} ${detail || g.command}`)
    setRuns((r) => ({ ...r, [g.id]: { state: 'running', text: 'Running…' } }))
    setTimeout(() => setRuns((r) => ({ ...r, [g.id]: g.scope === 'production' ? { state: 'failed', text: 'Failed: the deploy script stopped at step 2' } : { state: 'success', text: 'Done' } })), 4000)
  }
  const ctx = { gs: all, act, runs, say, goKnowledge, setPage, setProj, proj, extra, setExtra }
  const shown = proj && page === 'Today' ? all.filter((g) => g.project === proj) : all

  return (
    <div className="app">
      <nav>
        <h1>Arbitre</h1>
        {NAV.map((n) => <a key={n} className={page === n ? 'on' : ''} onClick={() => { setPage(n); if (n !== 'Projects') setProj('') }}>{n}</a>)}
        <small>Throwaway prototype: reads are real, actions are stubs.</small>
      </nav>
      <main>
        <header>
          <select value={proj} onChange={(e) => setProj(e.target.value)}>
            <option value="">All projects</option>{PROJECTS.map((p) => <option key={p}>{p}</option>)}
          </select>
          <button onClick={() => setBell(!bell)}>Notifications (3)</button>
        </header>
        {bell && <Notifs close={() => setBell(false)} go={(p) => { setBell(false); setPage(p) }} />}
        {err && <p className="err">The local service is not answering: {err}</p>}
        {page === 'Today' && <Today {...ctx} gs={shown.slice(0, 5)} total={shown.length} />}
        {page === 'Merge' && <Merge {...ctx} />}
        {page === 'Sessions' && <Sessions proj={proj} goKnowledge={goKnowledge} />}
        {page === 'Projects' && <Projects {...ctx} />}
        {page === 'Knowledge' && <Knowledge proj={proj} />}
        {page === 'My agent' && <Agent gs={all} />}
        {page === 'Calendar' && <Calendar gs={all} say={say} />}
        {page === 'Settings' && <Settings say={say} />}
      </main>
      {toast && <div className="toast">{toast}</div>}
    </div>
  )
}

type Ctx = ReturnType<typeof useCtx>
const useCtx = () => null as unknown as { gs: G[]; act: (g: G, v: string, d?: string) => void; runs: Record<string, Run>; say: (m: string) => void; goKnowledge: (p: string) => void; setPage: (p: Page) => void; setProj: (p: string) => void; proj: string; extra: G[]; setExtra: (g: G[]) => void }

const riskOf = (g: G) => g.mine ? 'Your own task' : g.form === 'by_hand' ? 'Needs you by hand (a secret is involved)' : g.form === 'decision' ? 'A choice only you can make' : SCOPE_RISK[g.scope]?.[0] ?? 'Risk not stated'
const riskCls = (g: G) => SCOPE_RISK[g.scope]?.[2] ?? 'low'

function Card({ g, c, big }: { g: G; c: Ctx; big?: boolean }) {
  const r = c.runs[g.id]
  const obj = g.object ? `${g.object.kind === 'code_review' ? 'Pull request' : 'Object'} ${g.object.locator}` : ''
  return (
    <div className={`card ${riskCls(g)} ${big ? 'big' : ''}`}>
      <div className="row"><b>{g.title}</b><span className="chip">{g.project}</span></div>
      <div className="meta">
        <span>Asked by: {g.mine ? 'you' : TOOLS[g.tool] ?? g.tool}</span>
        {obj && <span>On: {obj}</span>}
        <span className={`risk ${riskCls(g)}`}>{riskOf(g)}</span>
      </div>
      {g.command && !g.mine && <pre>{g.command}</pre>}
      {g.steps.length > 0 && <ol>{g.steps.map((s) => <li key={s}>{s}</li>)}</ol>}
      {r ? (
        <div className={`run ${r.state}`}>{r.state === 'running' ? '⏳ ' : r.state === 'success' ? '✓ ' : '✗ '}{r.text}{r.state === 'running' && <i className="bar" />}</div>
      ) : (
        <div className="row actions">
          {g.form === 'decision' ? g.options.length ? g.options.map((o, i) => <button key={i} onClick={() => c.act(g, 'answer', o)}>Answer {o}</button>) : null
            : g.form === 'by_hand' ? <button className="go" onClick={() => c.act(g, 'mark done')}>I did it</button>
            : g.mine ? <button className="go" onClick={() => c.act(g, 'mark done')}>Done</button>
            : <button className="go" onClick={() => c.act(g, 'authorize')}>Authorize</button>}
          {!g.mine && <button onClick={() => c.act(g, 'refuse')}>Refuse</button>}
          {g.object?.kind === 'code_review' && <button onClick={() => { c.setPage('Merge') }}>Merge options</button>}
          {!g.mine && <button className="link" onClick={() => c.goKnowledge(g.project)}>What does {g.project} know?</button>}
        </div>
      )}
    </div>
  )
}

function Today(p: Ctx & { total: number }) {
  return (
    <section>
      <h2>What needs you now</h2>
      <p className="sub">Top {p.gs.length} of {p.total}, most urgent first. {p.proj && <>Narrowed to {p.proj}. <a onClick={() => p.setProj('')}>Show all</a></>}</p>
      <p className="banner">2 tasks slipped from yesterday. <a onClick={() => p.setPage('Calendar')}>Reorganize the day</a></p>
      {p.gs.length === 0 && <p>Nothing to do. Your agents are not waiting for you.</p>}
      {p.gs.map((g, i) => <Card key={g.id} g={g} c={p} big={i === 0} />)}
      <p className="sub">{p.total > 5 && `${p.total - 5} more waiting behind these.`}</p>
    </section>
  )
}

function Merge(p: Ctx) {
  const prs = p.gs.filter((g) => g.object?.kind === 'code_review')
  const [win, setWin] = useState(false)
  const [sel, setSel] = useState(0)
  const g = prs[sel]
  if (!g) return <section><h2>Merge</h2><p>No pull request is waiting.</p></section>
  const [repo, n] = g.object!.locator.split('#')
  return (
    <section>
      <h2>Merge a pull request</h2>
      <select value={sel} onChange={(e) => setSel(+e.target.value)}>{prs.map((x, i) => <option key={x.id} value={i}>{x.title}</option>)}</select>
      <p className="sub">Will merge pull request #{n} ({g.title}) into <b>main</b> of <b>{repo}</b> ({g.project}).</p>
      <p><a href={`https://github.com/${repo}/pull/${n}`} target="_blank" className="btn">Open the pull request</a> <small>opens on GitHub to read it</small></p>
      <div className="two">
        <div className="card med"><h3>Merge it myself</h3><p>You do it now, one click. Nothing is sent to an agent.</p>
          <p>Presence window: <b>{win ? 'open (14 min left)' : 'closed'}</b> <a onClick={() => setWin(!win)}>(toggle, stub)</a></p>
          <button className="go" onClick={() => { p.say(win ? `STUB: merged #${n} into main` : 'STUB: Touch ID asked once, window opens 15 min, then merged'); setWin(true) }}>Merge now</button>
          <small> {win ? 'No Touch ID needed.' : 'Touch ID once, then one click for every merge.'}</small></div>
        <div className="card low"><h3>Hand the merge to an agent</h3><p>An agent merges for you. You still authorize the order first, like any other gesture.</p>
          <button onClick={() => { p.setExtra([{ ...g, id: 'x-' + Date.now(), title: `Agent merges #${n} into main (${g.project})`, score: 75 }, ...p.extra]); p.say('STUB: a new gesture was added to your pile') ; p.setPage('Today') }}>Hand it to an agent</button></div>
      </div>
    </section>
  )
}

function Sessions({ proj }: { proj: string; goKnowledge: (p: string) => void }) {
  return (
    <section><h2>Sessions <small>(stub data: no session source exists yet)</small></h2>
      {PROJECTS.filter((x) => !proj || x === proj).map((pr) => (
        <div key={pr}><h3>{pr}</h3>
          {SESSIONS.filter((s) => s.p === pr).map((s) => (
            <div key={s.name} className="card slim row"><b>{s.name}</b>
              <span className={`pill ${s.st.startsWith('Waiting') ? 'wait' : ''}`}>{s.st}</span><span className="grow">{s.note}</span>
              {s.st === 'Stopped' || s.st === 'Idle' ? <button>Launch</button> : <button>Stop</button>}</div>))}
        </div>))}
    </section>
  )
}

function Projects(p: Ctx) {
  return (
    <section><h2>Projects</h2>
      {PROJECTS.map((pr) => {
        const mine = p.gs.filter((g) => g.project === pr)
        return <div key={pr} className="card slim"><div className="row"><b>{pr}</b><span className="grow">{mine.length} waiting for you · {SESSIONS.filter((s) => s.p === pr).length} sessions</span>
          <button onClick={() => { p.setProj(pr); p.setPage('Today') }}>Show its gestures</button><button className="go" onClick={() => p.goKnowledge(pr)}>Open its knowledge</button></div>
          {mine.map((g) => <div key={g.id} className="sub">• {g.title}</div>)}</div>
      })}
    </section>
  )
}

function Knowledge({ proj }: { proj: string }) {
  const [q, setQ] = useState('')
  const notes = (NOTES[proj] ?? []).filter(([t, b]) => (t + b).toLowerCase().includes(q.toLowerCase()))
  return (
    <section><h2>Knowledge of {proj || '(pick a project)'} <small>(stub notes, scoped to this project only)</small></h2>
      <input placeholder={`Search ${proj}…`} value={q} onChange={(e) => setQ(e.target.value)} />
      {notes.map(([t, b]) => <div key={t} className="card slim"><b>{t}</b><p>{b}</p></div>)}
      {notes.length === 0 && <p>Nothing found in this project.</p>}
    </section>
  )
}

function Agent({ gs }: { gs: G[] }) {
  const [msgs, setMsgs] = useState([{ me: false, t: 'Hello. I can read every project. Ask me what is going on, or what to do first.' }])
  const [v, setV] = useState('')
  const send = () => { if (!v) return; setMsgs([...msgs, { me: true, t: v }, { me: false, t: `STUB reply. Right now ${gs.length} things wait for you; the most urgent is "${gs[0]?.title}".` }]); setV('') }
  return (
    <section className="two"><div><h2>My agent <small>(not tied to a project, stub)</small></h2>
      <div className="chat">{msgs.map((m, i) => <p key={i} className={m.me ? 'me' : ''}>{m.t}</p>)}</div>
      <div className="row"><input className="grow" value={v} onChange={(e) => setV(e.target.value)} onKeyDown={(e) => e.key === 'Enter' && send()} placeholder="Ask across all projects…" /><button onClick={send}>Send</button></div></div>
      <div><h2>Big picture</h2>{PROJECTS.map((pr) => <div key={pr} className="card slim"><b>{pr}</b><br />{gs.filter((g) => g.project === pr).length} waiting for you · {SESSIONS.filter((s) => s.p === pr && s.st === 'Working').length} sessions working</div>)}</div>
    </section>
  )
}

function Calendar({ gs, say }: { gs: G[]; say: (m: string) => void }) {
  const mine = gs.filter((g) => g.mine)
  const [order, setOrder] = useState<string[]>([])
  const list = [...mine].sort((a, b) => order.indexOf(a.id) - order.indexOf(b.id) || b.score - a.score)
  const mv = (i: number, d: number) => { const ids = list.map((x) => x.id); const j = i + d; if (j < 0 || j >= ids.length) return; [ids[i], ids[j]] = [ids[j], ids[i]]; setOrder(ids); say(`Moved "${list[i].title}" ${d < 0 ? 'earlier' : 'later'} (local only)`) }
  const load = 90 + 45 + 20 + 30 * 3
  return (
    <section><h2>Plan the day</h2>
      <p>Load: <b>{load} min</b> of 420 min capacity. <progress max={420} value={Math.min(load, 420)} /> {load > 420 ? 'Too much for today.' : ''}</p>
      <p className="banner">Slipped from yesterday: Reply to the audit questions, Review the new pricing page copy</p>
      <div className="day">{list.map((g, i) => <div key={g.id} className="block" style={{ top: 40 + i * 70 }}>{9 + i * 2}:00 · {g.title}
        <span><button onClick={() => mv(i, -1)}>Earlier</button><button onClick={() => mv(i, 1)}>Later</button><button onClick={() => say('STUB: moved to tomorrow')}>Tomorrow</button></span></div>)}
        <div className="block agent" style={{ top: 40 + list.length * 70 }}>Agent gestures (3 of 30 min each)</div></div>
      <p className="sub">Week view and free-form blocks: after V1 (not drawn).</p>
    </section>
  )
}

const FILES: Record<string, string> = {
  'CLAUDE.md': '@AGENTS.md\n',
  'AGENTS.md': '# AGENTS.md\n\nRules for any agent working in this repository.\n- Read before you write.\n- Comments say what, in one line.\n',
  'skill: review-pr': '---\nname: review-pr\n---\nReview a pull request for correctness, then write the result as a comment.\n',
}
function Settings({ say }: { say: (m: string) => void }) {
  const [f, setF] = useState('AGENTS.md')
  const [txt, setTxt] = useState<Record<string, string>>(FILES)
  return (
    <section><h2>Settings</h2>
      <div className="two">
        <div className="card slim"><h3>Safety</h3>
          <label>Targets that always ask a fresh Touch ID<br /><input defaultValue="production, billing" /></label><small>Effect: a go on these needs a new touch.</small>
          <label>Longest a run may take (minutes)<br /><input type="number" defaultValue={10} /></label><small>Effect: longer runs are stopped.</small>
          <label>Presence window (minutes)<br /><input type="number" defaultValue={15} /></label></div>
        <div className="card slim"><h3>Which model does what</h3>
          {['Writing code', 'Reviewing', 'Mechanical tasks'].map((r) => <label key={r}>{r}<br /><select><option>Sonnet</option><option>Opus</option><option>Haiku</option></select></label>)}
          <h3>Notifications</h3>{['I am named reviewer', 'A session waits for me', 'A run failed'].map((n) => <label key={n}><input type="checkbox" defaultChecked /> {n}</label>)}</div></div>
      <h3>Agent instructions and skills</h3>
      <div className="row">{Object.keys(FILES).map((k) => <button key={k} className={f === k ? 'go' : ''} onClick={() => setF(k)}>{k}</button>)}</div>
      <p className="sub">{f === 'CLAUDE.md' ? 'Read by every Claude session.' : f === 'AGENTS.md' ? 'Rules for every agent, whatever the tool.' : 'A reusable skill agents can call.'} Affects: 6 sessions in 3 projects (stub).</p>
      <textarea rows={12} value={txt[f]} onChange={(e) => setTxt({ ...txt, [f]: e.target.value })} />
      <div><button className="go" onClick={() => say(`STUB: ${f} saved`)}>Save {f}</button> <button onClick={() => setTxt({ ...txt, [f]: FILES[f] })}>Discard changes</button></div>
    </section>
  )
}

function Notifs({ close, go }: { close: () => void; go: (p: Page) => void }) {
  const items: [string, string, Page][] = [
    ['You are named reviewer on PR #214 (bulq-app)', 'Open the merge screen', 'Merge'],
    ['The login hotfix session waits for permission', 'Open sessions', 'Sessions'],
    ['The index migration run failed (search-api)', 'Open today', 'Today'],
  ]
  return <div className="panel"><div className="row"><b>Notifications</b><button className="grow" onClick={close}>Close</button></div>
    {items.map(([t, l, p]) => <div key={t} className="card slim"><p>{t}</p><button onClick={() => go(p)}>{l}</button> <button>Silence this kind</button></div>)}</div>
}
