// Agenda (frames 04, 04b): the day and the week in one place: capacity per environment, the calendar timeline, your list, recurring blocks, and the calendar sync. Real: plan.list, plan.day, plan.day.timeline, plan.week, plan.block.*, plan.blocks.*, plan.capacity.*, plan.arbitrate.
import { AlertCircle, ArrowDown, ArrowUp, CalendarDays, CalendarSync as SyncIcon, Check, GripVertical, LayoutList, Minus, Plus, Trash2, Undo2 } from 'lucide-react'
import { Fragment, useState } from 'react'
import { list, post, read, type Result } from '../api.ts'
import { outcomeLine } from '../card.ts'
import { dayInput, blockSetInput, blocksInScope, addDefaultProject, capacityText, loadText, itemsInScope, nowTop, projectsInScope, slot, syncView, weekDayLoad } from '../agenda.ts'
import { answerOutcome, answerWait, applyInput, applyOutcome, controls, loadWords, openQuestions, requestLink, rows, toDayProposal, toggle, warningWords, type Row } from '../day.ts'
import { countsLine, opLine, SYNC_INPUT, SYNC_NEEDS, toSync, unresolvedLine, type Sync } from '../calendarSync.ts'
import { capacitySetInput, toCapacity, todayIso } from '../cockpit.ts'
import { DAY_NEEDS, TIMELINE_NEEDS, WEEK_NEEDS } from '../greyed.ts'
import { filterItems, FILTERS, hm, positionAt, slippedLine, toDay, toItem, toProposal, type Filter, type Item, type Proposal } from '../model.ts'
import { addInput, ITEM_PROJECT, NO_PROJECT, PROJECT_ADD, PROJECT_EDIT, projectEdit, projectLabel, toItemProjects } from '../projects.ts'
import { href } from '../route.ts'
import { type Scope, useScope } from '../scope.ts'
import { calendarProblem, snapshotLabel } from '../snapshot.ts'
import { useCalendar, useProjects, useRead, useStore } from '../store.tsx'
import { clock, eventTitle, KIND, place, toTimeline } from '../timeline.ts'
import { agendaNote, applyInput as weekApplyInput, applyOutcome as weekApplyOutcome, column, dayLabel, defaultChoice, toBlocks, toWeek, unplacedLine, windowFor, type Choice, type WeekDay } from '../week.ts'
import { Badge, Button, Card, CardHead, cx, Empty, Loading, Modal, NotYet } from '../ui.tsx'

const ENVS = ['employer', 'personal'] as const
type Env = (typeof ENVS)[number]
const HOUR = 44
const ASK = 'arbitre.item.answer'
const inScopeEnvs = (scope: Scope): Env[] => ENVS.filter((e) => scope.env === 'all' || scope.env === e)

/** One environment's capacity for a day: step it, see the net and base, and an override badge. */
function Capacity({ env, date }: { env: Env; date: string }) {
  const s = useStore()
  const real = s.can(['plan.capacity.show', 'plan.capacity.set']).real
  const r = useRead('plan.capacity.show', { date, environment: env }, real)
  const cap = r?.ok ? toCapacity(r.data) : null
  const view = cap && capacityText(cap)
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
      <span className="w-24 text-center text-sm font-semibold text-zinc-900 tabular-nums">{view ? view.text : '–'}</span>
      <Button size="icon" v="ghost" aria-label={`More capacity, ${env}`} disabled={!cap || cap.minutes >= 1440} onClick={() => void step(1)}><Plus className="size-4" /></Button>
      {view?.overridden && <Badge className="bg-amber-100 text-amber-900">Override</Badge>}
    </div>
  )
}

/** The day's calendar events on the 08:00 to 20:00 grid (`plan.day.timeline`). */
function TimelineView() {
  const r = useRead('plan.day.timeline')
  const t = r?.ok ? toTimeline(r.data) : null
  if (!r) return <Loading />
  if (!t) return <p className="text-[13px] text-zinc-600">The timeline could not be read.</p>
  const note = agendaNote(t.agenda)
  const allDay = t.events.filter((e) => e.allDay)
  const now = nowTop(t.now, HOUR)
  return (
    <div className="space-y-2">
      {note && <p role="status" className="text-[13px] text-amber-900">{note}</p>}
      {t.agenda === 'none' && <p className="text-[13px] text-zinc-600">No calendar is connected: connect one with `arbitre calendar connect`.</p>}
      {allDay.length > 0 && <p className="rounded-md bg-zinc-50 px-2.5 py-1 text-xs text-zinc-600 ring-1 ring-zinc-200">{allDay.length} all-day {allDay.length === 1 ? 'event' : 'events'} on your calendar.</p>}
      <div className="relative" style={{ height: 12 * HOUR }} aria-label="Timeline of today">
        {Array.from({ length: 12 }, (_, i) => (
          <div key={i} className="absolute right-0 left-0 border-t border-zinc-100" style={{ top: i * HOUR }}>
            <span className="absolute -top-2 left-0 bg-white px-1 text-[11px] text-zinc-500 tabular-nums">{8 + i}:00</span>
          </div>
        ))}
        {place(t.events.filter((e) => !e.allDay)).map((e, i) => {
          const at = slot(e.from, e.to, HOUR)
          return at && (
            <div
              key={i}
              title={`${eventTitle(e)} (${e.kind === 'block' ? 'planned block' : 'from your calendar'}), ${clock(e.from)} to ${clock(e.to)}`}
              className={cx('absolute flex items-start gap-1 overflow-hidden rounded-md border px-2 py-0.5 text-xs leading-4', KIND[e.kind].tone)}
              style={{ top: at.top + 1, height: at.height - 2, left: `calc(3rem + (100% - 3rem) * ${e.lane / e.lanes})`, width: `calc((100% - 3rem) / ${e.lanes} - 2px)` }}
            >
              {e.kind === 'block' ? <LayoutList aria-hidden className="mt-0.5 size-3 shrink-0" /> : <CalendarDays aria-hidden className="mt-0.5 size-3 shrink-0" />}
              <span className="sr-only">{KIND[e.kind].word}: </span>
              <span className="min-w-0 truncate"><span className="font-medium">{eventTitle(e)}</span> · {clock(e.from)} to {clock(e.to)}</span>
            </div>
          )
        })}
        {now !== null && (
          <div className="pointer-events-none absolute right-0 left-10 z-10 flex items-center" style={{ top: now }} aria-label={`Now, ${clock(t.now)}`}>
            <span className="size-2 -translate-x-1 rounded-full bg-rose-500" />
            <span className="h-px flex-1 bg-rose-500" />
          </div>
        )}
      </div>
    </div>
  )
}

/** The day of the agenda: the morning proposal (days only, no times), Apply on the ticked changes, then the open questions. */
function DayView() {
  const s = useStore()
  const r = useRead('plan.arbitrate')
  const p = r?.ok ? toDayProposal(r.data) : null
  const key = p?.changes.join(',') ?? ''
  const [unticked, setUnticked] = useState<{ key: string; off: ReadonlySet<string> }>({ key: '', off: new Set() })
  if (unticked.key !== key) setUnticked({ key, off: new Set() }) // a new proposal resets the ticks, even back to an earlier one
  const off = unticked.key === key ? unticked.off : new Set<string>()
  const [busy, setBusy] = useState(false)
  const canApply = s.can([...DAY_NEEDS.apply]).real
  const wait = answerWait(s.can([...DAY_NEEDS.answer]).real, s.presence?.open)
  const say = async (p: Promise<Result>, text: (x: Result) => { ok: boolean; text: string }) => {
    try {
      s.setSay(text(await p))
    } catch {
      s.setSay({ ok: false, text: 'The server cannot be reached.' })
    }
    s.reload()
  }
  const apply = async () => {
    if (!p || busy) return
    setBusy(true)
    await say(post('plan.arbitrate.apply', applyInput(p, off)), applyOutcome)
    setBusy(false)
  }
  const answer = async (id: string, option: string) => {
    if (wait || busy) return
    setBusy(true)
    const x = await s.run(ASK, { id, option })
    s.setSay(x ? answerOutcome(x) : { ok: false, text: 'Nothing was sent: the window closed or another action is running.' })
    s.reload()
    setBusy(false)
  }
  if (!r) return <Loading />
  if (!p) return <p role="alert" className="text-[13px] text-rose-700">{r.ok ? 'The server answered something this page does not understand.' : outcomeLine(r).text}</p>
  const c = controls(p, off)
  const note = agendaNote(p.agenda)
  const { stay, moves } = rows(p)
  const open = openQuestions(p)
  const list = (title: string, rs: Row[]) => (
    <section aria-label={title}>
      <h3 className="text-[13px] font-semibold">{title} ({rs.length})</h3>
      <ul className="divide-y divide-zinc-100 text-[13px]">
        {rs.map((x) => (
          <li key={x.id} className="flex items-center gap-2 py-1.5">
            {x.change ? (
              <input type="checkbox" aria-label={`Apply: ${x.title}, ${x.words}`} checked={!off.has(x.change)} onChange={() => setUnticked({ key, off: toggle(off, x.change!) })} className="size-4" />
            ) : (
              <span className="size-4" aria-hidden />
            )}
            <span className="min-w-0 flex-1"><span className="font-medium">{x.title}</span> <span className="text-xs text-zinc-600">{x.words}</span></span>
            <span className="shrink-0 text-xs text-zinc-600 tabular-nums">{x.duration} min</span>
          </li>
        ))}
      </ul>
    </section>
  )
  return (
    <div className="space-y-3">
      <div className="flex flex-wrap items-center gap-2">
        <div className="text-[13px]">
          <h3 className="font-semibold">{dayLabel(p.date)}</h3>
          <p>Before: {loadWords(p.before, p.capacity)}. After: {loadWords(p.after, p.capacity)}{p.free > 0 ? `, ${hm(p.free)} free` : ''}.</p>
        </div>
        <span className="flex-1" />
        <Button v="primary" size="sm" disabled={!canApply || !c.canApply || busy} title={canApply ? undefined : 'This server cannot apply a day proposal yet.'} onClick={() => void apply()}>{c.label}</Button>
      </div>
      {note && (
        <p role="status" className="flex items-center gap-2 rounded-lg border border-amber-300 bg-amber-50 px-3 py-2 text-[13px] text-amber-900">
          <AlertCircle className="size-4 shrink-0" aria-hidden />
          {note}
        </p>
      )}
      <p className="text-xs text-zinc-600">Proposal only: nothing changes until you apply. Days only, no times. Untick a change to keep it as it is.{c.fresh > 0 && ` ${c.fresh} question${c.fresh === 1 ? '' : 's'} will be asked when you apply.`}</p>
      {open.length > 0 && (
        <section aria-label="Questions" className="space-y-2 rounded-lg border border-sky-200 bg-sky-50 p-3">
          <h3 className="text-[13px] font-semibold">Questions for you ({open.length})</h3>
          {open.map((q) => (
            <div key={q.id} role="group" aria-label={q.title} className="space-y-1.5">
              <p className="text-[13px]">{q.title}</p>
              <div className="flex flex-wrap gap-1.5">
                {q.options.map((o) => (
                  <Button key={o.key} size="sm" disabled={!!wait || busy} onClick={() => void answer(q.id, o.key)}>{o.label}</Button>
                ))}
              </div>
            </div>
          ))}
          {wait && <p role="status" className="text-xs text-amber-900">{wait}</p>}
        </section>
      )}
      {stay.length > 0 && list('Stays today', stay)}
      {moves.length > 0 && list('Moves', moves)}
      {p.warnings.length > 0 && (
        <section aria-label="Not planned">
          <h3 className="text-[13px] font-semibold">Not planned ({p.warnings.length})</h3>
          <ul className="divide-y divide-zinc-100 text-[13px]">
            {p.warnings.map((w) => (
              <li key={w.id} className="flex items-baseline justify-between gap-3 py-1.5">
                <span className="min-w-0"><span className="font-medium">{w.title}</span> <span className="text-xs text-zinc-600">{warningWords(w)}</span></span>
                <span className="shrink-0 text-xs text-zinc-600 tabular-nums">{w.duration} min</span>
              </li>
            ))}
          </ul>
        </section>
      )}
      {stay.length + moves.length + p.warnings.length === 0 && <p className="text-[13px] text-zinc-600">Nothing planned for today.</p>}
    </div>
  )
}

/** One day of the week: its load against the capacity of the environments in scope. */
function WeekColumn({ d, scope }: { d: WeekDay; scope: Scope }) {
  const s = useStore()
  const real = s.can(['plan.capacity.show']).real
  const reads = { employer: useRead('plan.capacity.show', { date: d.date, environment: 'employer' }, real), personal: useRead('plan.capacity.show', { date: d.date, environment: 'personal' }, real) }
  const caps = ENVS.flatMap((e) => {
    const x = reads[e]
    const c = x?.ok ? toCapacity(x.data) : null
    return c && inScopeEnvs(scope).includes(e) ? [c.minutes] : []
  })
  const c = column(d)
  const load = caps.length || d.closed ? weekDayLoad(d, caps) : { text: hm(d.load), over: false }
  return (
    <li className={cx('rounded-lg border p-2 text-[13px]', d.closed ? 'border-zinc-200 bg-zinc-50 text-zinc-600' : 'border-zinc-300 bg-white')}>
      <p className="font-semibold">{c.label}</p>
      {d.closed ? <p className="text-xs">Closed</p> : <p className={cx('text-xs tabular-nums', load.over ? 'text-rose-700' : 'text-zinc-600')}>{load.text}{load.over && ', too much'}</p>}
      {c.blocks && <p className="mt-1 rounded bg-zinc-100 px-1.5 py-0.5 text-xs text-zinc-700">{c.blocks}</p>}
      <ul className="mt-1 space-y-1">
        {d.items.map((i) => (
          <li key={i.id} className="flex items-start justify-between gap-1">
            <span className="min-w-0 break-words">{i.title}{i.isNew && <Badge className="ml-1 bg-sky-100 text-sky-900">new</Badge>}</span>
            <span className="shrink-0 text-xs text-zinc-600 tabular-nums">{i.duration} min</span>
          </li>
        ))}
      </ul>
    </li>
  )
}

/** The week: proposal, unplaced items, Apply, then the recurring blocks. */
function WeekView({ scope }: { scope: Scope }) {
  const s = useStore()
  const [choice, setChoice] = useState<Choice>(() => defaultChoice(new Date()))
  const win = windowFor(choice, new Date())
  const r = useRead('plan.week', win)
  const week = r?.ok ? toWeek(r.data) : null
  const canApply = s.can([...WEEK_NEEDS.apply]).real
  const say = async (p: Promise<Result>, text?: (x: Result) => { ok: boolean; text: string }) => {
    try {
      const x = await p
      s.setSay(text ? text(x) : outcomeLine(x))
    } catch {
      s.setSay({ ok: false, text: 'The server cannot be reached.' })
    }
    s.reload()
  }
  const apply = () => week && void say(post('plan.week.apply', weekApplyInput(week)), (x) => weekApplyOutcome(x))
  const note = week ? agendaNote(week.agenda) : null
  return (
    <div className="space-y-3">
      <div className="flex flex-wrap items-center gap-2">
        <div role="group" aria-label="Which week" className="flex gap-1.5">
          {([{ id: 'this', label: 'This week' }, { id: 'next', label: 'Next week' }] as { id: Choice; label: string }[]).map((c) => (
            <Button key={c.id} size="sm" v={choice === c.id ? 'primary' : 'outline'} aria-pressed={choice === c.id} onClick={() => setChoice(c.id)}>{c.label}</Button>
          ))}
        </div>
        <span className="flex-1" />
        <Button v="primary" size="sm" disabled={!canApply || !week || week.changes.length === 0} title={canApply ? undefined : 'This server cannot apply a week plan yet.'} onClick={apply}>
          Apply{week && week.changes.length > 0 ? ` (${week.changes.length})` : ''}
        </Button>
      </div>
      {!r && <Loading />}
      {r && !r.ok && <p role="alert" className="text-[13px] text-rose-700">{outcomeLine(r).text}</p>}
      {note && (
        <p role="status" className="flex items-center gap-2 rounded-lg border border-amber-300 bg-amber-50 px-3 py-2 text-[13px] text-amber-900">
          <AlertCircle className="size-4 shrink-0" aria-hidden />
          {note}
        </p>
      )}
      {week && (
        <>
          <p className="text-xs text-zinc-600">Proposal only: nothing is planned until you apply. Tasks that already have a day keep it.</p>
          <ol aria-label="Days of the week" className="grid grid-cols-[repeat(auto-fit,minmax(7rem,1fr))] gap-2">
            {week.days.map((d) => <WeekColumn key={d.date} d={d} scope={scope} />)}
          </ol>
          {week.unplaced.length > 0 && (
            <div>
              <h3 className="text-[13px] font-semibold">Not placed ({week.unplaced.length})</h3>
              <ul className="divide-y divide-zinc-100 text-[13px]">
                {week.unplaced.map((u) => (
                  <li key={u.id} className="flex items-baseline justify-between gap-3 py-1.5">
                    <span className="min-w-0"><span className="font-medium">{u.title}</span> <span className="text-xs text-zinc-600">{unplacedLine(u)}</span></span>
                    <span className="shrink-0 text-xs text-zinc-600 tabular-nums">{u.duration} min</span>
                  </li>
                ))}
              </ul>
            </div>
          )}
        </>
      )}
      <Blocks scope={scope} />
    </div>
  )
}

/** Recurring blocks of the scope: declared with their environment, taken from the capacity of their days. */
function Blocks({ scope }: { scope: Scope }) {
  const s = useStore()
  const r = useRead('plan.block.list')
  const [name, setName] = useState('')
  const [minutes, setMinutes] = useState('')
  const [days, setDays] = useState('')
  const [environment, setEnvironment] = useState<Env>(scope.env === 'personal' ? 'personal' : 'employer')
  const blocks = blocksInScope(r?.ok ? toBlocks(r.data) : [], scope.env)
  const setOk = s.can([...WEEK_NEEDS.blockSet]).real
  const removeOk = s.can([...WEEK_NEEDS.blockRemove]).real
  const input = blockSetInput(name, minutes, days, environment)
  const run = async (p: Promise<Result>): Promise<boolean> => {
    let ok = false
    try {
      const x = await p
      ok = x.ok
      s.setSay(outcomeLine(x))
    } catch {
      s.setSay({ ok: false, text: 'The server cannot be reached.' })
    }
    s.reload()
    return ok
  }
  if (!s.can([...WEEK_NEEDS.blockList]).real) return null
  return (
    <section aria-label="Recurring blocks" className="border-t border-zinc-100 pt-3">
      <h3 className="text-[13px] font-semibold">Recurring blocks</h3>
      <p className="mb-2 text-xs text-zinc-600">Time that is always taken, such as lunch or a stand-up. Declaring a name again replaces it.</p>
      <ul className="mb-2 text-[13px]">
        {blocks.map((b) => (
          <li key={b.name} className="flex items-center gap-3 py-1">
            <span className="min-w-0 flex-1">
              <span className="font-medium">{b.name}</span>{' '}
              {b.problem ? <span className="text-xs text-rose-700">ignored: {b.problem}</span> : <span className="text-xs text-zinc-600">{b.minutes} min · {b.days} · {b.environment}</span>}
            </span>
            <Button size="icon" v="ghost" aria-label={`Remove ${b.name}`} disabled={!removeOk} onClick={() => void run(post('plan.block.remove', { name: b.name }))}><Trash2 className="size-4" aria-hidden /></Button>
          </li>
        ))}
        {r && blocks.length === 0 && <li className="text-xs text-zinc-600">No block declared.</li>}
      </ul>
      <form className="flex flex-wrap gap-2" onSubmit={(e) => { e.preventDefault(); if (input) void run(post('plan.block.set', input)).then((ok) => { if (ok) { setName(''); setMinutes(''); setDays('') } }) }}>
        <input aria-label="Block name" placeholder="Name (lunch)" value={name} onChange={(e) => setName(e.target.value)} className="h-8 w-36 rounded-md border border-zinc-300 px-2.5 text-[13px]" />
        <input aria-label="Minutes per day" type="number" min={1} max={1440} placeholder="min" value={minutes} onChange={(e) => setMinutes(e.target.value)} className="h-8 w-20 rounded-md border border-zinc-300 px-2 text-[13px]" />
        <input aria-label="Days: weekdays, daily or a list such as mon,wed" placeholder="weekdays" value={days} onChange={(e) => setDays(e.target.value)} className="h-8 w-40 rounded-md border border-zinc-300 px-2.5 text-[13px]" />
        <select aria-label="Environment of the block" value={environment} onChange={(e) => setEnvironment(e.target.value as Env)} className="h-8 rounded-md border border-zinc-300 px-2 text-[13px]">
          {ENVS.map((e) => <option key={e} value={e}>{e}</option>)}
        </select>
        <Button type="submit" size="sm" disabled={!input || !setOk}>Declare</Button>
      </form>
    </section>
  )
}

/** The sync drawer: the preview of the calendar changes in scope, Apply through the Touch ID window. */
function SyncDrawer({ scope, sync, setSync }: { scope: Scope; sync: Sync; setSync: (s: Sync | null) => void }) {
  const s = useStore()
  const applyReal = s.can([...SYNC_NEEDS.apply]).real
  const show = (x: Result) => {
    const v = x.ok ? toSync(x.data) : null
    if (v) setSync(v)
    else s.setSay(outcomeLine(x))
  }
  const apply = async () => {
    const x = await s.runInWindow('plan.blocks.apply', { ...SYNC_INPUT }, 'Open the Touch ID window to write the planned blocks to your calendar.')
    if (!x) return
    show(x)
    if (x.ok) s.reload()
  }
  const view = syncView(sync, scope.env)
  const left = sync.unresolved.filter((u) => scope.env === 'all' || u.key.endsWith(`/${scope.env}`))
  const pending = !sync.written && sync.ops.length > 0
  return (
    <div role="region" aria-label="Calendar changes" className="space-y-2 rounded-md border border-zinc-200 p-3 text-[13px]">
      <p role="status">{countsLine(sync)}</p>
      {view.groups.map((g) => (
        <div key={g.environment}>
          <h3 className="text-xs font-semibold text-zinc-700 capitalize">{g.environment || 'No environment'}</h3>
          <ul className="space-y-1">
            {g.ops.map((o) => (
              <li key={`${o.op}-${o.key}`} className={cx('rounded-md border px-2 py-1', KIND.block.tone)}>{opLine(o)}</li>
            ))}
          </ul>
        </div>
      ))}
      {view.noSlot && <p role="status" className="text-amber-900">{view.noSlot}</p>}
      {left.length > 0 && (
        <ul aria-label="Blocks left alone" className="space-y-0.5 text-amber-900">
          {left.map((u) => <li key={u.key}>{unresolvedLine(u)}</li>)}
        </ul>
      )}
      {pending && (
        <Button v="primary" size="sm" disabled={!applyReal} title={applyReal ? undefined : 'This server cannot write planned blocks to a calendar yet.'} onClick={() => void apply()}>Apply</Button>
      )}
    </div>
  )
}

export function Agenda() {
  const s = useStore()
  const cal = useCalendar()
  const calProblem = calendarProblem(cal.state)
  const [scope] = useScope()
  const r = useRead('plan.list')
  const dayRead = useRead('plan.day', dayInput(scope))
  const [title, setTitle] = useState('')
  const [minutes, setMinutes] = useState('')
  const [project, setProject] = useState<string | null>(null)
  const [proposal, setProposal] = useState<Proposal | null>(null)
  const [filter, setFilter] = useState<Filter>('all')
  const [view, setView] = useState<'day' | 'week'>('day')
  const [sync, setSync] = useState<Sync | null>(null)
  const weekReal = s.can([...WEEK_NEEDS.view]).real
  const dayReal = s.can([...DAY_NEEDS.view]).real
  const timelineReal = s.can([...TIMELINE_NEEDS]).real
  const syncReal = s.can([...SYNC_NEEDS.preview]).real
  const [drag, setDrag] = useState<{ from: number; over: number | null } | null>(null)
  const projects = useProjects().data?.projects ?? []
  const addReal = s.can([PROJECT_ADD]).real
  const editReal = s.can([PROJECT_EDIT]).real
  const itemReal = s.can([ITEM_PROJECT]).real
  const itemRead = useRead(ITEM_PROJECT, {}, itemReal)
  const ofItem = toItemProjects(itemRead?.ok ? itemRead.data : {})
  const scoped = itemsInScope(r?.ok ? list(r.data, 'items').flatMap((o) => toItem(o) ?? []) : [], ofItem, scope)
  const today = scoped.filter((i) => !i.later)
  const visible = filterItems(today, filter)
  const later = scoped.filter((i) => i.later)
  const day = dayRead?.ok ? toDay(dayRead.data) : null
  const off = !s.can(['plan.list', 'plan.move']).real
  const defaultProject = addDefaultProject(scope, projects)
  const picked = project ?? defaultProject
  const say = async (p: Promise<Result>, okText?: string) => {
    try {
      const x = await p
      s.setSay(okText && x.ok ? { ok: true, text: okText } : outcomeLine(x))
    } catch {
      s.setSay({ ok: false, text: 'The server cannot be reached.' })
    }
    s.reload()
  }
  const move = (i: Item, n: number, to: number) => {
    const position = positionAt(visible, n, to)
    if (position !== null) void say(post('plan.move', { id: i.id, to: position }), `${i.title} moved to row ${to + 1} of ${visible.length}.`)
  }
  const onHandleKey = (e: React.KeyboardEvent, i: Item, n: number) => {
    const d = e.key === 'ArrowUp' ? -1 : e.key === 'ArrowDown' ? 1 : 0
    if (d === 0) return
    e.preventDefault()
    move(i, n, n + d)
  }
  const add = () => {
    void say(post('plan.add', addInput(title, minutes, addReal ? picked : '')))
    setTitle('')
    setMinutes('')
    setProject(null)
  }
  const openProposal = async () => {
    const x = await read('plan.overflow').catch(() => null)
    const p = x?.ok ? toProposal(x.data) : null
    if (p) setProposal(p)
    else s.setSay(x ? outcomeLine(x) : { ok: false, text: 'The server cannot be reached.' })
  }
  const push = (p: Proposal) => {
    setProposal(null)
    void say(post('plan.push', { ids: p.moves.map((m) => m.id) }))
  }
  const preview = async () => {
    try {
      const x = await read('plan.blocks.preview', SYNC_INPUT)
      const v = x.ok ? toSync(x.data) : null
      if (v) setSync(v)
      else s.setSay(outcomeLine(x))
    } catch {
      s.setSay({ ok: false, text: 'The server cannot be reached.' })
    }
  }
  const over = day ? day.over > 0 : false
  const toMove = day ? today.length - day.fits : 0
  const date = todayIso(new Date())
  return (
    <div className="space-y-5">
      <div className="flex items-end justify-between gap-6">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Agenda</h1>
          <p className="text-zinc-600">{new Date().toLocaleDateString('en-GB', { weekday: 'long', day: 'numeric', month: 'long' })}</p>
        </div>
        {day && (
          <Card className="w-96 space-y-1.5 px-4 py-2.5">
            <div className="flex items-baseline justify-between text-xs text-zinc-600">
              <span>Planned</span>
              <span className={cx('text-sm font-semibold tabular-nums', over ? 'text-rose-700' : 'text-zinc-900')}>{loadText(day.load, day.capacity)}</span>
            </div>
            <div className="h-2 overflow-hidden rounded-full bg-zinc-100" role="progressbar" aria-label="Planned load" aria-valuemin={0} aria-valuemax={day.capacity} aria-valuenow={Math.min(day.load, day.capacity)}>
              <div className={cx('h-full', over ? 'bg-rose-600' : 'bg-emerald-600')} style={{ width: `${Math.min(100, day.capacity > 0 ? (day.load / day.capacity) * 100 : 0)}%` }} />
            </div>
            {over ? (
              <p className="text-xs text-rose-700">
                {hm(day.over)} too much. <button type="button" className="cursor-pointer font-medium underline" onClick={() => void openProposal()}>Push overflow to tomorrow ({toMove})…</button>
              </p>
            ) : (
              <p className="text-xs text-zinc-600">The day fits.</p>
            )}
            {inScopeEnvs(scope).map((e) => <Capacity key={e} env={e} date={date} />)}
          </Card>
        )}
      </div>
      {day && day.slipped > 0 && (
        <p role="status" className="flex items-center gap-2 rounded-lg border border-amber-300 bg-amber-50 px-3 py-2 text-[13px] text-amber-900">
          <AlertCircle className="size-4" aria-hidden />
          {slippedLine(day.slipped)}
        </p>
      )}
      <Card className="space-y-3 p-4">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <h2 className="text-sm font-semibold">Calendar</h2>
          <div className="flex items-center gap-1.5">
            {cal.state.meta && cal.state.meta.agenda !== 'none' && (
              <>
                <span className="text-xs text-zinc-600">{snapshotLabel(cal.state.meta, cal.now)}</span>
                <Button size="sm" disabled={cal.state.refreshing} onClick={() => void cal.refresh()}>Refresh</Button>
              </>
            )}
            <div role="group" aria-label="Day or week" className="flex gap-1.5">
              <Button size="sm" v={view === 'day' ? 'primary' : 'outline'} aria-pressed={view === 'day'} onClick={() => setView('day')}>Day</Button>
              <Button size="sm" v={view === 'week' ? 'primary' : 'outline'} aria-pressed={view === 'week'} disabled={!weekReal} title={weekReal ? undefined : 'This server has no week plan yet.'} onClick={() => setView('week')}>Week</Button>
            </div>
            <Button size="sm" disabled={!syncReal} title={syncReal ? undefined : 'This server cannot write planned blocks to a calendar yet.'} onClick={() => void preview()}><SyncIcon className="size-3.5" aria-hidden />Sync to calendar</Button>
          </div>
        </div>
        {calProblem && <p role="alert" className="text-[13px] text-amber-900">{calProblem}</p>}
        {sync && <div className="flex justify-end"><Button size="sm" v="ghost" onClick={() => setSync(null)}>Close the sync</Button></div>}
        {sync && <SyncDrawer scope={scope} sync={sync} setSync={setSync} />}
        {view === 'week' && weekReal ? (
          <WeekView scope={scope} />
        ) : (
          <>
            {timelineReal ? <TimelineView /> : <NotYet part="calendar" inline />}
            {dayReal && <DayView />}
          </>
        )}
      </Card>
      <Card className="overflow-hidden">
        <CardHead title="In order" sub="The server's order. Drag a task by its handle, or focus the handle and press the up or down arrow; the buttons do the same." />
        <form className="flex flex-wrap gap-2 px-4 pb-3" onSubmit={(e) => { e.preventDefault(); if (title.trim()) add() }}>
          <input aria-label="New task" placeholder="Add a task" value={title} onChange={(e) => setTitle(e.target.value)} className="h-8 min-w-40 flex-1 rounded-md border border-zinc-300 px-2.5 text-[13px]" />
          <input aria-label="Minutes" type="number" min={1} max={2400} placeholder="min" value={minutes} onChange={(e) => setMinutes(e.target.value)} className="h-8 w-20 rounded-md border border-zinc-300 px-2 text-[13px]" />
          <select aria-label="Project" value={picked} disabled={!addReal} title={addReal ? undefined : 'This server cannot file a task under a project yet.'} onChange={(e) => setProject(e.target.value)} className="h-8 rounded-md border border-zinc-300 px-2 text-[13px] disabled:opacity-50">
            <option value="">{NO_PROJECT}</option>
            {projectsInScope(projects, scope).map((p) => <option key={p.name} value={p.name}>{p.name} · {p.environment}</option>)}
          </select>
          <Button type="submit" size="sm" disabled={!title.trim() || off}>Add</Button>
        </form>
        <div role="group" aria-label="Filter the list" className="flex flex-wrap gap-1.5 px-4 pb-3">
          {FILTERS.map((f) => (
            <Button key={f.id} size="sm" v={filter === f.id ? 'primary' : 'outline'} aria-pressed={filter === f.id} onClick={() => setFilter(f.id)}>{f.label} ({filterItems(today, f.id).length})</Button>
          ))}
        </div>
        {!r && <Loading />}
        <ul className="divide-y divide-zinc-100 border-t border-zinc-100">
          {visible.map((i, n) => (
            <Fragment key={i.id}>
              <li
                className={cx('flex items-center gap-3 px-4 py-2.5', drag?.from === n && 'opacity-50', drag?.over === n && drag.from !== n && 'bg-sky-50 ring-2 ring-sky-400 ring-inset')}
                draggable={!off}
                onDragStart={(e) => { e.dataTransfer.effectAllowed = 'move'; setDrag({ from: n, over: null }) }}
                onDragOver={(e) => { if (drag) { e.preventDefault(); if (drag.over !== n) setDrag({ ...drag, over: n }) } }}
                onDrop={(e) => { e.preventDefault(); if (drag) move(visible[drag.from], drag.from, n); setDrag(null) }}
                onDragEnd={() => setDrag(null)}
              >
                <button type="button" disabled={off} aria-label={`Reorder ${i.title}: up or down arrow moves it`} className="-ml-2 inline-flex size-8 cursor-grab items-center justify-center rounded-md text-zinc-600 hover:bg-zinc-100 disabled:cursor-not-allowed disabled:opacity-50" onKeyDown={(e) => onHandleKey(e, i, n)}><GripVertical className="size-4" aria-hidden /></button>
                <span className="w-5 text-right text-xs text-zinc-600 tabular-nums">{n + 1}</span>
                <div className="min-w-0 flex-1">
                  <p className="truncate font-medium">
                    {i.creator === 'agents' ? <a className="hover:underline" href={href(requestLink(i.id))}>{i.title}</a> : i.title}
                  </p>
                  <p className="flex flex-wrap items-center gap-1.5 text-xs text-zinc-600">
                    {i.minutes} min{i.proposed && ' (proposed)'}
                    {i.due && <span>· due {i.due}</span>}
                    {i.slipped && <Badge className="bg-amber-100 text-amber-900"><AlertCircle className="size-3" aria-hidden /><span title={i.planned ? `Planned for ${i.planned}` : undefined}>Slipped from yesterday</span></Badge>}
                    {i.urgent && <Badge className="bg-rose-50 text-rose-800 ring-1 ring-rose-200">Urgent</Badge>}
                    {i.overdue && <Badge className="bg-amber-100 text-amber-900"><AlertCircle className="size-3" aria-hidden />Overdue</Badge>}
                    {i.priority !== 'normal' && <span>· {i.priority} priority</span>}
                    {i.creator === 'agents' && <span>· asked by an agent</span>}
                    {itemReal && ofItem.has(i.id) && <span>· {projectLabel(ofItem.get(i.id))}</span>}
                  </p>
                </div>
                {projects.length > 0 && (
                  <select aria-label={`Project of ${i.title}`} disabled={!editReal} title={editReal ? undefined : 'This server cannot change the project of a task yet.'} value={ofItem.get(i.id)?.project ?? ''} className="h-8 rounded-md border border-zinc-300 px-2 text-[13px]" onChange={(e) => void say(post('plan.edit', projectEdit(i.id, e.target.value)))}>
                    <option value="">{NO_PROJECT}</option>
                    {projects.map((p) => <option key={p.name} value={p.name}>{p.name}</option>)}
                  </select>
                )}
                {i.slipped && <Button size="sm" v="ghost" onClick={() => void say(post('plan.edit', { id: i.id, remove_planned: 'yes' }))}>Keep for today</Button>}
                <Button size="icon" v="ghost" aria-label={`Move ${i.title} up`} disabled={n === 0} onClick={() => move(i, n, n - 1)}><ArrowUp className="size-4" /></Button>
                <Button size="icon" v="ghost" aria-label={`Move ${i.title} down`} disabled={n === visible.length - 1} onClick={() => move(i, n, n + 1)}><ArrowDown className="size-4" /></Button>
                {i.creator !== 'agents' && (
                  <Button size="sm" onClick={() => void say(post('plan.done', { id: i.id }))}><Check className="size-3.5" aria-hidden />Done</Button>
                )}
              </li>
              {day && over && n === day.fits - 1 && n < visible.length - 1 && filter === 'all' && (
                <li aria-label="Over capacity below this line" className="flex items-center gap-2 bg-rose-50 px-4 py-1 text-[11px] font-medium text-rose-700">
                  <span className="h-px flex-1 bg-rose-300" />
                  Over capacity below this line
                  <span className="h-px flex-1 bg-rose-300" />
                </li>
              )}
            </Fragment>
          ))}
          {r && visible.length === 0 && <Empty title={today.length ? 'Nothing matches' : 'Nothing planned'} sub={today.length ? 'No task fits this filter.' : 'Your list is empty.'} />}
        </ul>
      </Card>
      {later.length > 0 && (
        <Card className="overflow-hidden">
          <CardHead title={`Planned for later (${later.length})`} sub="Out of today's load. Bring one back to plan it today." />
          <ul className="divide-y divide-zinc-100 border-t border-zinc-100">
            {later.map((i) => (
              <li key={i.id} className="flex items-center gap-3 px-4 py-2.5">
                <div className="min-w-0 flex-1">
                  <p className="truncate font-medium">{i.title}</p>
                  <p className="text-xs text-zinc-600">{i.minutes} min · planned for {i.planned}</p>
                </div>
                <Button size="sm" onClick={() => void say(post('plan.edit', { id: i.id, remove_planned: 'yes' }))}><Undo2 className="size-3.5" aria-hidden />Bring back</Button>
              </li>
            ))}
          </ul>
        </Card>
      )}
      {proposal && (
        <Modal title={`Move ${proposal.moves.length} to tomorrow?`} onClose={() => setProposal(null)} className="fixed top-24 left-1/2 -translate-x-1/2">
          <Card className="w-[420px] max-w-[92vw] p-4 shadow-2xl">
            <h2 className="text-sm font-semibold">Move {proposal.moves.length} to tomorrow?</h2>
            <p className="mb-2 text-xs text-zinc-600">Proposed: tasks from the bottom of the list, until the day fits {hm(day?.capacity ?? 0)}. Nothing moves until you confirm.</p>
            <ul className="mb-3 space-y-1 text-[13px]">
              {proposal.moves.map((m) => (
                <li key={m.id} className="flex justify-between gap-3">
                  <span className="truncate">{m.title}</span>
                  <span className="shrink-0 text-xs text-zinc-600 tabular-nums">{m.duration} min</span>
                </li>
              ))}
            </ul>
            <div className="flex justify-end gap-2">
              <Button onClick={() => setProposal(null)} data-autofocus>Cancel</Button>
              <Button v="primary" disabled={proposal.moves.length === 0} onClick={() => push(proposal)}>Move {proposal.moves.length}</Button>
            </div>
          </Card>
        </Modal>
      )}
    </div>
  )
}
