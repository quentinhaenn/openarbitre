import { AlertCircle, Trash2 } from 'lucide-react'
import { useState } from 'react'
import { post, type Result } from '../api.ts'
import { WEEK_NEEDS } from '../greyed.ts'
import { outcomeLine } from '../card.ts'
import { useRead, useStore } from '../store.tsx'
import { agendaNote, applyInput, applyOutcome, blockInput, column, defaultChoice, toBlocks, toWeek, unplacedLine, windowFor, type Choice } from '../week.ts'
import { Badge, Button, cx, Loading } from '../ui.tsx'

const CHOICES: { id: Choice; label: string }[] = [{ id: 'this', label: 'This week' }, { id: 'next', label: 'Next week' }]

/** The week of Today: proposal, unplaced items, Apply, and the recurring blocks form. */
export function WeekView() {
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
  const apply = () => week && void say(post('plan.week.apply', applyInput(week)), (x) => applyOutcome(x))
  const note = week ? agendaNote(week.agenda) : null
  return (
    <div className="space-y-3">
      <div className="flex flex-wrap items-center gap-2">
        <div role="group" aria-label="Which week" className="flex gap-1.5">
          {CHOICES.map((c) => (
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
            {week.days.map((d) => {
              const c = column(d)
              return (
                <li key={d.date} className={cx('rounded-lg border p-2 text-[13px]', c.closed ? 'border-zinc-200 bg-zinc-50 text-zinc-600' : 'border-zinc-300 bg-white')}>
                  <p className="font-semibold">{c.label}</p>
                  {c.closed ? <p className="text-xs">Closed</p> : <p className={cx('text-xs tabular-nums', c.over ? 'text-rose-700' : 'text-zinc-600')}>{c.load}{c.over && ', too much'}</p>}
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
            })}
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
      <Blocks />
    </div>
  )
}

/** Recurring blocks: declared here, taken from the capacity of their days. */
function Blocks() {
  const s = useStore()
  const r = useRead('plan.block.list')
  const [name, setName] = useState('')
  const [minutes, setMinutes] = useState('')
  const [days, setDays] = useState('')
  const blocks = r?.ok ? toBlocks(r.data) : []
  const setOk = s.can([...WEEK_NEEDS.blockSet]).real
  const removeOk = s.can([...WEEK_NEEDS.blockRemove]).real
  const input = blockInput(name, minutes, days)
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
              {b.problem ? <span className="text-xs text-rose-700">ignored: {b.problem}</span> : <span className="text-xs text-zinc-600">{b.minutes} min · {b.days}</span>}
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
        <Button type="submit" size="sm" disabled={!input || !setOk}>Declare</Button>
      </form>
    </section>
  )
}
