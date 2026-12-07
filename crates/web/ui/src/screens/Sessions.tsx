// Sessions (frame 03a): real list, state, stop and start (`agents.session.*`), a message box per row; the terminal stays greyed.
import { Bot, MessageSquare, Plus, Square } from 'lucide-react'
import { useState } from 'react'
import { list, post, type Result } from '../api.ts'
import { STATE, toSession, type Session } from '../model.ts'
import { outcomeLine } from '../card.ts'
import { groupSessions, PUSHES, toPushes } from '../orchestrator.ts'
import { NO_PROJECT, placement } from '../projects.ts'
import { useProjects, useRead, useStore } from '../store.tsx'
import { Badge, Button, Card, CardHead, cx, Empty, GreyButton, Loading } from '../ui.tsx'
import { Bubble, MessageBox } from './Orchestrator.tsx'

const FILTERS: [string, string[]][] = [
  ['All', Object.keys(STATE)],
  ['Waiting for you', ['waiting_permission']],
  ['Working', ['active']],
  ['Idle or stopped', ['inactive', 'stopped', 'not_found', 'unknown']],
]
const live = (s: Session) => s.state !== 'stopped' && s.state !== 'not_found'

/** Stop a session (or any call on a session): say the outcome, then re-read. */
export function useSessionAct() {
  const st = useStore()
  return async (p: Promise<Result>) => {
    try {
      st.setSay(outcomeLine(await p))
    } catch {
      st.setSay({ ok: false, text: 'The server cannot be reached.' })
    }
    st.reload()
  }
}

/** Frame 03a.3: the pilot's messages to one session with their delivery, and the box. */
function Messages({ s }: { s: Session }) {
  const { can } = useStore()
  const real = can([PUSHES]).real
  const r = useRead(PUSHES, { session: s.id }, real)
  const rows = real && r?.ok ? toPushes(r.data, s.state) : []
  return (
    <div className="space-y-2 px-4 pb-3 pl-9">
      {rows.length > 0 && <ul aria-label={`Messages to ${s.role || s.id}`} className="space-y-2">{rows.map((m) => <Bubble key={m.id} r={m} who="the session" />)}</ul>}
      <div className="flex items-start gap-2">
        <div className="flex-1"><MessageBox session={s.id} label={`Message ${s.role || s.id}`} /></div>
        <GreyButton part="messages">Terminal</GreyButton>
      </div>
    </div>
  )
}

export function SessionRow({ s, onStop, project }: { s: Session; onStop: (p: Promise<Result>) => Promise<void>; project?: string }) {
  const [open, setOpen] = useState(false)
  return (
    <li>
      <div className="flex items-center gap-3 px-4 py-3">
        <span className={cx('size-2 shrink-0 rounded-full', (STATE[s.state] ?? STATE.unknown).dot)} aria-hidden />
        <div className="min-w-0 flex-1">
          <p className="truncate font-medium">{s.orchestrates ? 'Orchestrator' : s.role || s.id}{s.orchestrates && <span className="ml-2 text-xs font-normal text-zinc-600">runs {s.orchestrates}</span>}{s.chantier && !s.orchestrates && <span className="ml-2 text-xs font-normal text-zinc-600">story {s.chantier}</span>}{project && <span className="ml-2 text-xs font-normal text-zinc-600">{project}</span>}</p>
          <p className="truncate text-xs text-zinc-600" title={s.copy}>{s.tool} · {s.branch} · {s.copy.split('/').pop()}</p>
          {s.alert && <p className="text-xs text-amber-900">{s.alert}</p>}
        </div>
        <Badge>{(STATE[s.state] ?? STATE.unknown).label}</Badge>
        <Button size="sm" v="ghost" aria-expanded={open} onClick={() => setOpen(!open)}><MessageSquare className="size-3.5" aria-hidden />Message</Button>
        {live(s) && <Button size="sm" v="ghost" className="text-rose-800" onClick={() => void onStop(post('agents.session.stop', { id: s.id }))}><Square className="size-3.5" aria-hidden />Stop</Button>}
      </div>
      {open && <Messages s={s} />}
    </li>
  )
}

export function SessionsScreen() {
  const st = useStore()
  const r = useRead('agents.session.list')
  const [f, setF] = useState(0)
  const [proj, setProj] = useState('')
  const pr = useProjects()
  const at = placement(pr.data)
  const [form, setForm] = useState(false)
  const [v, setV] = useState({ repo: '', chantier: '', role: '' })
  const every = r?.ok ? list(r.data, 'sessions').flatMap((o) => toSession(o) ?? []) : []
  const all = proj ? every.filter((s) => at.session(s.id) === proj) : every
  const shown = groupSessions(all.filter((s) => FILTERS[f][1].includes(s.state)), proj ? every.find((s) => s.orchestrates === proj)?.id : undefined)
  const off = !st.can(['agents.session.list']).real
  const act = useSessionAct()
  return (
    <div className="space-y-5">
      <div className="flex items-end justify-between">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Sessions</h1>
          <p className="text-zinc-600">{all.filter(live).length} running of {all.length}.</p>
        </div>
        {pr.data && (
          <label className="flex items-center gap-1.5 text-[13px] text-zinc-700">
            Project
            <select value={proj} onChange={(e) => setProj(e.target.value)} className="h-8 rounded-md border border-zinc-300 bg-white px-1.5 text-[13px]">
              <option value="">All ({every.length})</option>
              {pr.data.projects.map((p) => <option key={p.name} value={p.name}>{p.name} ({p.sessions.length})</option>)}
              {pr.data.unassigned && <option value={NO_PROJECT}>{NO_PROJECT} ({pr.data.unassigned.sessions.length})</option>}
            </select>
          </label>
        )}
        <Button v="primary" disabled={off} onClick={() => setForm(!form)}><Plus className="size-4" aria-hidden />Start a session</Button>
      </div>
      {form && (
        <Card className="p-4">
          <form className="grid grid-cols-3 gap-3" onSubmit={(e) => { e.preventDefault(); void act(post('agents.session.launch', v)).then(() => setForm(false)) }}>
            {(['repo', 'chantier', 'role'] as const).map((k) => (
              <label key={k} className="text-[13px] text-zinc-700">
                {k === 'chantier' ? 'Story' : k === 'repo' ? 'Repository' : 'Role'}
                <input required value={v[k]} onChange={(e) => setV({ ...v, [k]: e.target.value })} className="mt-1 h-8 w-full rounded-md border border-zinc-300 px-2.5" />
              </label>
            ))}
            <div className="col-span-3 flex justify-end gap-2">
              <Button type="button" v="ghost" onClick={() => setForm(false)}>Cancel</Button>
              <Button type="submit" v="primary">Start</Button>
            </div>
          </form>
        </Card>
      )}
      <Card className="overflow-hidden">
        <CardHead title="Sessions" />
        <div className="flex gap-1 border-b border-zinc-100 px-4">
          {FILTERS.map(([l, states], i) => (
            <button key={l} aria-pressed={f === i} onClick={() => setF(i)} className={cx('-mb-px cursor-pointer border-b-2 px-2.5 pb-2 text-[13px]', f === i ? 'border-zinc-900 font-medium text-zinc-900' : 'border-transparent text-zinc-600 hover:text-zinc-900')}>
              {l} <span className="tabular-nums">{all.filter((s) => states.includes(s.state)).length}</span>
            </button>
          ))}
        </div>
        {!r && <Loading />}
        <ul className="divide-y divide-zinc-100">
          {shown.map((s) => (
            <SessionRow key={s.id} s={s} onStop={act} project={pr.data ? at.session(s.id) : undefined} />
          ))}
        </ul>
        {r && shown.length === 0 && <Empty icon={Bot} title="No session here" sub="Sessions appear as soon as an agent starts working." />}
      </Card>
    </div>
  )
}
