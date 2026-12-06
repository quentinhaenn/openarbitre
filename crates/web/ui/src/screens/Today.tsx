// Today (frame 04): your list in the server's order. Real: plan.list, move, done, add. Greyed: slipped, capacity, push overflow, calendar.
import { AlertCircle, ArrowDown, ArrowUp, Check } from 'lucide-react'
import { useState } from 'react'
import { list, post, type Result } from '../api.ts'
import { hm, toItem, type Item } from '../model.ts'
import { outcomeLine } from '../card.ts'
import { href } from '../route.ts'
import { useRead, useStore } from '../store.tsx'
import { Badge, Button, Card, CardHead, Empty, Loading, NotYet } from '../ui.tsx'

export function Today() {
  const s = useStore()
  const r = useRead('plan.list')
  const [title, setTitle] = useState('')
  const [minutes, setMinutes] = useState('')
  const items = r?.ok ? list(r.data, 'items').flatMap((o) => toItem(o) ?? []) : []
  const off = !s.can(['plan.list', 'plan.move']).real
  const say = async (p: Promise<Result>) => {
    try {
      const x = await p
      s.setSay(outcomeLine(x))
    } catch {
      s.setSay({ ok: false, text: 'The server cannot be reached.' })
    }
    s.reload()
  }
  const move = (i: Item, to: number) => say(post('plan.move', { id: i.id, to }))
  const add = () => {
    const n = Number(minutes)
    void say(post('plan.add', { title: title.trim(), ...(minutes && Number.isInteger(n) ? { minutes: n } : {}) }))
    setTitle('')
    setMinutes('')
  }
  return (
    <div className="space-y-5">
      <div className="flex items-end justify-between gap-6">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Today</h1>
          <p className="text-zinc-600">{new Date().toLocaleDateString('en-GB', { weekday: 'long', day: 'numeric', month: 'long' })}</p>
        </div>
        <Card className="px-4 py-2.5">
          <p className="text-xs text-zinc-600">Planned</p>
          <p className="text-lg font-semibold tabular-nums">{hm(items.reduce((n, i) => n + i.minutes, 0))}</p>
        </Card>
      </div>
      <div className="grid grid-cols-3 gap-3">
        <NotYet part="capacity" inline />
        <NotYet part="slipped" inline />
        <NotYet part="calendar" inline />
      </div>
      <Card className="overflow-hidden">
        <CardHead title="In order" sub="The server's order. Move a task up or down with the buttons (keyboard friendly)." />
        <form className="flex gap-2 px-4 pb-3" onSubmit={(e) => { e.preventDefault(); if (title.trim()) add() }}>
          <input aria-label="New task" placeholder="Add a task" value={title} onChange={(e) => setTitle(e.target.value)} className="h-8 flex-1 rounded-md border border-zinc-300 px-2.5 text-[13px]" />
          <input aria-label="Minutes" type="number" min={1} max={2400} placeholder="min" value={minutes} onChange={(e) => setMinutes(e.target.value)} className="h-8 w-20 rounded-md border border-zinc-300 px-2 text-[13px]" />
          <Button type="submit" size="sm" disabled={!title.trim() || off}>Add</Button>
        </form>
        {!r && <Loading />}
        <ul className="divide-y divide-zinc-100 border-t border-zinc-100">
          {items.map((i, n) => (
            <li key={i.id} className="flex items-center gap-3 px-4 py-2.5">
              <span className="w-5 text-right text-xs text-zinc-600 tabular-nums">{i.position}</span>
              <div className="min-w-0 flex-1">
                <p className="truncate font-medium">
                  {i.creator === 'agents' ? <a className="hover:underline" href={href({ page: 'needs', g: i.id })}>{i.title}</a> : i.title}
                </p>
                <p className="flex flex-wrap items-center gap-1.5 text-xs text-zinc-600">
                  {i.minutes} min{i.proposed && ' (proposed)'}
                  {i.due && <span>· due {i.due}</span>}
                  {i.urgent && <Badge className="bg-rose-50 text-rose-800 ring-1 ring-rose-200">Urgent</Badge>}
                  {i.overdue && <Badge className="bg-amber-100 text-amber-900"><AlertCircle className="size-3" aria-hidden />Overdue</Badge>}
                  {i.priority !== 'normal' && <span>· {i.priority} priority</span>}
                  {i.creator === 'agents' && <span>· asked by an agent</span>}
                </p>
              </div>
              <Button size="icon" v="ghost" aria-label={`Move ${i.title} up`} disabled={n === 0} onClick={() => void move(i, i.position - 1)}><ArrowUp className="size-4" /></Button>
              <Button size="icon" v="ghost" aria-label={`Move ${i.title} down`} disabled={n === items.length - 1} onClick={() => void move(i, i.position + 1)}><ArrowDown className="size-4" /></Button>
              {i.creator !== 'agents' && (
                <Button size="sm" onClick={() => void say(post('plan.done', { id: i.id }))}><Check className="size-3.5" aria-hidden />Done</Button>
              )}
            </li>
          ))}
          {r && items.length === 0 && <Empty title="Nothing planned" sub="Your list is empty." />}
        </ul>
      </Card>
    </div>
  )
}
