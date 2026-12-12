// Cockpit: the Needs you queue on the left, PR counts, today's capacity and the next slots on the right (ST-168).
import { HelpCircle, Inbox, ListChecks, Minus, Plus } from 'lucide-react'
import { useEffect, useState } from 'react'
import { list, post, read, Unreachable, type Obj, type Result } from '../api.ts'
import { outcomeLine } from '../card.ts'
import { capacityText } from '../agenda.ts'
import { capacitySetInput, needsQueue, nextSlots, slotsEmpty, toCapacity, todayIso, type NeedItem } from '../cockpit.ts'
import { sessionsRunning } from '../counters.ts'
import { hm, toSession } from '../model.ts'
import { needsEntries, ofProject } from '../progress.ts'
import { placement } from '../projects.ts'
import { toQuestions } from '../kg.ts'
import { go, href, useRoute } from '../route.ts'
import { useScope } from '../scope.ts'
import { useCalendar, useLastRead, useProjects, useRead, useReviewCounts, useStore } from '../store.tsx'
import { clock, toTimeline } from '../timeline.ts'
import { Badge, Button, Card, CardHead, cx, Empty, Loading } from '../ui.tsx'
import { Panel } from './Panel.tsx'
import { useStories } from './Story.tsx'

const ENVS = ['employer', 'personal'] as const
const QLIST = 'arbitre.kg.question.list'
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
    <div className="flex items-center gap-1.5 text-xs text-zinc-600">
      <span className="w-16 capitalize">{env}</span>
      <Button size="icon" v="ghost" aria-label={`Less capacity, ${env}`} disabled={!cap || cap.minutes <= 0} onClick={() => void step(-1)}><Minus className="size-4" /></Button>
      <span className="w-16 text-center text-sm font-semibold text-zinc-900 tabular-nums">{cap ? capacityText(cap).text : '–'}</span>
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
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">Cockpit</h1>
        <p className="text-zinc-600">{new Date().toLocaleDateString('en-GB', { weekday: 'long', day: 'numeric', month: 'long' })}</p>
      </div>
      <div className="grid grid-cols-[minmax(0,2fr)_minmax(0,1fr)] gap-6">
        <Card className="overflow-hidden self-start">
          <CardHead title={`Needs you · ${queue.length}`} sub="Critical first, then requests, plan reviews and memory questions." />
          <div className="divide-y divide-zinc-100 border-t border-zinc-100">
            {!s.loaded && <Loading />}
            {queue.map((n) => (
              <button key={n.key} onClick={() => open_(n)} className="flex w-full cursor-pointer items-center gap-3 px-4 py-3 text-left hover:bg-zinc-50">
                {n.kind === 'kg_question' ? <HelpCircle className="size-4 text-zinc-500" aria-hidden /> : n.kind === 'plan_review' ? <ListChecks className="size-4 text-zinc-500" aria-hidden /> : <Inbox className="size-4 text-zinc-500" aria-hidden />}
                <span className="min-w-0 flex-1">
                  <span className="block truncate font-medium">{n.title}</span>
                  {n.project && <span className="text-xs text-zinc-600">{n.project}</span>}
                </span>
                {n.critical && <Badge className="bg-rose-700 text-white">Critical</Badge>}
                <Badge>{WORD[n.kind]}</Badge>
              </button>
            ))}
            {s.loaded && queue.length === 0 && <Empty icon={Inbox} title="Nothing waits for you" sub="Agents ask here when they need you." />}
          </div>
        </Card>
        <div className="space-y-4">
          <Card className="px-4 py-3.5">
            <p className="text-xs font-medium text-zinc-600">Pull requests</p>
            <p className="mt-1 text-[28px] leading-none font-semibold tracking-tight tabular-nums"><a className="hover:underline" href={href({ page: 'review' })}>{kpi.reviewOpen}</a></p>
            <p className="mt-2 text-xs text-zinc-600">open non-draft, mine included · {kpi.reviewDrafts} drafts</p>
            <p className="mt-1 text-xs text-zinc-600"><span className={cx('font-semibold tabular-nums', kpi.reviewWaiting > 0 && 'text-zinc-900')}>{kpi.reviewWaiting}</span> waiting for your review</p>
          </Card>
          {agentsReal && (
            <Card className="px-4 py-3.5">
              <p className="text-xs font-medium text-zinc-600">Agents</p>
              <p className="mt-1 text-[13px]"><a className="hover:underline" href={href({ page: 'agents' })}><span className="font-semibold tabular-nums">{running ?? '–'}</span> working</a></p>
            </Card>
          )}
          <Card className="space-y-1 px-4 py-3.5">
            <p className="text-xs font-medium text-zinc-600">Today's capacity</p>
            {ENVS.filter((e) => scope.env === 'all' || scope.env === e).map((e) => <Capacity key={e} env={e} date={date} />)}
          </Card>
          <Card className="px-4 py-3.5">
            <p className="text-xs font-medium text-zinc-600">Next 3 slots</p>
            {slots.length === 0 ? <p className="mt-1 text-xs text-zinc-600">{slotsEmpty(t ? t.agenda : null)}</p> : (
              <ul className="mt-1 space-y-1 text-[13px]">
                {slots.map((x) => <li key={`${x.from}-${x.title}`} className="flex gap-2"><span className="w-24 tabular-nums text-zinc-600">{clock(x.from)}–{clock(x.to)}</span><span className="truncate">{x.title || 'Event'}</span></li>)}
              </ul>
            )}
          </Card>
        </div>
      </div>
      <Panel id={r.g} />
    </div>
  )
}
