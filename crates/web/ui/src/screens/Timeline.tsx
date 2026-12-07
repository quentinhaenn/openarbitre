// The timeline of today: the calendar's events (grey) and your own blocks (blue) on a time grid, with the now line (ST-10).
import { useRead } from '../store.tsx'
import { clock, hours, place, toTimeline } from '../timeline.ts'
import { agendaNote } from '../week.ts'
import { cx, Loading } from '../ui.tsx'

const HOUR = 44

export function TimelineView() {
  const r = useRead('plan.day.timeline')
  const t = r?.ok ? toTimeline(r.data) : null
  if (!r) return <Loading />
  if (!t) return <p className="text-[13px] text-zinc-600">The timeline could not be read.</p>
  const { start, end } = hours(t.events)
  const note = agendaNote(t.agenda)
  const allDay = t.events.filter((e) => e.allDay)
  const top = (m: number) => ((m - start * 60) / 60) * HOUR
  return (
    <div className="space-y-2">
      {note && <p role="status" className="text-[13px] text-amber-900">{note}</p>}
      {t.agenda === 'none' && <p className="text-[13px] text-zinc-600">No calendar is connected: connect one with `arbitre calendar connect`.</p>}
      {allDay.length > 0 && <p className="rounded-md bg-zinc-50 px-2.5 py-1 text-xs text-zinc-600 ring-1 ring-zinc-200">{allDay.length} all-day {allDay.length === 1 ? 'event' : 'events'} on your calendar.</p>}
      <div className="relative" style={{ height: (end - start) * HOUR }} aria-label="Timeline of today">
        {Array.from({ length: end - start }, (_, i) => (
          <div key={i} className="absolute right-0 left-0 border-t border-zinc-100" style={{ top: i * HOUR }}>
            <span className="absolute -top-2 left-0 bg-white px-1 text-[11px] text-zinc-500 tabular-nums">{start + i}:00</span>
          </div>
        ))}
        {place(t.events.filter((e) => !e.allDay)).map((e, i) => (
          <div
            key={i}
            title={`${e.kind === 'block' ? 'Planned block' : 'From your calendar'}, ${clock(e.from)} to ${clock(e.to)}`}
            className={cx('absolute overflow-hidden rounded-md border px-2 py-0.5 text-xs', e.kind === 'block' ? 'border-indigo-200 bg-indigo-50 text-indigo-900' : 'border-zinc-200 bg-zinc-100 text-zinc-600')}
            style={{ top: top(e.from) + 1, height: ((e.to - e.from) / 60) * HOUR - 2, left: `calc(3rem + (100% - 3rem) * ${e.lane / e.lanes})`, width: `calc((100% - 3rem) / ${e.lanes} - 2px)` }}
          >
            {e.kind === 'block' ? 'Planned block' : 'Meeting'} · {clock(e.from)} to {clock(e.to)}
          </div>
        ))}
        {t.now >= start * 60 && t.now <= end * 60 && (
          <div className="pointer-events-none absolute right-0 left-10 z-10 flex items-center" style={{ top: top(t.now) }} aria-label={`Now, ${clock(t.now)}`}>
            <span className="size-2 -translate-x-1 rounded-full bg-rose-500" />
            <span className="h-px flex-1 bg-rose-500" />
          </div>
        )}
      </div>
    </div>
  )
}
