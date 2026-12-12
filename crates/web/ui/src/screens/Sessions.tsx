// Sessions (frame 03a): supervision list, state, stop and start (`agents.session.*`); the chat is the agent panel.
import { Bot, Eraser, Plus, Square } from 'lucide-react'
import { useEffect, useState } from 'react'
import { list, post, type Result } from '../api.ts'
import { cleanable, inFilter, SESSION_FILTERS, SHOWN, shownOf, silentLine, toSession, type Session } from '../model.ts'
import { outcomeLine } from '../card.ts'
import { runningLine } from '../counters.ts'
import { groupSessions } from '../orchestrator.ts'
import { NO_PROJECT, placement, sessionsInScope } from '../projects.ts'
import { useRoute } from '../route.ts'
import { useScope } from '../scope.ts'
import { useProjects, useRead, useStore } from '../store.tsx'
import { attachCommand, openTerminal, refusalSentence } from '../terminal.ts'
import { Badge, Button, Card, CardHead, cx, Empty, Loading, ModuleOff } from '../ui.tsx'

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

export function SessionRow({ s, onStop, project }: { s: Session; onStop: (p: Promise<Result>) => Promise<void>; project?: string }) {
  const quiet = silentLine(s)
  const { presence } = useStore()
  const cmd = attachCommand(s)
  return (
    <li>
      <div className="flex items-center gap-3 px-4 py-3">
        <span className={cx('size-2 shrink-0 rounded-full', SHOWN[shownOf(s)].dot)} aria-hidden />
        <div className="min-w-0 flex-1">
          <p className="truncate font-medium">{s.orchestrates ? 'Orchestrator' : s.role || s.id}{s.orchestrates && <span className="ml-2 text-xs font-normal text-soft">runs {s.orchestrates}</span>}{s.chantier && !s.orchestrates && <span className="ml-2 text-xs font-normal text-soft">story {s.chantier}</span>}{project && <span className="ml-2 text-xs font-normal text-soft">{project}</span>}</p>
          <p className="truncate text-xs text-soft" title={s.copy}>{s.tool} · {s.branch} · {s.copy.split('/').pop()}</p>
          {quiet && <p className="text-xs text-error">{quiet}</p>}
          {s.alert && <p className="text-xs text-attention">{s.alert}</p>}
        </div>
        <Badge>{SHOWN[shownOf(s)].label}</Badge>
        {cmd && <Button size="sm" v="ghost" disabled={presence?.open !== true} title={presence?.open === true ? undefined : refusalSentence('presence_required', '')} onClick={() => openTerminal({ dir: s.copy, label: `attach ${s.id}`, run: cmd })}>Terminal</Button>}
        {live(s) && <Button size="sm" v="ghost" className="text-error" onClick={() => void onStop(post('agents.session.stop', { id: s.id }))}><Square className="size-3.5" aria-hidden />Stop</Button>}
      </div>
    </li>
  )
}

export function SessionsScreen() {
  const st = useStore()
  const r = useRead('agents.session.list')
  const [f, setF] = useState(0)
  const route = useRoute()
  const [proj, setProj] = useState(route.project ?? '')
  useEffect(() => setProj(route.project ?? ''), [route.project])
  const pr = useProjects()
  const at = placement(pr.data)
  const [form, setForm] = useState(false)
  const [v, setV] = useState({ repo: '', chantier: '', role: '' })
  const [scope] = useScope()
  const every = r?.ok ? sessionsInScope(list(r.data, 'sessions').flatMap((o) => toSession(o) ?? []), scope, pr.data) : []
  const all = proj ? every.filter((s) => at.session(s.id) === proj) : every
  const shown = groupSessions(inFilter(all, SESSION_FILTERS[f][1]), proj ? every.find((s) => s.orchestrates === proj)?.id : undefined)
  const need = st.can(['agents.session.list'])
  const off = !need.real
  const moduleOff = need.real ? undefined : need.moduleOff
  const act = useSessionAct()
  const idle = cleanable(all)
  return (
    <div className="space-y-5">
      <div className="flex items-end justify-between">
        <div>
          <h1 className="text-2xl font-medium tracking-tight">Sessions</h1>
          <p className="text-soft">{runningLine(all)}</p>
        </div>
        {pr.data && (
          <label className="flex items-center gap-1.5 text-[13px] text-soft">
            Project
            <select value={proj} onChange={(e) => setProj(e.target.value)} className="h-8 rounded-md border border-line-strong bg-surface px-1.5 text-[13px]">
              <option value="">All ({every.length})</option>
              {pr.data.projects.map((p) => <option key={p.name} value={p.name}>{p.name} ({p.sessions.length})</option>)}
              {pr.data.unassigned && <option value={NO_PROJECT}>{NO_PROJECT} ({pr.data.unassigned.sessions.length})</option>}
            </select>
          </label>
        )}
        {idle.length > 0 && <Button disabled={off} onClick={() => void act(Promise.all(idle.map((x) => post('agents.session.stop', { id: x.id }))).then((rs) => rs.find((x) => !x.ok) ?? rs[0]))}><Eraser className="size-3.5" aria-hidden />Clean up {idle.length} idle</Button>}
        <Button v="primary" disabled={off} onClick={() => setForm(!form)}><Plus className="size-4" aria-hidden />Start a session</Button>
      </div>
      {form && (
        <Card className="p-4">
          <form className="grid grid-cols-3 gap-3" onSubmit={(e) => { e.preventDefault(); void act(post('agents.session.launch', v)).then(() => setForm(false)) }}>
            {(['repo', 'chantier', 'role'] as const).map((k) => (
              <label key={k} className="text-[13px] text-soft">
                {k === 'chantier' ? 'Story' : k === 'repo' ? 'Repository' : 'Role'}
                <input required value={v[k]} onChange={(e) => setV({ ...v, [k]: e.target.value })} className="mt-1 h-8 w-full rounded-md border border-line-strong px-2.5" />
              </label>
            ))}
            <div className="col-span-3 flex justify-end gap-2">
              <Button type="button" v="ghost" onClick={() => setForm(false)}>Cancel</Button>
              <Button type="submit" v="primary">Start</Button>
            </div>
          </form>
        </Card>
      )}
      {moduleOff && <ModuleOff module={moduleOff} />}
      <Card className="overflow-hidden">
        <CardHead title="Sessions" />
        <div className="flex gap-1 border-b border-line px-4">
          {SESSION_FILTERS.map(([l, words], i) => (
            <button key={l} aria-pressed={f === i} onClick={() => setF(i)} className={cx('-mb-px cursor-pointer border-b-2 px-2.5 pb-2 text-[13px]', f === i ? 'border-action font-medium text-ink' : 'border-transparent text-soft hover:text-ink')}>
              {l} <span className="tabular-nums">{inFilter(all, words).length}</span>
            </button>
          ))}
        </div>
        {!r && <Loading />}
        <ul className="divide-y divide-line">
          {shown.map((s) => (
            <SessionRow key={s.id} s={s} onStop={act} project={pr.data ? at.session(s.id) : undefined} />
          ))}
        </ul>
        {r && shown.length === 0 && <Empty icon={Bot} title="No session here" sub="Sessions appear as soon as an agent starts working." />}
      </Card>
    </div>
  )
}
