// Cockpit: the Needs you queue on the left, grouped by urgency (ST-232), PR counts, today's capacity and the next slots on the right (ST-168).
import { Minus, OctagonAlert, Plus } from 'lucide-react'
import { useEffect, useState, type ReactNode } from 'react'
import { list, post, sent, read, Unreachable, type Obj, type Result } from '../api.ts'
import { outcomeLine } from '../card.ts'
import { capacityText } from '../agenda.ts'
import { capacitySetInput, needsQueue, nextSlots, oneAsk, slotsEmpty, toCapacity, todayIso, unroutedEntries, type NeedItem } from '../cockpit.ts'
import { sessionsRunning } from '../counters.ts'
import { CHANTIER_LIST } from '../progress.ts'
import { hm, toSession, type Session } from '../model.ts'
import { ACTION as PROGRESS, needsEntries, ofProject, progressInput, storiesNotRead } from '../progress.ts'
import { ACTION as PROJECTS, NO_PROJECT, placement } from '../projects.ts'
import { toQuestions } from '../kg.ts'
import { LEFT, toLeft } from '../left.ts'
import { projectOf } from '../roadmap.ts'
import { href, useRoute } from '../route.ts'
import { useScope } from '../scope.ts'
import { useCalendar, useLastRead, useProjects, useRead, useReviewCounts, useStore } from '../store.tsx'
import { clock, toTimeline } from '../timeline.ts'
import { Badge, Button, Card, CardHead, cx, Empty, Loading, Emblem, PageHead, CardLabel } from '../ui.tsx'
import { cardNeed, handleOf, phaseNeed, questionNeed, rowNeeds, sessionLink, sessionNeeds, type Need } from '../needs.ts'
import { asksDecision, askHref, looseAsks, needsRows, sessionWait, type WorkRow } from '../work.ts'
import { deadlines, diagnose, GROUPS, ORDER, plain, projectWords, rankCard, ranked, rankRow, rankSession, type Diagnosis, type Group, type Rank } from '../urgency.ts'
import { useKeptScroll } from '../kept.ts'
import { UnsettledList } from './Unsettled.tsx'
import { workFixture } from '../workFixture.ts'
import { useSteady, useWorkRows } from '../workSource.tsx'
import { Panel } from './Panel.tsx'
import { NeedEntry } from './Need.tsx'
import { Results, useResults } from './Results.tsx'
import { quiet } from '../results.ts'
import { NOT_READ } from './Sessions.tsx'
import { useStories } from './Story.tsx'
import { VerbBar } from './VerbBar.tsx'

const ENVS = ['employer', 'personal'] as const
const QLIST = 'anvil.kg.question.list'
const GLIST = 'agents.gesture.list'

function Capacity({ env, date }: { env: string; date: string }) {
  const s = useStore()
  const real = s.can(['plan.capacity.show', 'plan.capacity.set']).real
  const r = useRead('plan.capacity.show', { date, environment: env }, real)
  const cap = r?.ok ? toCapacity(r.data) : null
  const step = async (dir: -1 | 1) => {
    if (!cap) return
    s.setSay(outcomeLine(await sent(post('plan.capacity.set', { ...capacitySetInput(date, cap.minutes, dir), environment: env }))))
    s.reload()
  }
  return (
    <div className="flex items-center gap-1.5 text-xs text-soft">
      <span className="w-16 capitalize">{env}</span>
      <Button size="icon" v="ghost" aria-label={`Less capacity, ${env}`} disabled={!cap || cap.minutes <= 0} onClick={() => void step(-1)}><Minus className="size-4" /></Button>
      <span className="w-16 text-center text-sm font-medium text-ink tabular-nums">{cap ? capacityText(cap).text : '–'}</span>
      <Button size="icon" v="ghost" aria-label={`More capacity, ${env}`} disabled={!cap || cap.minutes >= 1440} onClick={() => void step(1)}><Plus className="size-4" /></Button>
      {cap?.overridden && <span>(base {hm(cap.base)})</span>}
    </div>
  )
}

/** One entry of the list: `count` is the number of questions it asks. */
type Entry = { key: string; rank: Rank; count: number; render: () => ReactNode }
/** Records a diagnosis shows before it folds the rest. */
const UNFOLDED = 8

function DiagnosisEntry({ d, projectOf }: { d: Diagnosis; projectOf: (w: WorkRow) => string }) {
  const projects = d.items.map((i) => projectOf(i.row))
  const shared = new Set(projects).size === 1 ? projects[0] : ''
  const records = (from: number, to?: number) => (
    <ul className="mt-1 space-y-1 text-sm">
      {d.items.slice(from, to).map((i, n) => (
        <li key={i.row.key} className="break-words">
          <a className="inline-flex min-h-11 items-center underline md:min-h-0" href={href({ page: 'roadmap', project: i.row.view?.project || undefined, g: i.id })}>{i.title ? `${i.id} · ${i.title}` : i.id}</a>
          {i.detail && <span>: {i.detail}</span>}
          {!shared && <span className="text-soft"> ({projects[from + n]})</span>}
        </li>
      ))}
    </ul>
  )
  const more = d.items.length - UNFOLDED
  return (
    <article data-diagnosis={d.key} className="px-4 py-3">
      <h3 className="text-base font-medium text-ink">{d.question}</h3>
      {shared && <p className="text-sm break-words text-soft">{shared}</p>}
      {records(0, UNFOLDED)}
      {more > 0 && (
        <details>
          <summary className="min-h-11 cursor-pointer py-3 text-sm md:min-h-8 md:py-1.5">{more} more {more === 1 ? 'record' : 'records'}</summary>
          {records(UNFOLDED)}
        </details>
      )}
      <p data-clears className="mt-2 text-sm text-soft"><span className="font-medium text-ink">To clear:</span> {d.clears}</p>
    </article>
  )
}

function GroupHead({ id, count, partial }: { id: Group; count: number; partial: boolean }) {
  const g = GROUPS.find((x) => x.id === id)!
  const now = id === 'now'
  return (
    <div data-group={id} className={cx('px-4 py-3', now ? 'border-l-4 border-l-attention bg-attention/10' : 'bg-hover')}>
      <h2 className={cx('flex items-center gap-2 font-medium text-ink', id === 'tidy' ? 'text-base' : 'text-lg')}>
        {now && <OctagonAlert className="size-5 shrink-0" aria-hidden />}
        {g.title} · {partial ? 'at least ' : ''}{count}
      </h2>
      <p className="text-sm text-soft">{g.why}</p>
    </div>
  )
}

export function Cockpit() {
  const s = useStore()
  const r = useRoute()
  const [scope] = useScope()
  useCalendar()
  const pr = useProjects()
  const at = placement(pr.data)
  const rows = pr.data?.projects ?? []
  const envOf = (p: string) => rows.find((x) => x.name === p)?.environment || undefined
  const stories = useStories()
  const plans = [...new Map(rows.flatMap((p) => needsEntries(stories ? ofProject(stories, p.repos) : []).map((e) => [e.id, { ...e, project: p.name }] as const))).values()]
  const qNeed = s.can([QLIST])
  const [qr, setQr] = useState<Result | null>(null)
  useEffect(() => {
    if (!qNeed.real) return
    let alive = true
    read(QLIST, { state: 'open' }).then((x) => alive && setQr(x)).catch((e) => { if (!(e instanceof Unreachable)) throw e })
    return () => { alive = false }
  }, [qNeed.real, s.gen])
  const questions = qr?.ok ? toQuestions(qr.data as Obj).map((x) => ({ id: x.id, kind: 'question', key: x.statement, state: x.state, domain: [], codomain: [] })) : []
  const work = useWorkRows()
  const queue = needsQueue({ cards: work.fixture ? work.cards : s.cards, questions, plans, projectOf: (id) => (at.request(id).project === 'No project' ? undefined : at.request(id).project), envOf }, scope)
  const needs = needsRows(work.rows ?? [])
  // Every row's questions, before the diagnoses take rows away: a plan review is never asked twice.
  const asks = oneAsk(queue, needs.filter((w) => asksDecision(w)).map((w) => w.key))
  const loose = looseAsks(work.sessions)
  const canLeft = s.can([LEFT]).real
  const left = useRead(LEFT, {}, canLeft)
  const dated = !work.fixture && left?.ok ? toLeft(left.data as Obj) : null
  const due = (w: WorkRow) => (dated ? deadlines(dated, w.story?.repo) : new Map())
  // The pilot's questions no work item takes: they have no project, so every scope shows them (ST-245 rule 6).
  const itemsReal = s.can([CHANTIER_LIST]).real
  const items = useRead(CHANTIER_LIST, {}, itemsReal)
  const unrouted = !work.fixture && items?.ok ? unroutedEntries(items.data as Obj) : null
  // Where each source of the page stands (ST-232 R-9); the fixture reads none.
  const stateFrom = (real: boolean, x: Result | null) => (!s.loaded ? 'reading' : !real ? 'read' : !x ? 'reading' : x.ok ? 'read' : 'failed')
  const projectsReal = s.can([PROJECTS]).real
  const projects = stateFrom(projectsReal, useRead(PROJECTS, {}, projectsReal))
  const progress = useRead(PROGRESS, progressInput(), s.can([PROGRESS]).real)
  const unreadStories = storiesNotRead(progress)
  const gesturesReal = s.can([GLIST]).real
  const requestList = useRead(GLIST, {}, gesturesReal)
  const gestures = stateFrom(gesturesReal, requestList)
  // The store drops an active request it cannot show: counted here, so it is never silently absent.
  const hidden = s.loaded && requestList?.ok ? list(requestList.data, 'gestures').filter((g) => g.status === 'active' && !s.cards.some((x) => x.id === g.id)).length : 0
  const sources = work.fixture ? [] : [
    ["the agents' sessions", !s.loaded || work.reading ? 'reading' : work.rows ? 'read' : 'failed'],
    ['what the agents wait for', work.rows && !work.settled ? 'reading' : 'read'],
    ['the requests', gestures],
    [unreadStories.length ? `the stories of ${unreadStories.join('; ')}` : 'the stories', unreadStories.length ? 'failed' : stateFrom(s.can([PROGRESS]).real, progress)],
    ['the knowledge questions', stateFrom(qNeed.real, qr)],
    ['the projects', projects],
    ["the pilot's questions", items?.ok && !unrouted ? 'failed' : stateFrom(itemsReal, items)],
  ]
  if (hidden > 0) sources.push([`${hidden} request${hidden === 1 ? '' : 's'}`, 'failed'])
  const named = (state: string) => sources.filter((x) => x[1] === state).map((x) => x[0]).join(', ')
  const [reading, failed] = [named('reading'), named('failed')]
  const complete = !reading && !failed
  const results = useResults()
  const resultsKnown = !results.real || !!results.rows || !!results.note // their card adds to the page height
  const scroller = useKeptScroll('needs', !reading && resultsKnown)
  const partial = !complete || (!!work.rows && !work.viewRead) // some work may be missing from the counts
  const kpi = useReviewCounts()
  const agentsReal = s.can(['agents.session.list']).real
  const sl = useLastRead('agents.session.list', {}, agentsReal)
  const running = sl?.ok ? sessionsRunning(list(sl.data, 'sessions').flatMap((o) => toSession(o) ?? []), scope, pr.data) : null
  const date = todayIso(new Date())
  const tl = useRead('plan.day.timeline', {}, s.can(['plan.day.timeline']).real)
  const t = tl?.ok ? toTimeline(tl.data) : null
  const slots = t ? nextSlots(t, 3) : []
  const now = Date.now()
  const local = (to: string) => (work.fixture && to === '#/agents' ? href({ page: 'agents', m: 'fixture' }) : to)
  const requests = work.fixture ? work.cards : s.cards
  const askNeed = (n: NeedItem): Need => {
    if (n.kind === 'kg_question') return questionNeed(n.title)
    const card = n.kind === 'gesture' && requests.find((c) => c.id === n.ref)
    return card ? cardNeed(card) : phaseNeed('plan', 0, { declared: true })
  }
  /** The work item of the session that deposited a request. */
  const itemOf = (id: string) => work.sessions.find((x) => x.id === requests.find((c) => c.id === id)?.session)?.chantier
  const askRow = (n: NeedItem, rank: Rank) => {
    const to = n.kind === 'gesture' ? href({ page: 'cockpit', g: n.ref }) : href({ page: n.kind === 'kg_question' ? 'knowledge' : 'roadmap', project: n.kind === 'plan_review' ? n.project : undefined, g: n.kind === 'plan_review' ? n.ref : undefined })
    const item = n.kind === 'gesture' ? itemOf(n.ref) : n.kind === 'plan_review' ? n.title : undefined
    return (
      <NeedEntry need={askNeed(n)} critical={n.critical} production={rank.production} reasons={rank.reasons} project={projectWords(n.project ?? NO_PROJECT)} item={item ? { text: item } : undefined}
        link={{ label: n.kind === 'gesture' ? 'Open the request' : n.kind === 'kg_question' ? 'Answer in Knowledge' : 'Review and decide', href: to }} />
    )
  }
  /** A plan review or a question: only declared, no agent is known to be stopped on it. */
  const declaredRank = (n: NeedItem): Rank => ({ ...plain, group: 'you', critical: n.critical, declared: true, reasons: [n.kind === 'kg_question' ? 'An open question in Knowledge' : 'Its record waits for your review of the plan'] })
  const rankAsk = (n: NeedItem) => {
    const card = n.kind === 'gesture' && requests.find((c) => c.id === n.ref)
    return card ? rankCard(card, now, work.sessions.find((x) => x.id === card.session)) : declaredRank(n)
  }
  const looseRow = (x: Session, reasons: string[]) => sessionNeeds(x, sessionWait(x, { now })).map((n, i) => (
    <NeedEntry key={n.nature} need={n} reasons={i === 0 ? reasons : undefined} project={projectWords(x.project || at.session(x.id))} link={n.nature === 'delivery' ? null : { ...sessionLink(x.id), href: local('#/agents') }}>
      {n.nature === 'delivery' && <UnsettledList session={x.id} fixture={work.fixture} />}
    </NeedEntry>
  ))
  const projectOfRow = (w: WorkRow) => {
    const first = w.sessions[0]?.s
    return projectWords(w.view?.project || w.story?.project || (w.story ? projectOf(w.story.repo, rows) : first ? first.project || at.session(first.id) : NO_PROJECT), w)
  }
  const itemRow = (w: WorkRow, reasons: string[]) => {
    const project = projectOfRow(w)
    return (
      <>
        <div className="divide-y divide-line">
          {rowNeeds(w, now).map((n, i) => {
            const link = handleOf(w, n)
            return (
              <NeedEntry key={n.session ? `${n.session}-${n.nature}` : 'item'} need={n} reasons={i === 0 ? reasons : undefined} project={project} item={{ text: w.title, href: local(askHref(w)) }} link={link && { ...link, href: local(link.href) }}>
                {n.nature === 'delivery' && n.session && <UnsettledList session={n.session} fixture={work.fixture} />}
              </NeedEntry>
            )
          })}
        </div>
        {/* A fixed place: an entry that comes or goes must not drop the note being typed. */}
        <div className="px-4 pb-2 empty:hidden"><VerbBar verbs={w.view?.verbs ?? []} project={w.view?.project ?? ''} what={w.title} fixture={work.fixture} /></div>
      </>
    )
  }
  const { rest, diagnoses } = diagnose(needs, work.rows ?? [])
  const entries = useSteady(ranked<Entry>([
    ...loose.map((x): Entry => {
      const rank = rankSession(x, now)
      return { key: `s:${x.id}`, rank, count: sessionNeeds(x, sessionWait(x, { now })).length, render: () => looseRow(x, rank.reasons) }
    }),
    ...rest.map((w): Entry => {
      const rank = rankRow(w, now, work.rows ?? [], due(w))
      return { key: `w:${w.key}`, rank, count: rowNeeds(w, now).length, render: () => itemRow(w, rank.reasons) }
    }),
    ...asks.map((n): Entry => {
      const rank = rankAsk(n)
      return { key: n.key, rank, count: 1, render: () => askRow(n, rank) }
    }),
    ...(unrouted ?? []).map((u): Entry => (
      { key: u.key, rank: { ...plain, group: 'you', reasons: [] }, count: 1, render: () => <NeedEntry need={u.need} project="" link={u.link} /> }
    )),
  ]))
  const total = entries.reduce((n, e) => n + e.count, 0)
  const records = diagnoses.reduce((n, d) => n + d.items.length, 0)
  const group = (id: Rank['group']) => {
    const mine = entries.filter((e) => e.rank.group === id)
    return mine.length === 0 ? [] : [<GroupHead key={`h:${id}`} partial={partial} id={id} count={mine.reduce((n, e) => n + e.count, 0)} />, ...mine.map((e) => <div key={e.key}>{e.render()}</div>)]
  }
  // One flat list of siblings: an entry that changes group keeps its typed note (ST-232 R-8).
  const listed = [
    ...group('now'),
    ...group('you'),
    ...(records > 0 ? [<GroupHead key="h:tidy" partial={partial} id="tidy" count={records} />, ...diagnoses.map((d) => <div key={`d:${d.key}`}><DiagnosisEntry d={d} projectOf={projectOfRow} /></div>)] : []),
  ]
  const none = quiet(results) ? 'Nothing waits for you' : 'No request waits for you'
  const nothing = complete && work.rows && work.viewRead && entries.length === 0
  return (
    <div ref={scroller} className="space-y-6">
      <PageHead title="Needs you" kicker={new Date().toLocaleDateString('en-GB', { weekday: 'long', day: 'numeric', month: 'long' })} />
      <div className="grid grid-cols-1 gap-6 md:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
        <div className="min-w-0 space-y-4 self-start">
          <Card className="overflow-hidden">
            <CardHead title={`Waiting for you · ${partial ? 'at least ' : ''}${total}`} sub={ORDER} />
            <div data-rows className="divide-y divide-line border-t border-line">
              {reading && <p role="status" className="px-4 py-2 text-sm">Reading… {reading}.</p>}
              {work.rows && work.settled && !work.viewRead && <p className="px-4 py-2 text-sm">{NOT_READ}</p>}
              {failed && <p role="status" className="px-4 py-2 text-sm">Not read: {failed}. Work that waits for you may be missing here.</p>}
              {!s.loaded && <Loading />}
              {work.fixture && <p className="px-4 py-2 text-sm text-soft"><Badge>Fixture</Badge> The work items below are fixtures.</p>}
              {work.stale && <p role="status" className="px-4 py-2 text-sm text-attention">{work.stale}</p>}
              {s.loaded && !work.fixture && !left?.ok && <p role="status" className="px-4 py-2 text-sm text-attention">{canLeft && !left ? 'Deadlines are being read: the order does not use them yet.' : 'Deadlines could not be read: the order does not use them.'}</p>}
              {nothing && records === 0 && <Empty art={<Emblem className="mb-3 w-56" />} title={none} sub="Agents ask here when they need you." />}
              {nothing && records > 0 && <p className="px-4 py-3 font-medium">{none}</p>}
              {listed}
            </div>
          </Card>
          <Results served={results} fixture={work.fixture ? workFixture(now).results : undefined} />
        </div>
        <div className="space-y-4">
          <Card className="px-4 py-3.5">
            <CardLabel>Pull requests</CardLabel>
            <p className="mt-1 text-2xl leading-none font-medium tracking-tight tabular-nums"><a className="hover:underline" href={href({ page: 'review' })}>{kpi.reviewOpen}</a></p>
            <p className="mt-2 text-xs text-soft">open non-draft, mine included · {kpi.reviewDrafts} drafts</p>
            <p className="mt-1 text-xs text-soft"><span className={cx('font-medium tabular-nums', kpi.reviewWaiting > 0 && 'text-ink')}>{kpi.reviewWaiting}</span> waiting for your review</p>
          </Card>
          {agentsReal && (
            <Card className="px-4 py-3.5">
              <CardLabel>Agents</CardLabel>
              <p className="mt-1 text-sm"><a className="hover:underline" href={href({ page: 'agents' })}><span className="font-medium tabular-nums">{running ?? '–'}</span> working</a></p>
            </Card>
          )}
          <Card className="space-y-1 px-4 py-3.5">
            <CardLabel>Today's capacity</CardLabel>
            {ENVS.filter((e) => scope.env === 'all' || scope.env === e).map((e) => <Capacity key={e} env={e} date={date} />)}
          </Card>
          <Card className="px-4 py-3.5">
            <CardLabel>Next 3 slots</CardLabel>
            {slots.length === 0 ? <p className="mt-1 text-xs text-soft">{slotsEmpty(t ? t.agenda : null)}</p> : (
              <ul className="mt-1 space-y-1 text-sm">
                {slots.map((x) => <li key={`${x.from}-${x.title}`} className="flex gap-2"><span className="w-24 tabular-nums text-soft">{clock(x.from)}–{clock(x.to)}</span><span className="truncate">{x.title || 'Event'}</span></li>)}
              </ul>
            )}
          </Card>
        </div>
      </div>
      <Panel id={r.g} />
    </div>
  )
}
