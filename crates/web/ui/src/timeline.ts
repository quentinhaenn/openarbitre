// The day timeline of Today: pure mappers and layout, no DOM (ST-10). Tested by timeline.test.ts. Times are local minutes of the day; no titles exist.
import { list, num, str, type Obj } from './api.ts'

export type TEvent = { from: number; to: number; allDay: boolean; kind: 'meeting' | 'block'; title: string }
export type Timeline = { date: string; agenda: string; now: number; events: TEvent[] }

/** `plan.day.timeline`; null when the answer is not a timeline. */
export function toTimeline(o: Obj): Timeline | null {
  const date = str(o, 'date')
  const now = num(o, 'now')
  if (!date || now === undefined) return null
  const events = list(o, 'events').flatMap((e): TEvent[] => {
    const [from, to] = [num(e, 'from'), num(e, 'to')]
    const kind = str(e, 'kind')
    return from !== undefined && to !== undefined && to > from && (kind === 'meeting' || kind === 'block') ? [{ from, to, allDay: e.all_day === true, kind, title: (str(e, 'title') ?? '').trim() }] : []
  })
  return { date, agenda: str(o, 'agenda') ?? 'none', now, events }
}

/** The event's own title; "Meeting" or "Planned block" when it has none. */
export const eventTitle = (e: Pick<TEvent, 'kind' | 'title'>) => e.title || (e.kind === 'block' ? 'Planned block' : 'Meeting')

/** Colours and kind word per event kind: the one place a colour setting plugs in. */
export const KIND = {
  meeting: { tone: 'border-sky-300 bg-sky-100 text-sky-950', word: 'Calendar event' },
  block: { tone: 'border-indigo-300 bg-indigo-100 text-indigo-950', word: 'Planned block' },
} as const

/** `H:MM` of a minute of the day. */
export const clock = (m: number) => `${Math.floor(m / 60)}:${String(m % 60).padStart(2, '0')}`

/** The hours shown: 8 to 18 at least, widened to the timed events. */
export function hours(events: TEvent[]): { start: number; end: number } {
  const timed = events.filter((e) => !e.allDay)
  return { start: Math.min(8, ...timed.map((e) => Math.floor(e.from / 60))), end: Math.max(18, ...timed.map((e) => Math.ceil(e.to / 60))) }
}

export type Placed = TEvent & { lane: number; lanes: number }

/** Overlapping events side by side: each takes the first free lane; a cluster shares its widest lane count. */
export function place(events: TEvent[]): Placed[] {
  const sorted = [...events].sort((a, b) => a.from - b.from || a.to - b.to)
  const out: Placed[] = []
  let cluster: Placed[] = []
  let ends: number[] = []
  let reach = -1
  const close = () => cluster.forEach((p) => (p.lanes = ends.length))
  for (const e of sorted) {
    if (e.from >= reach) {
      close()
      cluster = []
      ends = []
    }
    let lane = ends.findIndex((x) => x <= e.from)
    if (lane < 0) lane = ends.length
    ends[lane] = e.to
    reach = Math.max(reach, e.to)
    const p = { ...e, lane, lanes: 1 }
    cluster.push(p)
    out.push(p)
  }
  close()
  return out
}
