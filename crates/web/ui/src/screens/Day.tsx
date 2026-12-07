import { AlertCircle } from 'lucide-react'
import { useState } from 'react'
import { post, type Result } from '../api.ts'
import { answerOutcome, answerWait, applyInput, applyOutcome, controls, loadWords, openQuestions, rows, toDayProposal, toggle, warningWords, type Row } from '../day.ts'
import { outcomeLine } from '../card.ts'
import { DAY_NEEDS } from '../greyed.ts'
import { hm } from '../model.ts'
import { useRead, useStore } from '../store.tsx'
import { agendaNote, dayLabel } from '../week.ts'
import { Button, Loading } from '../ui.tsx'

const ASK = 'arbitre.item.answer'

/** The day of Today: the morning proposal (days only, no times), Apply on the ticked changes, then the open questions. */
export function DayView() {
  const s = useStore()
  const r = useRead('plan.arbitrate')
  const p = r?.ok ? toDayProposal(r.data) : null
  const key = p?.changes.join(',') ?? ''
  // Ticks belong to one proposal: a new list of changes starts with everything ticked again.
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
              <input
                type="checkbox"
                aria-label={`Apply: ${x.title}, ${x.words}`}
                checked={!off.has(x.change)}
                onChange={() => setUnticked({ key, off: toggle(off, x.change!) })}
                className="size-4"
              />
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
