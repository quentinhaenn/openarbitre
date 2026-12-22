// Sessions (frame 03a): supervision list, state, stop and start (`agents.session.*`); the chat is the agent panel.
import { Bot, Eraser, Plus, Square } from 'lucide-react'
import { Rune } from '../marks.tsx'
import { useSteady, useWorkRows } from '../workSource.tsx'
import { StoriesNotRead } from './Story.tsx'
import { blockingLine, lastLine } from '../view.ts'
import { VerbBar } from './VerbBar.tsx'
import { UnsettledList } from './Unsettled.tsx'
import { kept, useKeptScroll } from '../kept.ts'
import { offeredProject } from '../workScope.ts'
import { authorityFor, BAND_WORDS, countsLine, hhmm, looseSessions, owesSettling, sessionFacts, type Band, type SessionView, type WorkRow } from '../work.ts'
import { useEffect, useState } from 'react'
import { isUnknown, list, post, sent, type Result } from '../api.ts'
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

/** Stop a session (or any write on a session): say the outcome, then re-read; true when the server accepted. */
export function useSessionAct() {
  const st = useStore()
  return async (p: Promise<Result>) => {
    const r = await sent(p)
    st.setSay(outcomeLine(r))
    st.reload()
    return r.ok
  }
}

export function SessionRow({ s, onStop, project, note, fixture, attempt }: { s: Session; onStop: (p: Promise<Result>) => Promise<unknown>; project?: string; note?: string; fixture?: boolean; attempt?: number }) {
  const quiet = s.lifecycle ? undefined : silentLine(s) // with a lifecycle, silence is only an age (in the signal)
  const facts = sessionFacts(s, { attempt, now: Date.now() }).join(' · ')
  const { presence } = useStore()
  const cmd = attachCommand(s)
  return (
    <li>
      <div className="flex flex-wrap items-center gap-3 px-4 py-3">
        <span className={cx('size-2 shrink-0 rounded-full', SHOWN[shownOf(s)].dot)} aria-hidden />
        <div className="min-w-0 flex-1 basis-48">
          <p className="truncate font-medium">{s.orchestrates ? 'Orchestrator' : s.role || s.id}{s.orchestrates && <span className="ml-2 text-xs font-normal text-soft">runs {s.orchestrates}</span>}{s.chantier && !s.orchestrates && <span className="ml-2 text-xs font-normal text-soft">story {s.chantier}</span>}{project && <span className="ml-2 text-xs font-normal text-soft">{project}</span>}</p>
          <p className="truncate text-xs text-soft" title={s.copy}>{s.tool} · {s.branch} · {s.copy.split('/').pop()}</p>
          {facts && <p className="text-sm text-soft">{facts}</p>}
          {note && <p className="text-xs text-soft">{note}</p>}
          {quiet && <p className="text-sm text-error">{quiet}</p>}
          {s.alert && <p className="text-sm text-attention">{s.alert}</p>}
        </div>
        <Badge>{SHOWN[shownOf(s)].label}</Badge>
        {cmd && <Button size="sm" v="ghost" disabled={fixture || presence?.open !== true} title={presence?.open === true ? undefined : refusalSentence('presence_required', '')} onClick={() => openTerminal({ dir: s.copy, label: `attach ${s.id}`, run: cmd })}>Terminal</Button>}
        {live(s) && !s.verbs?.length && <Button size="sm" v="ghost" disabled={fixture} className="text-error" onClick={() => void onStop(post('agents.session.stop', { id: s.id }))}><Square className="size-3.5" aria-hidden />Stop</Button>}
      </div>
      {s.verbs && <div className="px-4 pb-2 empty:hidden"><VerbBar verbs={s.verbs} project="" what={`session ${s.id}`} fixture={fixture} /></div>}
      {owesSettling(s) && <div className="px-4 pb-2"><UnsettledList session={s.id} fixture={fixture} /></div>}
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

export const NOT_READ = 'Not read: what blocks each work item. The causes below come from the sessions and the story files.'

/** What blocks a row, who owns it, since when, then the wait line unless it says the same. */
export function Blocked({ row }: { row: WorkRow }) {
  const b = row.view?.blocking
  const line = b && b.condition !== 'ended' ? blockingLine(b, Date.now()) : undefined
  return (
    <>
      {line && <span className="block text-sm">{[line.what, `Owner: ${line.owner}`, line.since].filter(Boolean).join(' · ')}</span>}
      {line?.until && <span className="block text-sm">{line.until}</span>}
      {line?.also && <span className="block text-sm text-soft">Also: {line.also}</span>}
      {row.wait.cause && row.wait.cause !== line?.what && <span className="block text-sm">{row.wait.cause} {row.wait.by}</span>}
    </>
  )
}

/** One work item: the scan lines always visible, the sessions and links when opened. */
export function WorkRowView({ row, onStop, fixture }: { row: WorkRow; onStop: (p: Promise<Result>) => Promise<unknown>; fixture?: boolean }) {
  const look = BAND_LOOK[row.band]
  const w = row.wait
  const mine = new Set<unknown>(row.sessions.map((v) => v.s.id)) // their session row shows these
  const [open, setOpen] = useState(() => kept.open.has(row.key))
  const attempt = row.view?.attempt
  const authority = authorityFor(row)
  return (
    <li>
      <details open={open} onToggle={(e) => {
        if (e.target !== e.currentTarget) return // a nested details
        const now = e.currentTarget.open
        if (now) kept.open.add(row.key)
        else kept.open.delete(row.key)
        setOpen(now)
      }}>
        <summary className="flex min-h-11 cursor-pointer list-none items-start gap-3 px-4 py-3">
          <span className={cx('mt-0.5 inline-flex w-40 shrink-0 items-center gap-1.5 text-sm font-medium', look.tone)}><Rune id={look.rune} />{BAND_WORDS[row.band]}</span>
          <span className="min-w-0 flex-1">
            <span className="block font-medium">{row.title}</span>
            <span className="block text-sm text-soft">Declared: {row.step} · {row.remaining}{attempt !== undefined && ` · Attempt a${attempt}`}</span>
            {row.progress && <span className="block text-sm text-soft">Declared: latest progress at {hhmm(row.progress.at)}, {row.progress.text}{row.progress.fresh && <Badge className="ml-2 bg-hover text-ink">New since your visit</Badge>}</span>}
            <Blocked row={row} />
            {row.view?.last && <span className="block text-sm text-soft">Last step: {lastLine(row.view.last, Date.now())}</span>}
            {w.resume && <span className="block text-sm text-soft">{w.resume}</span>}
          </span>
        </summary>
        <div className="border-t border-line bg-page px-4 py-2">
          <p className="py-1 text-sm">{row.links.map((l, i) => <span key={l.href}>{i > 0 && ' · '}<a className="underline" href={l.href}>{l.label}</a></span>)}{row.links.length === 0 && <span className="text-soft">No link: nothing declared for it.</span>}</p>
          {row.view?.verbs && <VerbBar verbs={row.view.verbs.filter((v) => !mine.has(v.input.id))} project={row.view.project} what={row.title} fixture={fixture} />}
          {authority && <p className="py-1 text-sm">{authority}</p>}
          {row.sessions.length === 0 && <p className="py-1 text-sm text-soft">No session. Last observation not available: nothing runs on it.</p>}
          <ul className="divide-y divide-line">
            {row.sessions.map((v: SessionView) => <SessionRow key={v.s.id} s={v.s} onStop={onStop} note={v.signal} fixture={fixture} attempt={row.view?.attempt} />)}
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
  const [picked, setProj] = useState(route.project ?? kept.project)
  useEffect(() => {
    if (route.project) kept.project = '' // the global choice replaces the kept one
    setProj(route.project ?? kept.project)
  }, [route.project])
  const pr = useProjects()
  const proj = picked === route.project ? picked : offeredProject(picked, pr.data)
  const at = placement(pr.data)
  const [form, setForm] = useState(false)
  const [starting, setStarting] = useState(false)
  const [v, setV] = useState({ repo: '', chantier: '', role: '' })
  const [scope] = useScope()
  const every = r?.ok ? sessionsInScope(list(r.data, 'sessions').flatMap((o) => toSession(o) ?? []), scope, pr.data) : []
  const all = proj ? every.filter((s) => at.session(s.id) === proj) : every
  const need = st.can(['agents.session.list'])
  const off = !need.real
  const moduleOff = need.real ? undefined : need.moduleOff
  const act = useSessionAct()
  const idle = cleanable(all)
  const launch = async () => {
    if (starting) return
    setStarting(true)
    const ok = await act(post('agents.session.launch', v))
    setStarting(false)
    if (ok) setForm(false)
  }
  const work = useWorkRows(true, proj)
  const storyRepos = (useProjects().data?.projects ?? []).flatMap((p) => p.repos)
  const loose = looseSessions(work.sessions)
  const orchestrators = loose.filter((s) => s.orchestrates)
  const others = loose.filter((s) => !s.orchestrates)
  const rows = useSteady(work.rows ?? [])
  const scroller = useKeptScroll('work', work.settled)
  const looseList = (heading: string, ss: Session[]) => (
    <>
      <p className="px-4 pt-3 text-sm font-medium text-soft">{heading}</p>
      <ul className="divide-y divide-line">{ss.map((s) => <SessionRow key={s.id} s={s} onStop={act} fixture={work.fixture} project={pr.data ? at.session(s.id) : undefined} />)}</ul>
    </>
  )
  return (
    <div ref={scroller} className="space-y-5">
      <div className="flex items-end justify-between">
        <PageHead title="Agents" sub={work.rows ? countsLine(work.rows) : runningLine(all)} />
        {pr.data && (
          <label className="flex items-center gap-1.5 text-sm text-soft">
            Project
            <select value={proj} onChange={(e) => setProj((kept.project = e.target.value))} className="h-8 rounded-md border border-line-strong bg-surface px-1.5 text-sm">
              <option value="">All ({every.length})</option>
              {pr.data.projects.map((p) => <option key={p.name} value={p.name}>{p.name} ({p.sessions.length})</option>)}
              {pr.data.unassigned && <option value={NO_PROJECT}>{NO_PROJECT} ({pr.data.unassigned.sessions.length})</option>}
            </select>
          </label>
        )}
        {idle.length > 0 && <Button disabled={off} onClick={() => void act(Promise.all(idle.map((x) => sent(post('agents.session.stop', { id: x.id })))).then((rs) => rs.find(isUnknown) ?? rs.find((x) => !x.ok) ?? rs[0]))}><Eraser className="size-3.5" aria-hidden />Clean up {idle.length} idle</Button>}
        <Button v="primary" disabled={off} onClick={() => setForm(!form)}><Plus className="size-4" aria-hidden />Start a session</Button>
      </div>
      {form && (
        <Card className="p-4">
          <form className="grid grid-cols-3 gap-3" onSubmit={(e) => { e.preventDefault(); void launch() }}>
            {(['repo', 'chantier', 'role'] as const).map((k) => (
              <label key={k} className="text-sm text-soft">
                {k === 'chantier' ? 'Story' : k === 'repo' ? 'Repository' : 'Role'}
                <input required value={v[k]} onChange={(e) => setV({ ...v, [k]: e.target.value })} className="mt-1 h-8 w-full rounded-md border border-line-strong px-2.5" />
              </label>
            ))}
            <div className="col-span-3 flex justify-end gap-2">
              <Button type="button" v="ghost" onClick={() => setForm(false)}>Cancel</Button>
              <Button type="submit" v="primary" disabled={starting}>Start</Button>
            </div>
          </form>
        </Card>
      )}
      {moduleOff && <ModuleOff module={moduleOff} />}
      <Card className="overflow-hidden">
        <CardHead title="Work items" sub={work.fixture ? undefined : 'Observed: sessions, process. Declared: the story files. Nothing here calls a model.'} right={work.fixture ? <Badge>Fixture</Badge> : undefined} />
        {work.rows && !work.viewRead && <p className="px-4 py-2 text-sm">{NOT_READ}</p>}
        {!work.fixture && <StoriesNotRead repos={storyRepos} />}
        {!work.rows && !work.off && <Loading />}
        {work.off && <p className="px-4 py-3 text-soft">The local service does not offer the session list: nothing can be observed.</p>}
        {work.stale && <p role="status" className="px-4 py-2 text-sm text-attention">{work.stale}</p>}
        {orchestrators.length > 0 && <div className="border-b border-line">{looseList('Orchestrators', orchestrators)}</div>}
        <ul data-rows className="divide-y divide-line">
          {rows.map((row) => <WorkRowView key={row.key} row={row} onStop={act} fixture={work.fixture} />)}
        </ul>
        {work.rows && work.rows.length === 0 && <Empty icon={Bot} title="No work item here" sub="Work items appear as soon as an agent starts working." />}
        {others.length > 0 && <div className="border-t border-line">{looseList('Sessions on no work item', others)}</div>}
      </Card>
    </div>
  )
}
