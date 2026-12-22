// Sessions (frame 03a): supervision list, state, stop and start (`agents.session.*`); the chat is the agent panel.
import { Bot, Eraser, Plus, Square } from 'lucide-react'
import { Rune } from '../marks.tsx'
import { useWorkRows } from '../workSource.tsx'
import { blockingLine, lastLine } from '../view.ts'
import { ABANDON, ABANDON_WARNING, abandonInput, abandonLine, canAbandon } from '../progress.ts'
import { projectOf } from '../roadmap.ts'
import { BAND_WORDS, countsLine, hhmm, looseSessions, sessionFacts, type Band, type SessionView, type WorkRow } from '../work.ts'
import { useEffect, useState } from 'react'
import { list, post, type Result } from '../api.ts'
import { cleanable, SHOWN, shownOf, silentLine, toSession, type Session } from '../model.ts'
import { outcomeLine } from '../card.ts'
import { runningLine } from '../counters.ts'
import { NO_PROJECT, placement, sessionsInScope } from '../projects.ts'
import { useRoute } from '../route.ts'
import { useScope } from '../scope.ts'
import { useProjects, useRead, useStore } from '../store.tsx'
import { attachCommand, openTerminal, refusalSentence } from '../terminal.ts'
import { Badge, Button, Card, CardHead, cx, Empty, Loading, ModuleOff, PageHead } from '../ui.tsx'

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

export function SessionRow({ s, onStop, project, note, fixture }: { s: Session; onStop: (p: Promise<Result>) => Promise<void>; project?: string; note?: string; fixture?: boolean }) {
  const quiet = s.lifecycle ? undefined : silentLine(s) // with a lifecycle, silence is only an age (in the signal)
  const facts = sessionFacts(s).join(' · ')
  const { presence } = useStore()
  const cmd = attachCommand(s)
  return (
    <li>
      <div className="flex items-center gap-3 px-4 py-3">
        <span className={cx('size-2 shrink-0 rounded-full', SHOWN[shownOf(s)].dot)} aria-hidden />
        <div className="min-w-0 flex-1">
          <p className="truncate font-medium">{s.orchestrates ? 'Orchestrator' : s.role || s.id}{s.orchestrates && <span className="ml-2 text-xs font-normal text-soft">runs {s.orchestrates}</span>}{s.chantier && !s.orchestrates && <span className="ml-2 text-xs font-normal text-soft">story {s.chantier}</span>}{project && <span className="ml-2 text-xs font-normal text-soft">{project}</span>}</p>
          <p className="truncate text-xs text-soft" title={s.copy}>{s.tool} · {s.branch} · {s.copy.split('/').pop()}</p>
          {facts && <p className="text-[13px] text-soft">{facts}</p>}
          {note && <p className="text-xs text-soft">{note}</p>}
          {quiet && <p className="text-xs text-error">{quiet}</p>}
          {s.alert && <p className="text-xs text-attention">{s.alert}</p>}
        </div>
        <Badge>{SHOWN[shownOf(s)].label}</Badge>
        {cmd && <Button size="sm" v="ghost" disabled={fixture || presence?.open !== true} title={presence?.open === true ? undefined : refusalSentence('presence_required', '')} onClick={() => openTerminal({ dir: s.copy, label: `attach ${s.id}`, run: cmd })}>Terminal</Button>}
        {live(s) && <Button size="sm" v="ghost" disabled={fixture} className="text-error" onClick={() => void onStop(post('agents.session.stop', { id: s.id }))}><Square className="size-3.5" aria-hidden />Stop</Button>}
      </div>
    </li>
  )
}

const BAND_LOOK: Record<Band, { rune: string; tone: string }> = {
  you: { rune: 'naudiz', tone: 'text-attention' },
  trouble: { rune: 'naudiz', tone: 'text-error' },
  working: { rune: 'dagaz', tone: 'text-success' },
  waits: { rune: 'perthro', tone: 'text-soft' },
  done: { rune: 'dagaz', tone: 'text-soft' },
}

/** Abandon one work item: a confirmation that says what the cleanup does, then the engine's answer. */
function AbandonGesture({ story, fixture }: { story: NonNullable<WorkRow['story']>; fixture?: boolean }) {
  const st = useStore()
  const found = projectOf(story.repo, useProjects().data?.projects ?? [])
  const [ask, setAsk] = useState(false)
  const [said, setSaid] = useState('')
  if (!canAbandon(story) || story.rev === undefined) return said ? <p role="status" className="py-1 text-[13px]">{said}</p> : null
  const rev = story.rev
  const send = async () => {
    setAsk(false)
    if (fixture) return setSaid('Fixture: nothing was sent.')
    const r = await st.runInWindow(ABANDON, abandonInput(story.story, rev, found === NO_PROJECT ? '' : found), `Open the Touch ID window to abandon ${story.story}.`)
    const line = abandonLine(r)
    setSaid(line)
    st.setSay({ ok: r?.ok === true, text: line }) // the row may leave the list once ended
    st.reload()
  }
  return (
    <div className="py-1">
      {!ask && <Button size="sm" v="ghost" className="text-error" onClick={() => { setSaid(''); setAsk(true) }}>Abandon this work item</Button>}
      {ask && (
        <div role="group" aria-label={`Abandon ${story.story}`} className="space-y-2 rounded-md border border-line-strong p-3 text-[13px]">
          <p className="font-medium">Abandon {story.story}?</p>
          <p>{ABANDON_WARNING}</p>
          <div className="flex gap-2">
            <Button size="sm" className="text-error" onClick={() => void send()}>Abandon</Button>
            <Button size="sm" v="ghost" onClick={() => setAsk(false)}>Keep working</Button>
          </div>
        </div>
      )}
      {said && <p role="status" className="mt-1 text-[13px]">{said}</p>}
    </div>
  )
}

export const NOT_READ = 'Not read: what blocks each work item. The causes below come from the sessions and the story files.'

/** What blocks a row, who owns it, since when, then the wait line unless it says the same; `brief` leaves out until and also. */
export function Blocked({ row, brief }: { row: WorkRow; brief?: boolean }) {
  const b = row.view?.blocking
  const line = b && b.condition !== 'ended' ? blockingLine(b, Date.now()) : undefined
  return (
    <>
      {line && <span className="block text-[13px]">{[line.what, `Owner: ${line.owner}`, line.since].filter(Boolean).join(' · ')}</span>}
      {!brief && line?.until && <span className="block text-[13px]">{line.until}</span>}
      {!brief && line?.also && <span className="block text-[13px] text-soft">Also: {line.also}</span>}
      {row.wait.cause && row.wait.cause !== line?.what && <span className="block text-[13px]">{row.wait.cause} {row.wait.by}</span>}
    </>
  )
}

/** One work item: the scan lines always visible, the sessions and links when opened. */
export function WorkRowView({ row, onStop, fixture }: { row: WorkRow; onStop: (p: Promise<Result>) => Promise<void>; fixture?: boolean }) {
  const look = BAND_LOOK[row.band]
  const w = row.wait
  return (
    <li>
      <details>
        <summary className="flex min-h-11 cursor-pointer list-none items-start gap-3 px-4 py-3">
          <span className={cx('mt-0.5 inline-flex w-40 shrink-0 items-center gap-1.5 text-[13px] font-medium', look.tone)}><Rune id={look.rune} />{BAND_WORDS[row.band]}</span>
          <span className="min-w-0 flex-1">
            <span className="block font-medium">{row.title}</span>
            <span className="block text-[13px] text-soft">Declared: {row.step} · {row.remaining}</span>
            {row.progress && <span className="block text-[13px] text-soft">Declared: latest progress at {hhmm(row.progress.at)}, {row.progress.text}{row.progress.fresh && <Badge className="ml-2 bg-hover text-ink">New since your visit</Badge>}</span>}
            <Blocked row={row} />
            {row.view?.last && <span className="block text-[13px] text-soft">Last step: {lastLine(row.view.last, Date.now())}</span>}
            {w.resume && <span className="block text-[13px] text-soft">{w.resume}</span>}
          </span>
        </summary>
        <div className="border-t border-line bg-page px-4 py-2">
          <p className="py-1 text-[13px]">{row.links.map((l, i) => <span key={l.href}>{i > 0 && ' · '}<a className="underline" href={l.href}>{l.label}</a></span>)}{row.links.length === 0 && <span className="text-soft">No link: nothing declared for it.</span>}</p>
          {row.story && <AbandonGesture story={row.story} fixture={fixture} />}
          {row.sessions.length === 0 && <p className="py-1 text-[13px] text-soft">No session. Last observation not available: nothing runs on it.</p>}
          <ul className="divide-y divide-line">
            {row.sessions.map((v: SessionView) => <SessionRow key={v.s.id} s={v.s} onStop={onStop} note={v.signal} fixture={fixture} />)}
          </ul>
        </div>
      </details>
    </li>
  )
}

export function SessionsScreen() {
  const st = useStore()
  const r = useRead('agents.session.list')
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
  const need = st.can(['agents.session.list'])
  const off = !need.real
  const moduleOff = need.real ? undefined : need.moduleOff
  const act = useSessionAct()
  const idle = cleanable(all)
  const work = useWorkRows(true, proj)
  const loose = looseSessions(proj ? all : work.sessions)
  return (
    <div className="space-y-5">
      <div className="flex items-end justify-between">
        <PageHead title="Agents" sub={work.rows ? countsLine(work.rows) : runningLine(all)} />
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
        <CardHead title="Work items" sub={work.fixture ? undefined : 'Observed: sessions, process. Declared: the story files. Nothing here calls a model.'} right={work.fixture ? <Badge>Fixture</Badge> : undefined} />
        {work.rows && !work.viewRead && <p className="px-4 py-2 text-[13px]">{NOT_READ}</p>}
        {!work.rows && !work.off && <Loading />}
        {work.off && <p className="px-4 py-3 text-soft">The local service does not offer the session list: nothing can be observed.</p>}
        <ul className="divide-y divide-line">
          {(work.rows ?? []).map((row) => <WorkRowView key={row.key} row={row} onStop={act} fixture={work.fixture} />)}
        </ul>
        {work.rows && work.rows.length === 0 && <Empty icon={Bot} title="No work item here" sub="Work items appear as soon as an agent starts working." />}
        {loose.length > 0 && (
          <div className="border-t border-line">
            <p className="px-4 pt-3 text-[13px] font-medium text-soft">Sessions on no work item</p>
            <ul className="divide-y divide-line">{loose.map((s) => <SessionRow key={s.id} s={s} onStop={act} project={pr.data ? at.session(s.id) : undefined} />)}</ul>
          </div>
        )}
      </Card>
    </div>
  )
}
