import { ArrowRight, ArrowUp, Bot, Workflow } from 'lucide-react'
import { useEffect, useRef, useState, type ReactNode } from 'react'
import { PROJECTS, SESSIONS, waits } from '../data'
import { useStore } from '../store'
import { Card, cx, RISK, SESSION_STATE } from '../ui'
import { GestureRow } from './GestureRow'
import { LevelCount, useLevels } from './Levels'
import { NoteLink } from './NoteCard'
import { ProgressBar } from './Progress'

export function Kpi({ label, value, sub, onClick, children }: { label: string; value: ReactNode; sub?: ReactNode; onClick?: () => void; children?: ReactNode }) {
  return (
    <Card className={cx('px-4 py-3.5', onClick && 'cursor-pointer transition hover:border-zinc-300 hover:shadow-sm')} onClick={onClick}>
      <p className="text-xs font-medium text-zinc-500">{label}</p>
      <p className="mt-1 text-[28px] leading-none font-semibold tracking-tight tabular-nums text-zinc-900">{value}</p>
      {sub && <p className="mt-2 text-xs text-zinc-500">{sub}</p>}{children}
    </Card>
  )
}

export function Overview() {
  const s = useStore()
  const lv = useLevels()
  const [showAll, setShowAll] = useState(false)
  const urgentIn = (p: string) => s.open.some((g) => g.project === p && ['critical', 'high'].includes(lv.ofGesture(g)))
  // ponytail: 4 sample projects; at scale this list pages or virtualizes
  const sorted = [...PROJECTS].sort((a, b) => Number(urgentIn(b.id)) - Number(urgentIn(a.id)) || (s.open.find((g) => g.project === b.id)?.score ?? 0) - (s.open.find((g) => g.project === a.id)?.score ?? 0))
  const high = s.open.filter((g) => g.risk === 'high').length
  const hands = s.open.filter((g) => g.risk === 'hands').length
  const waitingS = s.sessions.filter((x) => waits(x.state)).length
  const running = s.sessions.filter((x) => !x.orchestrator && x.state !== 'idle' && x.state !== 'finished').length
  const LOAD_MIN = s.open.reduce((n, g) => n + g.minutes, 0)
  const CAPACITY_MIN = s.capacity
  const failing = s.prs.filter((p) => p.checks === 'failing').length
  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">Good afternoon, Quentin</h1>
        <p className="mt-0.5 text-zinc-500">{new Date().toLocaleDateString('en-GB', { weekday: 'long', day: 'numeric', month: 'long' })} · {s.open.length} things wait for you across {PROJECTS.length} projects</p>
      </div>
      <div data-ann="kpis" className="grid grid-cols-4 gap-4">
        <Kpi label="Waiting for you" value={s.loaded ? s.open.length : '–'} sub={<><span className="text-rose-700">{high} high risk</span> · {hands} by hand</>} onClick={() => s.go('today', null)} />
        <Kpi label="Sessions open" value={<>{running}<span className="text-base font-normal text-zinc-500"> / 12</span></>} sub={<><span className="text-amber-700">{waitingS} waiting for you</span> · {s.sessions.filter((x) => x.state === 'idle' || x.state === 'finished').length} idle</>} onClick={() => s.openSessions()} />
        <Kpi label="Pull requests for you" value={s.prs.length} sub={failing ? <span className="text-rose-700">{failing} with failing checks</span> : 'All checks passing'} onClick={() => s.go('prs', null)} />
        <Kpi label="Today's load" value={<>{Math.floor(LOAD_MIN / 60)} h {String(LOAD_MIN % 60).padStart(2, '0')}<span className="text-base font-normal text-zinc-500"> / {CAPACITY_MIN / 60} h</span></>} onClick={() => s.go('today', null)}>
          <div className="mt-2.5 h-1.5 overflow-hidden rounded-full bg-zinc-100"><div className={cx('h-full rounded-full', LOAD_MIN > CAPACITY_MIN ? 'bg-rose-500' : 'bg-indigo-500')} style={{ width: `${Math.min(100, (LOAD_MIN / CAPACITY_MIN) * 100)}%` }} /></div>
        </Kpi>
      </div>
      <div className="grid grid-cols-12 gap-6">
        <MyAgent />
        <div className="col-span-7 space-y-4">
          <div data-ann="projects" className="flex items-baseline justify-between"><h2 className="font-semibold">Projects</h2><span className="text-xs text-zinc-500">Those with something critical or high first</span></div>
          {sorted.filter((p) => showAll || urgentIn(p.id)).map((p) => {
            const gs = s.open.filter((g) => g.project === p.id)
            const ses = s.sessions.filter((x) => x.project === p.id)
            return (
              <Card key={p.id} className="overflow-hidden">
                <div className="flex items-center gap-3 px-4 pt-3.5 pb-3">
                  <span className={cx('grid size-8 place-items-center rounded-lg text-sm font-semibold text-white', p.color)}>{p.name[0].toUpperCase()}</span>
                  <div className="flex-1"><button onClick={() => s.go('home', p.id)} className="font-semibold hover:underline cursor-pointer">{p.name}</button><p className="text-xs text-zinc-500">{p.blurb}</p></div>
                  <div className="flex items-center gap-4 text-xs text-zinc-500">
                    <span className="inline-flex items-center gap-1.5"><LevelCount levels={gs.map(lv.ofGesture)} />waiting</span>
                    <span title={ses.map((x) => `${x.name}: ${SESSION_STATE[x.state].label}`).join('\n')} className="flex items-center gap-1">{ses.map((x) => <span key={x.id} className={cx('size-2 rounded-full', SESSION_STATE[x.state].dot)} />)}<span className="ml-1">{ses.length} sessions</span></span>
                    <span><b className="text-sm font-semibold text-zinc-900 tabular-nums">{s.prs.filter((x) => x.project === p.id).length}</b> PRs</span>
                  </div>
                </div>
                <div className="grid grid-cols-2 items-start gap-6 px-4 pb-3">
                  <OrchLine project={p.id} />
                  <ProgressBar project={p.id} onClick={() => s.go('progress', p.id)} />
                </div>
                <div className="divide-y divide-zinc-100 border-t border-zinc-100">
                  {gs.slice(0, 2).map((g) => <GestureRow key={g.id} g={g} compact />)}
                  {gs.length === 0 && <p className="px-4 py-3 text-[13px] text-zinc-500">Nothing waits for you here.</p>}
                </div>
                <button onClick={() => s.go('home', p.id)} className="flex w-full items-center justify-between border-t border-zinc-100 bg-zinc-50/60 px-4 py-2 text-xs font-medium text-zinc-600 hover:bg-zinc-100 hover:text-zinc-900 cursor-pointer">
                  <span>{gs.length > 2 ? `${gs.length - 2} more in ${p.name}` : `Open ${p.name}`}</span><ArrowRight className="size-3.5" />
                </button>
              </Card>
            )
          })}
          {sorted.some((p) => !urgentIn(p.id)) && (
            <Card className="overflow-hidden">
              <button onClick={() => setShowAll(!showAll)} className="flex w-full items-center justify-between px-4 py-2.5 text-[13px] font-medium text-zinc-700 hover:bg-zinc-50 cursor-pointer">
                <span>{showAll ? 'Show only the projects that need you now' : `Show all ${sorted.length} projects`}</span><ArrowRight className={cx('size-3.5 transition-transform', showAll ? '-rotate-90' : 'rotate-90')} /></button>
              {!showAll && <ul className="divide-y divide-zinc-100 border-t border-zinc-100">{sorted.filter((p) => !urgentIn(p.id)).map((p) => (
                <li key={p.id}><button onClick={() => s.go('home', p.id)} className="flex w-full items-center gap-3 px-4 py-2 text-left text-[13px] hover:bg-zinc-50 cursor-pointer">
                  <span className={cx('size-2.5 rounded-sm', p.color)} /><span className="flex-1 font-medium">{p.name}</span>
                  <LevelCount levels={s.open.filter((g) => g.project === p.id).map(lv.ofGesture)} /><span className="text-xs text-zinc-500">waiting, nothing urgent</span></button></li>))}</ul>}
            </Card>
          )}
        </div>
      </div>
    </div>
  )
}

type Msg = { me: boolean; t: string; cite?: string[]; to?: string }
function MyAgent() {
  const s = useStore()
  const [msgs, setMsgs] = useState<Msg[]>([{ me: false, t: 'Since yesterday evening: 3 PRs merged in bulq-app, the nightly index rebuild failed in search-api, and docs-site drafted the v0.9 notes. The login hotfix is the one thing I would not leave waiting: customers on Safari cannot log in.', cite: ['g1'] }])
  const [v, setV] = useState('')
  const end = useRef<HTMLDivElement>(null)
  useEffect(() => { end.current?.scrollIntoView({ behavior: 'smooth', block: 'nearest' }) }, [msgs])
  const reply = (q: string) => {
    const top = s.open[0]
    const ql = q.toLowerCase()
    const to = PROJECTS.find((p) => ql.includes(p.id) && /tell|ask|send/.test(ql))
    if (to) { s.tellOrch(to.id, q); return { t: `Forwarded to the ${to.id} orchestrator. Its answer lands in its chat on the project page.`, to: to.id } }
    if (ql.includes('deploy') || ql.includes('rule')) return { t: 'Deploys to production are fine until 18:00 on weekdays. The login hotfix fits today if you authorize it before then; the rollback command is in its request.', cite: ['g1', 'n1'] }
    if (ql.includes('first')) return `Start with “${top?.title}” in ${top?.project ?? 'your own tasks'}: ${top ? RISK[top.risk].label.toLowerCase() : ''}, and the session has waited longest. Then the payment key: only you can create it.`
    if (ql.includes('stuck') || ql.includes('session')) return `${SESSIONS.filter((x) => waits(x.state)).length} sessions wait for you. “Docs search study” has waited 1 h for a choice; “Query cache” has been idle 2 h and can be cleaned up.`
    return 'Overnight: 3 PRs merged in bulq-app, the nightly index rebuild failed in search-api (step 2 of 3), and docs-site drafted the v0.9 notes. (I read each project separately, one at a time.)'
  }
  const send = (q: string) => { if (!q.trim()) return; const r = reply(q); setMsgs((m) => [...m, { me: true, t: q }, typeof r === 'string' ? { me: false, t: r } : { me: false, ...r }]); setV('') }
  return (
    <Card data-ann="agent" className="col-span-5 flex h-[600px] flex-col self-start">
      <div className="flex items-center gap-3 border-b border-zinc-100 px-4 py-3">
        <span className="grid size-8 place-items-center rounded-full bg-gradient-to-br from-indigo-500 to-violet-500 text-white"><Bot className="size-4" /></span>
        <div><p className="font-semibold">My agent</p><p className="text-xs text-zinc-500">Above the project orchestrators. Reads every project and the global notes; can pass a message to an orchestrator.</p></div>
      </div>
      <div className="flex-1 space-y-3 overflow-y-auto px-4 py-4">
        {msgs.map((m, i) => <div key={i} className={cx('max-w-[85%] rounded-2xl px-3.5 py-2 text-[13px] leading-relaxed', m.me ? 'ml-auto bg-zinc-900 text-white' : 'bg-zinc-100 text-zinc-800')}>{m.t}
          {m.cite && <span className="mt-1.5 flex flex-wrap gap-1">{m.cite.map((id) => <NoteLink key={id} id={id} />)}</span>}
          {m.to && <button onClick={() => s.go('home', m.to)} className="mt-1.5 flex items-center gap-1 rounded-md bg-white px-1.5 py-0.5 text-[11px] text-indigo-700 ring-1 ring-zinc-200 cursor-pointer"><Workflow className="size-3" />Open the {m.to} orchestrator</button>}</div>)}
        <div ref={end} />
      </div>
      <div className="space-y-2 border-t border-zinc-100 p-3">
        <div className="flex flex-wrap gap-1.5">{['What should I do first?', 'Can I deploy today?', 'Tell the search-api orchestrator: 3 points is fine'].map((q) => (
          <button key={q} onClick={() => send(q)} className="rounded-full border border-zinc-200 px-2.5 py-1 text-xs text-zinc-600 hover:border-zinc-300 hover:bg-zinc-50 cursor-pointer">{q}</button>))}</div>
        <div className="flex items-center gap-2 rounded-lg border border-zinc-200 px-2 focus-within:border-indigo-400 focus-within:ring-2 focus-within:ring-indigo-100">
          <input value={v} onChange={(e) => setV(e.target.value)} onKeyDown={(e) => e.key === 'Enter' && send(v)} placeholder="Ask across all projects…" className="h-10 flex-1 bg-transparent text-[13px] outline-none" />
          <button aria-label="Send" onClick={() => send(v)} className="grid size-7 place-items-center rounded-md bg-zinc-900 text-white disabled:opacity-30 cursor-pointer" disabled={!v}><ArrowUp className="size-4" /></button>
        </div>
      </div>
    </Card>
  )
}

function OrchLine({ project }: { project: string }) {
  const s = useStore()
  const o = s.orchestratorOf(project)
  if (!o) return <button onClick={() => s.go('home', project)} className="flex items-center gap-1.5 text-xs text-zinc-500 hover:text-zinc-900 cursor-pointer"><Workflow className="size-3.5" />No orchestrator · <span className="font-medium text-indigo-600">Start it</span></button>
  return (
    <button onClick={() => s.go('home', project)} className="flex min-w-0 items-start gap-1.5 text-left text-xs cursor-pointer" title="Open the orchestrator">
      <Workflow className="mt-px size-3.5 shrink-0 text-indigo-600" />
      <span className="min-w-0"><span className="block truncate font-medium text-zinc-800">{o.note}</span>
        <span className={cx(waits(o.state) ? 'text-amber-700' : 'text-zinc-500')}>Orchestrator · {SESSION_STATE[o.state].label.toLowerCase()}</span></span>
    </button>
  )
}
