// Today (frames 04, 04b): your list in the server's order, the day against its capacity, what slipped, the overflow proposal. Real: plan.list, move, done, add, day, capacity, overflow, push. The Calendar card shows the timeline (plan.day.timeline, greyed without it) and the day proposal (arbitrate), or the week.
import { AlertCircle, ArrowDown, ArrowUp, Check, GripVertical, Minus, Plus, Undo2 } from 'lucide-react'
import { Fragment, useState } from 'react'
import { list, post, read, type Result } from '../api.ts'
import { filterItems, FILTERS, hm, positionAt, slippedLine, stepCapacity, toDay, toItem, toProposal, type Filter, type Item, type Proposal } from '../model.ts'
import { outcomeLine } from '../card.ts'
import { requestLink } from '../day.ts'
import { DAY_NEEDS, TIMELINE_NEEDS, WEEK_NEEDS } from '../greyed.ts'
import { addInput, ITEM_PROJECT, NO_PROJECT, PROJECT_ADD, PROJECT_EDIT, projectEdit, projectLabel, toItemProjects } from '../projects.ts'
import { CalendarSync } from './CalendarSync.tsx'
import { DayView } from './Day.tsx'
import { TimelineView } from './Timeline.tsx'
import { WeekView } from './Week.tsx'
import { href } from '../route.ts'
import { useProjects, useRead, useStore } from '../store.tsx'
import { Badge, Button, Card, CardHead, cx, Empty, Loading, Modal, NotYet } from '../ui.tsx'

export function Today() {
  const s = useStore()
  const r = useRead('plan.list')
  const dayRead = useRead('plan.day')
  const [title, setTitle] = useState('')
  const [minutes, setMinutes] = useState('')
  const [project, setProject] = useState('')
  const [proposal, setProposal] = useState<Proposal | null>(null)
  const [filter, setFilter] = useState<Filter>('all')
  const [view, setView] = useState<'day' | 'week'>('day')
  const weekReal = s.can([...WEEK_NEEDS.view]).real
  const dayReal = s.can([...DAY_NEEDS.view]).real
  const timelineReal = s.can([...TIMELINE_NEEDS]).real
  const [drag, setDrag] = useState<{ from: number; over: number | null } | null>(null)
  const items = r?.ok ? list(r.data, 'items').flatMap((o) => toItem(o) ?? []) : []
  const today = items.filter((i) => !i.later)
  const visible = filterItems(today, filter)
  const later = items.filter((i) => i.later)
  const day = dayRead?.ok ? toDay(dayRead.data) : null
  const off = !s.can(['plan.list', 'plan.move']).real
  const projects = useProjects().data?.projects ?? []
  const addReal = s.can([PROJECT_ADD]).real
  const editReal = s.can([PROJECT_EDIT]).real
  const itemReal = s.can([ITEM_PROJECT]).real
  const itemRead = useRead(ITEM_PROJECT, {}, itemReal)
  const ofItem = toItemProjects(itemRead?.ok ? itemRead.data : {})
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
    void say(post('plan.add', addInput(title, minutes, addReal ? project : '')))
    setTitle('')
    setMinutes('')
    setProject('')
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
  const over = day ? day.over > 0 : false
  const toMove = day ? today.length - day.fits : 0
  return (
    <div className="space-y-5">
      <div className="flex items-end justify-between gap-6">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Today</h1>
          <p className="text-zinc-600">{new Date().toLocaleDateString('en-GB', { weekday: 'long', day: 'numeric', month: 'long' })}</p>
        </div>
        {day && (
          <Card className="w-96 px-4 py-2.5">
            <div className="flex items-baseline justify-between text-xs text-zinc-600">
              <span>Planned</span>
              <span className={cx('text-sm font-semibold tabular-nums', over ? 'text-rose-700' : 'text-zinc-900')}>{hm(day.load)} of {hm(day.capacity)}</span>
            </div>
            <div className="my-1.5 h-2 overflow-hidden rounded-full bg-zinc-100" role="progressbar" aria-label="Planned load" aria-valuemin={0} aria-valuemax={day.capacity} aria-valuenow={Math.min(day.load, day.capacity)}>
              <div className={cx('h-full', over ? 'bg-rose-600' : 'bg-emerald-600')} style={{ width: `${Math.min(100, (day.load / day.capacity) * 100)}%` }} />
            </div>
            <div className="flex items-center justify-between gap-3">
              <div className="min-w-0 text-xs">
                {over ? (
                  <>
                    <p className="text-rose-700">{hm(day.over)} too much.</p>
                    <button type="button" className="cursor-pointer font-medium text-rose-700 underline" onClick={() => void openProposal()}>Push overflow to tomorrow ({toMove})…</button>
                  </>
                ) : (
                  <p className="text-zinc-600">The day fits.</p>
                )}
              </div>
              <div className="flex items-center gap-1.5 text-xs text-zinc-600">
                Capacity
                <Button size="icon" v="ghost" aria-label="Less capacity" disabled={day.capacity <= 30} onClick={() => void say(post('plan.capacity.set', { minutes: stepCapacity(day.capacity, -1) }))}><Minus className="size-4" /></Button>
                <span className="w-12 text-center text-sm font-semibold text-zinc-900 tabular-nums">{hm(day.capacity)}</span>
                <Button size="icon" v="ghost" aria-label="More capacity" disabled={day.capacity >= 1440} onClick={() => void say(post('plan.capacity.set', { minutes: stepCapacity(day.capacity, 1) }))}><Plus className="size-4" /></Button>
              </div>
            </div>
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
        <div className="flex items-center justify-between gap-3">
          <h2 className="text-sm font-semibold">Calendar</h2>
          <div role="group" aria-label="Day or week" className="flex gap-1.5">
            <Button size="sm" v={view === 'day' ? 'primary' : 'outline'} aria-pressed={view === 'day'} onClick={() => setView('day')}>Day</Button>
            <Button size="sm" v={view === 'week' ? 'primary' : 'outline'} aria-pressed={view === 'week'} disabled={!weekReal} title={weekReal ? undefined : 'This server has no week plan yet.'} onClick={() => setView('week')}>Week</Button>
          </div>
        </div>
        {view === 'week' && weekReal ? (
          <WeekView />
        ) : (
          <>
            {timelineReal ? <TimelineView /> : <NotYet part="calendar" inline />}
            {dayReal && <DayView />}
          </>
        )}
        <CalendarSync />
      </Card>
      <Card className="overflow-hidden">
        <CardHead title="In order" sub="The server's order. Drag a task by its handle, or focus the handle and press the up or down arrow; the buttons do the same." />
        <form className="flex gap-2 px-4 pb-3" onSubmit={(e) => { e.preventDefault(); if (title.trim()) add() }}>
          <input aria-label="New task" placeholder="Add a task" value={title} onChange={(e) => setTitle(e.target.value)} className="h-8 flex-1 rounded-md border border-zinc-300 px-2.5 text-[13px]" />
          <input aria-label="Minutes" type="number" min={1} max={2400} placeholder="min" value={minutes} onChange={(e) => setMinutes(e.target.value)} className="h-8 w-20 rounded-md border border-zinc-300 px-2 text-[13px]" />
          <select aria-label="Project" value={project} disabled={!addReal} title={addReal ? undefined : 'This server cannot file a task under a project yet.'} onChange={(e) => setProject(e.target.value)} className="h-8 rounded-md border border-zinc-300 px-2 text-[13px] disabled:opacity-50">
            <option value="">{NO_PROJECT}</option>
            {projects.map((p) => <option key={p.name} value={p.name}>{p.name} · {p.environment}</option>)}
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
