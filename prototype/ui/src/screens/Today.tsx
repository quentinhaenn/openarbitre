import * as Popover from '@radix-ui/react-popover'
import { DndContext, DragOverlay, KeyboardSensor, PointerSensor, useDraggable, useDroppable, useSensor, useSensors, type DragEndEvent } from '@dnd-kit/core'
import { arrayMove, SortableContext, sortableKeyboardCoordinates, useSortable, verticalListSortingStrategy } from '@dnd-kit/sortable'
import { CSS } from '@dnd-kit/utilities'
import { AlertCircle, CalendarPlus, GripVertical, Minus, Plus, X } from 'lucide-react'
import { Fragment, useMemo, useRef, useState } from 'react'
import { CAL_FIXED, projectColor, type Gesture } from '../data'
import { useStore } from '../store'
import { Badge, Button, Card, CardHead, cx, Empty, hm, ProjectTag, RISK } from '../ui'

// screenshot preset (#push=1), read before the hash is rewritten
const OPEN_PUSH = !!new URLSearchParams(location.hash.slice(1)).get('push')
const START = 8, END = 19, HOUR = 60 // px per hour
const snap = (h: number) => Math.round(h * 4) / 4
const fmt = (m: number) => `${Math.floor(m / 60)} h${m % 60 ? ` ${String(m % 60).padStart(2, '0')}` : ''}`
const isSlipped = (g: Gesture) => /audit|pricing/i.test(g.title)
const nowH = (() => { const d = new Date(); const h = d.getHours() + d.getMinutes() / 60; return h > START && h < END ? h : 14.33 })()

export function Today() {
  const s = useStore()
  const [pushed, setPushed] = useState<string[]>([])
  const [qf, setQf] = useState<'all' | 'mine' | 'agents' | 'urgent'>('all')
  const items = s.scoped(s.open).filter((g) => !pushed.includes(g.id))
  const [order, setOrder] = useState<string[]>([])
  const [at, setAt] = useState<Record<string, number> | null>(null)
  const [dragging, setDragging] = useState<string | null>(null)
  const grid = useRef<HTMLDivElement>(null)

  const list = useMemo(() => {
    const known = order.filter((id) => items.some((g) => g.id === id))
    // slipped tasks come first until you reorder
    const fresh = items.filter((g) => !known.includes(g.id)).sort((a, b) => Number(isSlipped(b)) - Number(isSlipped(a)))
    return [...known, ...fresh.map((g) => g.id)].map((id) => items.find((g) => g.id === id)!)
  }, [items, order])
  const sched = at ?? Object.fromEntries(list.slice(0, 3).map((g, i) => [g.id, [10, 13.5, 14.75][i]]))
  const load = list.reduce((n, g) => n + g.minutes, 0)
  const cap = s.capacity
  // proposal: untimed tasks from the end of the list first, until the day fits; the pilot confirms
  const overflow = (() => { const out: Gesture[] = []; let over = load - cap
    for (const g of [...list].reverse().sort((a, b) => Number(sched[a.id] !== undefined) - Number(sched[b.id] !== undefined))) { if (over <= 0) break; out.push(g); over -= g.minutes }
    return out })()
  const QF = { all: () => true, mine: (g: Gesture) => g.mine, agents: (g: Gesture) => !g.mine, urgent: (g: Gesture) => g.risk === 'high' || !!s.criticalOf(g) }
  const shown = list.filter(QF[qf])
  const weekend = [0, 6].includes(new Date().getDay())
  const sensors = useSensors(useSensor(PointerSensor, { activationConstraint: { distance: 4 } }), useSensor(KeyboardSensor, { coordinateGetter: sortableKeyboardCoordinates }))

  const onEnd = ({ active, over, delta, activatorEvent }: DragEndEvent) => {
    setDragging(null)
    const [kind, id] = String(active.id).split('|')
    if (kind === 'b') return setAt({ ...sched, [id]: Math.min(END - 0.25, Math.max(START, snap(sched[id] + delta.y / HOUR))) })
    if (over?.id === 'grid' && grid.current && activatorEvent instanceof PointerEvent) {
      const y = activatorEvent.clientY + delta.y - grid.current.getBoundingClientRect().top
      const h = Math.min(END - 0.25, Math.max(START, snap(START + y / HOUR)))
      setAt({ ...sched, [id]: h }); return s.say(`Planned at ${hm(h)}`)
    }
    const overId = String(over?.id ?? '').split('|')[1]
    if (overId && overId !== id) { const ids = list.map((g) => g.id); setOrder(arrayMove(ids, ids.indexOf(id), ids.indexOf(overId))) }
  }
  const dragged = list.find((g) => `l|${g.id}` === dragging)

  return (
    <div className="space-y-5">
      <div className="flex items-end justify-between gap-6">
        <div><h1 className="text-2xl font-semibold tracking-tight">Today</h1><p className="text-zinc-500">{new Date().toLocaleDateString('en-GB', { weekday: 'long', day: 'numeric', month: 'long' })}{s.project && ` · only ${s.project}`}</p></div>
        <Card data-ann="capacity" className="flex items-center gap-5 px-4 py-2.5">
          <div className="w-64">
            <div className="flex justify-between text-xs"><span className="text-zinc-500">Planned</span><span className={cx('font-medium tabular-nums', load > cap ? 'text-rose-700' : 'text-zinc-900')}>{fmt(load)} of {fmt(cap)}</span></div>
            <div className="mt-1.5 h-2 overflow-hidden rounded-full bg-zinc-100"><div className={cx('h-full rounded-full', load > cap ? 'bg-rose-500' : 'bg-indigo-500')} style={{ width: `${Math.min(100, (load / cap) * 100)}%` }} /></div>
            {load > cap && <p className="mt-1 text-[11px] text-rose-700">{fmt(load - cap)} too much. </p>}
            {load > cap && <Popover.Root defaultOpen={OPEN_PUSH}>
              <Popover.Trigger asChild><button data-ann="push" className="mt-0.5 text-[11px] font-semibold whitespace-nowrap text-rose-700 underline cursor-pointer">Push overflow to tomorrow ({overflow.length})…</button></Popover.Trigger>
              <Popover.Portal><Popover.Content align="end" sideOffset={6} className="z-50 w-80 rounded-xl border border-zinc-200 bg-white p-3 text-[13px] shadow-xl">
                <p className="font-semibold">Move {overflow.length} to tomorrow?</p>
                <p className="text-xs text-zinc-500">Proposed: tasks without a time on the calendar first, from the bottom of the list, until the day fits {fmt(cap)}.</p>
                <ul className="my-2 space-y-1">{overflow.map((g) => <li key={g.id} className="flex items-center gap-2"><span className="flex-1 truncate">{g.title}</span><span className="text-xs text-zinc-500">{g.minutes} min{sched[g.id] !== undefined && ' · timed'}</span></li>)}</ul>
                <div className="flex justify-end gap-2"><Popover.Close asChild><Button size="sm" v="ghost">Cancel</Button></Popover.Close>
                  <Popover.Close asChild><Button size="sm" v="primary" onClick={() => { setPushed((p) => [...p, ...overflow.map((g) => g.id)]); s.say(`${overflow.length} moved to tomorrow`) }}>Move {overflow.length}</Button></Popover.Close></div>
              </Popover.Content></Popover.Portal>
            </Popover.Root>}
            {pushed.length > 0 && <p className="mt-1 text-[11px] text-zinc-500">{pushed.length} moved to tomorrow · <button className="underline cursor-pointer" onClick={() => setPushed([])}>bring back</button></p>}
          </div>
          <div className="flex items-center gap-1 border-l border-zinc-100 pl-4">
            <span className="mr-1 text-xs text-zinc-500">Capacity</span>
            <Button size="icon" v="ghost" aria-label="Lower capacity" onClick={() => s.setCapacity(Math.max(60, cap - 30))}><Minus className="size-3.5" /></Button>
            <span className="w-14 text-center font-semibold tabular-nums">{fmt(cap)}</span>
            <Button size="icon" v="ghost" aria-label="Raise capacity" onClick={() => s.setCapacity(Math.min(720, cap + 30))}><Plus className="size-3.5" /></Button>
          </div>
        </Card>
      </div>

      {list.some(isSlipped) && <div data-ann="slipped" className="flex items-center gap-2 rounded-lg border border-amber-200 bg-amber-50 px-3 py-2 text-[13px] text-amber-900"><AlertCircle className="size-4" />{list.filter(isSlipped).length} tasks slipped from yesterday. They are marked below.</div>}

      <DndContext sensors={sensors} onDragStart={(e) => setDragging(String(e.active.id))} onDragEnd={onEnd} onDragCancel={() => setDragging(null)}>
        <div className="grid grid-cols-12 gap-6">
          <Card className="col-span-5 self-start overflow-hidden">
            <span data-ann="list" /><CardHead title="In order" sub="Drag to reorder, or onto the calendar to plan. Keyboard: focus the handle, Space, arrows." />
            <div data-ann="filters" className="flex flex-wrap gap-1.5 px-4 pb-2.5">{([['all', 'All'], ['mine', 'Mine'], ['agents', 'From agents'], ['urgent', 'Critical or high']] as const).map(([k, l]) => (
              <button key={k} onClick={() => setQf(k)} className={cx('rounded-full px-2.5 py-0.5 text-xs ring-1 cursor-pointer', qf === k ? 'bg-zinc-900 text-white ring-zinc-900' : 'text-zinc-700 ring-zinc-300 hover:bg-zinc-50')}>
                {l} <span className="tabular-nums opacity-70">{list.filter(QF[k]).length}</span></button>))}</div>
            <SortableContext items={shown.map((g) => `l|${g.id}`)} strategy={verticalListSortingStrategy}>
              <ul className="divide-y divide-zinc-100 border-t border-zinc-100">
                {shown.map((g, i) => {
                  const before = list.slice(0, i).reduce((n, x) => n + x.minutes, 0)
                  const cut = before <= cap && before + g.minutes > cap
                  return <Fragment key={g.id}>
                    {cut && <li className="flex items-center gap-2 bg-rose-50/60 px-4 py-1 text-[11px] font-medium text-rose-700"><span className="h-px flex-1 bg-rose-300" />Over capacity below this line<span className="h-px flex-1 bg-rose-300" /></li>}
                    <Row g={g} i={i} at={sched[g.id]} onPlan={() => setAt({ ...sched, [g.id]: snap(nowH + 0.25) })} />
                  </Fragment>
                })}
              </ul>
            </SortableContext>
            {list.length === 0 && <Empty title="Nothing planned" sub="Your list is empty for today." />}
          </Card>

          <Card className="col-span-7 overflow-hidden">
            <span data-ann="calendar" /><CardHead title="Calendar" sub="Blue blocks are planned work (your tasks and agents' requests), not calendar events. Grey blocks come from your calendar." right={<div className="flex rounded-lg bg-zinc-100 p-0.5 text-xs"><span className="rounded-md bg-white px-2.5 py-1 font-medium shadow-xs">Day</span><span title="Week view comes after V1" className="px-2.5 py-1 whitespace-nowrap text-zinc-500">Week · after V1</span></div>} />
            <GridDrop gridRef={grid}>
              {Array.from({ length: END - START }, (_, i) => (
                <div key={i} className="absolute right-0 left-0 border-t border-zinc-100" style={{ top: i * HOUR }}>
                  <span className="absolute -top-2 left-3 bg-white px-1 text-[11px] tabular-nums text-zinc-500">{START + i}:00</span>
                </div>))}
              {weekend && <p className="absolute top-2 right-3 left-16 z-10 rounded-md bg-zinc-50 px-2.5 py-1 text-xs text-zinc-500 ring-1 ring-zinc-200">Weekend: no meetings in your calendar today.</p>}
              {(weekend ? [] : CAL_FIXED).map((m) => (
                <div key={m.id} className="absolute right-3 left-16 rounded-md border border-zinc-200 bg-[repeating-linear-gradient(135deg,#f4f4f5_0_6px,#fafafa_6px_12px)] px-2.5 py-1 text-xs text-zinc-500"
                  style={{ top: (m.start - START) * HOUR + 1, height: (m.minutes / 60) * HOUR - 2 }} title={`From your calendar: ${m.title}, ${hm(m.start)}, ${m.minutes} min`}>{m.title} · {hm(m.start)}</div>))}
              {list.filter((g) => sched[g.id] !== undefined).map((g) => <Block key={g.id} g={g} h={sched[g.id]} onRemove={() => { const n = { ...sched }; delete n[g.id]; setAt(n) }} />)}
              <div className="pointer-events-none absolute right-0 left-14 z-10 flex items-center" style={{ top: (nowH - START) * HOUR }}>
                <span className="size-2 -translate-x-1 rounded-full bg-rose-500" /><span className="h-px flex-1 bg-rose-500" />
              </div>
            </GridDrop>
          </Card>
        </div>
        <DragOverlay dropAnimation={null}>{dragged ? (
          <div className="flex w-[360px] items-center gap-2 rounded-lg border border-zinc-200 bg-white px-3 py-2 shadow-xl"><GripVertical className="size-4 text-zinc-500" /><span className="truncate font-medium">{dragged.title}</span><span className="ml-auto text-xs text-zinc-500">{dragged.minutes} min</span></div>
        ) : null}</DragOverlay>
      </DndContext>
    </div>
  )
}

function GridDrop({ gridRef, children }: { gridRef: React.RefObject<HTMLDivElement | null>; children: React.ReactNode }) {
  const { setNodeRef, isOver } = useDroppable({ id: 'grid' })
  return (
    <div className="max-h-[640px] overflow-y-auto border-t border-zinc-100 py-3">
      <div ref={(n) => { setNodeRef(n); gridRef.current = n }} className={cx('relative mx-1 transition-colors', isOver && 'bg-indigo-50/40')} style={{ height: (END - START) * HOUR }}>{children}</div>
    </div>
  )
}

function Row({ g, i, at, onPlan }: { g: Gesture; i: number; at?: number; onPlan: () => void }) {
  const s = useStore()
  const { attributes, listeners, setNodeRef, transform, transition, isDragging } = useSortable({ id: `l|${g.id}` })
  return (
    <li ref={setNodeRef} style={{ transform: CSS.Transform.toString(transform), transition }} className={cx('group flex items-center gap-2 bg-white py-2 pr-3 pl-1.5', isDragging && 'opacity-40')}>
      <button {...attributes} {...listeners} aria-label={`Move ${g.title}`} className="cursor-grab rounded p-1 text-zinc-300 hover:bg-zinc-100 hover:text-zinc-600 active:cursor-grabbing"><GripVertical className="size-4" /></button>
      <span className="w-4 text-right text-xs tabular-nums text-zinc-500">{i + 1}</span>
      <span className={cx('h-7 w-[3px] rounded', RISK[g.risk].bar)} />
      <button className="min-w-0 flex-1 text-left cursor-pointer" onClick={() => s.openGesture(g.id)}>
        <span className="flex items-center gap-1.5"><span className="truncate font-medium">{g.title}</span>{isSlipped(g) && <Badge className="bg-amber-100 text-amber-900 ring-1 ring-amber-300"><AlertCircle className="size-3" />Slipped from yesterday</Badge>}</span>
        <span className="flex items-center gap-2 text-xs text-zinc-500"><ProjectTag p={g.project} />· {g.minutes} min{at !== undefined && <> · <span className="text-indigo-700">at {hm(at)}</span></>}</span>
      </button>
      {at === undefined && <Button size="sm" v="ghost" className="opacity-0 group-hover:opacity-100" onClick={onPlan}><CalendarPlus className="size-3.5" />Plan</Button>}
    </li>
  )
}

function Block({ g, h, onRemove }: { g: Gesture; h: number; onRemove: () => void }) {
  const s = useStore()
  const { attributes, listeners, setNodeRef, transform, isDragging } = useDraggable({ id: `b|${g.id}` })
  const height = Math.max(24, (g.minutes / 60) * HOUR - 2)
  return (
    <div ref={setNodeRef} {...attributes} {...listeners}
      style={{ top: (h - START) * HOUR + 1, height, transform: transform ? `translateY(${transform.y}px)` : undefined }}
      className={cx('group absolute right-3 left-16 z-20 flex cursor-grab gap-2 overflow-hidden rounded-md border border-indigo-200 bg-indigo-50 px-2.5 py-1 text-xs active:cursor-grabbing', isDragging && 'z-30 shadow-lg ring-2 ring-indigo-300')}>
      <span className={cx('w-1 shrink-0 rounded', projectColor(g.project))} />
      <span className={cx('min-w-0 flex-1', g.minutes < 45 && 'flex items-baseline gap-2')} onDoubleClick={() => s.openGesture(g.id)}>
        <span className="block truncate font-medium text-indigo-950">{g.title}</span>
        <span className="shrink-0 text-indigo-700/80">{hm(h + (transform ? snap(transform.y / HOUR) : 0))} · {g.minutes} min</span>
      </span>
      <button aria-label="Remove from calendar" onPointerDown={(e) => e.stopPropagation()} onClick={onRemove} className="self-start rounded p-0.5 text-indigo-400 opacity-0 group-hover:opacity-100 hover:bg-indigo-100 hover:text-indigo-700 cursor-pointer"><X className="size-3" /></button>
    </div>
  )
}
