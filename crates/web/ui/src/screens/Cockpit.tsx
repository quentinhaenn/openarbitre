// Cockpit: the Needs you queue on the left, PR counts, today's capacity and the next slots on the right (ST-168).
import { HelpCircle, Inbox, ListChecks, Minus, Plus } from 'lucide-react'
import { useEffect, useState } from 'react'
import { list, post, read, Unreachable, type Obj, type Result } from '../api.ts'
import { outcomeLine } from '../card.ts'
import { capacityText } from '../agenda.ts'
import { capacitySetInput, needsQueue, nextSlots, oneAsk, slotsEmpty, toCapacity, todayIso, type NeedItem } from '../cockpit.ts'
import { sessionsRunning } from '../counters.ts'
import { hm, toSession } from '../model.ts'
import { needsEntries, ofProject } from '../progress.ts'
import { placement } from '../projects.ts'
import { toQuestions } from '../kg.ts'
import { go, href, useRoute } from '../route.ts'
import { useScope } from '../scope.ts'
import { useCalendar, useLastRead, useProjects, useRead, useReviewCounts, useStore } from '../store.tsx'
import { clock, toTimeline } from '../timeline.ts'
import { Badge, Button, Card, CardHead, cx, Empty, Loading, Emblem, PageHead, CardLabel } from '../ui.tsx'
import { Rune } from '../marks.tsx'
import { asksDecision, askHref, lastKnownLine, looseSessions, needsRows, owesSettling, sessionWait, BAND_WORDS } from '../work.ts'
import { useKeptScroll } from '../kept.ts'
import { UnsettledList } from './Unsettled.tsx'
import { useWorkRows } from '../workSource.tsx'
import { Panel } from './Panel.tsx'
import { Blocked, NOT_READ } from './Sessions.tsx'
import { useStories } from './Story.tsx'
import { VerbBar } from './VerbBar.tsx'

const ENVS = ['employer', 'personal'] as const
const QLIST = 'anvil.kg.question.list'
const WORD: Record<NeedItem['kind'], string> = { gesture: 'Request', kg_question: 'Question', plan_review: 'Plan review' }

function Capacity({ env, date }: { env: string; date: string }) {
  const s = useStore()
  const real = s.can(['plan.capacity.show', 'plan.capacity.set']).real
  const r = useRead('plan.capacity.show', { date, environment: env }, real)
  const cap = r?.ok ? toCapacity(r.data) : null
  const step = async (dir: -1 | 1) => {
    if (!cap) return
    try {
      const x: Result = await post('plan.capacity.set', { ...capacitySetInput(date, cap.minutes, dir), environment: env })
      s.setSay(outcomeLine(x))
    } catch {
      s.setSay({ ok: false, text: 'The server cannot be reached.' })
    }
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

export function Cockpit() {
  const s = useStore()
  const r = useRoute()
  const [scope] = useScope()
  useCalendar()
  const pr = useProjects()
  const at = placement(pr.data)
  const rows = pr.data?.projects ?? []
  const envOf = (p: string) => rows.find((x) => x.name === p)?.environment || undefined
  const stories = useStories(rows.flatMap((p) => p.repos))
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
  const queue = needsQueue({ cards: s.cards, questions, plans, projectOf: (id) => (at.request(id).project === 'No project' ? undefined : at.request(id).project), envOf }, scope)
  const work = useWorkRows()
  const needs = needsRows(work.rows ?? [])
  const asks = oneAsk(queue, needs.filter((w) => asksDecision(w)).map((w) => w.key))
  const owing = looseSessions(work.sessions).filter(owesSettling)
  const stale = work.fixture ? '' : lastKnownLine(s.conn, !!work.rows)
  const scroller = useKeptScroll('needs', s.loaded && !!work.rows)
  const partial = work.rows ? !work.viewRead : s.loaded // some work may be missing from the count
  const kpi = useReviewCounts()
  const agentsReal = s.can(['agents.session.list']).real
  const sl = useLastRead('agents.session.list', {}, agentsReal)
  const running = sl?.ok ? sessionsRunning(list(sl.data, 'sessions').flatMap((o) => toSession(o) ?? []), scope, pr.data) : null
  const date = todayIso(new Date())
  const tl = useRead('plan.day.timeline', {}, s.can(['plan.day.timeline']).real)
  const t = tl?.ok ? toTimeline(tl.data) : null
  const slots = t ? nextSlots(t, 3) : []
  const open_ = (n: NeedItem) => (n.kind === 'gesture' ? go({ page: 'cockpit', g: n.ref }) : go({ page: n.kind === 'kg_question' ? 'knowledge' : 'roadmap', g: n.kind === 'plan_review' ? n.ref : undefined }))
  return (
    <div ref={scroller} className="space-y-6">
      <PageHead title="Needs you" kicker={new Date().toLocaleDateString('en-GB', { weekday: 'long', day: 'numeric', month: 'long' })} />
      <div className="grid grid-cols-1 gap-6 md:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
        <Card className="overflow-hidden self-start">
          <CardHead title={`Waiting for you · ${partial ? 'at least ' : ''}${asks.length + needs.length + owing.length}`} sub="Work that stopped on you first, then critical requests, plan reviews and memory questions. A normal wait stays in Work." />
          <div className="divide-y divide-line border-t border-line">
            {work.rows && !work.viewRead && <p className="px-4 py-2 text-[13px]">{NOT_READ}</p>}
            {s.loaded && !work.rows && <p className="px-4 py-2 text-[13px]">Not read: the agents' sessions. Work that stopped on you may be missing here.</p>}
            {!s.loaded && <Loading />}
            {work.fixture && <p className="px-4 py-2 text-[13px] text-soft"><Badge>Fixture</Badge> The work items below are fixtures.</p>}
            {stale && <p role="status" className="px-4 py-2 text-[13px] text-attention">{stale}</p>}
            {needs.map((w) => {
              const to = askHref(w)
              return (
                <div key={w.key} className="flex flex-wrap items-start gap-3 px-4 py-3">
                  <Rune id="naudiz" className={cx('mt-0.5 shrink-0', w.band === 'trouble' ? 'text-error' : 'text-attention')} />
                  <div className="min-w-0 flex-1 basis-48 break-words">
                    <a className="flex min-h-11 items-center font-medium underline md:min-h-8" href={work.fixture && to === '#/agents' ? href({ page: 'agents', m: 'fixture' }) : to}>{w.title}</a>
                    <Blocked row={w} />
                    {w.wait.resume && <span className="block text-[13px] text-soft">{w.wait.resume}</span>}
                    <VerbBar verbs={w.view?.verbs ?? []} project={w.view?.project ?? ''} what={w.title} fixture={work.fixture} />
                    {w.sessions.filter((v) => owesSettling(v.s)).map((v) => (
                      <div key={v.s.id}>
                        <p className="text-[13px] font-medium">Session {v.s.id}</p>
                        <UnsettledList session={v.s.id} fixture={work.fixture} />
                      </div>
                    ))}
                  </div>
                  <Badge>{w.band === 'you' ? 'Work' : BAND_WORDS[w.band]}</Badge>
                </div>
              )
            })}
            {owing.map((x) => (
              <div key={x.id} className="flex flex-wrap items-start gap-3 px-4 py-3">
                <Rune id="naudiz" className="mt-0.5 shrink-0 text-attention" />
                <div className="min-w-0 flex-1 basis-48 break-words">
                  <a className="flex min-h-11 items-center font-medium underline md:min-h-8" href={work.fixture ? href({ page: 'agents', m: 'fixture' }) : '#/agents'}>{x.orchestrates ? 'Orchestrator' : x.role || x.id}</a>
                  <span className="block text-[13px]">{sessionWait(x, { now: Date.now() }).cause}</span>
                  <UnsettledList session={x.id} fixture={work.fixture} />
                </div>
              </div>
            ))}
            {asks.map((n) => (
              <button key={n.key} onClick={() => open_(n)} className="flex w-full cursor-pointer items-center gap-3 px-4 py-3 text-left hover:bg-page">
                {n.kind === 'kg_question' ? <HelpCircle className="size-4 text-soft" aria-hidden /> : n.kind === 'plan_review' ? <ListChecks className="size-4 text-soft" aria-hidden /> : <Inbox className="size-4 text-soft" aria-hidden />}
                <span className="min-w-0 flex-1">
                  <span className="block truncate font-medium">{n.title}</span>
                  {n.project && <span className="text-xs text-soft">{n.project}</span>}
                </span>
                {n.critical && <Badge className="bg-error text-on-status">Critical</Badge>}
                <Badge>{WORD[n.kind]}</Badge>
              </button>
            ))}
            {s.loaded && work.rows && work.viewRead && asks.length === 0 && needs.length === 0 && owing.length === 0 && <Empty art={<Emblem className="mb-3 w-56" />} title="Nothing waits for you" sub="Agents ask here when they need you." />}
          </div>
        </Card>
        <div className="space-y-4">
          <Card className="px-4 py-3.5">
            <CardLabel>Pull requests</CardLabel>
            <p className="mt-1 text-[28px] leading-none font-medium tracking-tight tabular-nums"><a className="hover:underline" href={href({ page: 'review' })}>{kpi.reviewOpen}</a></p>
            <p className="mt-2 text-xs text-soft">open non-draft, mine included · {kpi.reviewDrafts} drafts</p>
            <p className="mt-1 text-xs text-soft"><span className={cx('font-medium tabular-nums', kpi.reviewWaiting > 0 && 'text-ink')}>{kpi.reviewWaiting}</span> waiting for your review</p>
          </Card>
          {agentsReal && (
            <Card className="px-4 py-3.5">
              <CardLabel>Agents</CardLabel>
              <p className="mt-1 text-[13px]"><a className="hover:underline" href={href({ page: 'agents' })}><span className="font-medium tabular-nums">{running ?? '–'}</span> working</a></p>
            </Card>
          )}
          <Card className="space-y-1 px-4 py-3.5">
            <CardLabel>Today's capacity</CardLabel>
            {ENVS.filter((e) => scope.env === 'all' || scope.env === e).map((e) => <Capacity key={e} env={e} date={date} />)}
          </Card>
          <Card className="px-4 py-3.5">
            <CardLabel>Next 3 slots</CardLabel>
            {slots.length === 0 ? <p className="mt-1 text-xs text-soft">{slotsEmpty(t ? t.agenda : null)}</p> : (
              <ul className="mt-1 space-y-1 text-[13px]">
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
