// The week view of Today: pure mappers and rules, no DOM (ST-12, `.ctdd/stories/ST-12/`). Tested by week.test.ts.
import { list, num, str, type Obj, type Result } from './api.ts'
import { outcomeLine } from './card.ts'
import { hm } from './model.ts'

export type WeekLine = { id: string; title: string; duration: number; isNew: boolean }
export type WeekDay = { date: string; closed: boolean; capacity: number; blocks: number; load: number; items: WeekLine[] }
export type Unplaced = { id: string; title: string; duration: number; reason: string; from?: string; suggest?: string }
export type Week = { from: string; to: string; agenda: string; days: WeekDay[]; unplaced: Unplaced[]; changes: string[] }
export type Block = { name: string; minutes: number; days: string; environment: string; problem?: string }

const line = (o: Obj): WeekLine | null => {
  const id = str(o, 'id')
  const title = str(o, 'title')
  return id && title ? { id, title, duration: num(o, 'duration') ?? 0, isNew: o.new === true } : null
}

/** `plan.week`; null when the answer is not a week. */
export function toWeek(o: Obj): Week | null {
  const from = str(o, 'from')
  const to = str(o, 'to')
  if (!from || !to) return null
  const days = list(o, 'days').flatMap((d) => {
    const date = str(d, 'date')
    const capacity = num(d, 'capacity')
    const load = num(d, 'load')
    if (!date || capacity === undefined || load === undefined) return []
    return [{ date, closed: d.closed === true, capacity, blocks: num(d, 'blocks') ?? 0, load, items: list(d, 'items').flatMap((i) => line(i) ?? []) }]
  })
  const unplaced = list(o, 'unplaced').flatMap((u) => {
    const l = line(u)
    return l ? [{ id: l.id, title: l.title, duration: l.duration, reason: str(u, 'reason') ?? '', from: str(u, 'from'), suggest: str(u, 'suggest') }] : []
  })
  const changes = Array.isArray(o.changes) ? o.changes.filter((c): c is string => typeof c === 'string') : []
  return { from, to, agenda: str(o, 'agenda') ?? 'none', days, unplaced, changes }
}

const DAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat']
const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec']

/** "Mon 7 Dec" from "2026-12-07". */
export const dayLabel = (date: string): string => {
  const d = new Date(`${date}T00:00:00Z`)
  return Number.isNaN(d.getTime()) ? date : `${DAYS[d.getUTCDay()]} ${d.getUTCDate()} ${MONTHS[d.getUTCMonth()]}`
}

/** What a column shows: a closed day says so, an open day its load against its net capacity. */
export function column(d: WeekDay) {
  return {
    label: dayLabel(d.date),
    closed: d.closed,
    load: d.closed ? '' : `${hm(d.load)} of ${hm(d.capacity)}`,
    blocks: d.blocks > 0 ? `Blocks ${hm(d.blocks)}` : '',
    over: !d.closed && d.load > d.capacity,
  }
}

/** The reason word of an unplaced item, with the suggestion of an urgent one and the old day of a slipped one. */
export function unplacedLine(u: Unplaced): string {
  const why =
    u.reason === 'urgent' ? `Urgent or overdue: not placed for you${u.suggest ? `, first day with room is ${dayLabel(u.suggest)}` : ''}` :
    u.reason === 'too_long' ? 'Longer than any open day' :
    u.reason === 'no_room' ? 'No room left this week' : u.reason
  return u.from ? `${why}. Was planned for ${dayLabel(u.from)}.` : `${why}.`
}

/** The capacity is the calendar's only when it was read; any other answer is a port error id. */
export const agendaNote = (agenda: string): string | null =>
  agenda === 'none' || agenda === 'read' ? null :
  agenda === 'empty' ? 'Your calendar is not fetched yet: press Refresh. Until then days use your capacity setting.' :
  `The capacity is not your calendar's: it could not be read (${agenda}), so days use your capacity setting.`

export type Choice = 'this' | 'next'

/** The window to ask for: this week is the server default; next week starts on the next Monday. */
export function windowFor(c: Choice, today: Date): { from?: string } {
  if (c === 'this') return {}
  const d = new Date(Date.UTC(today.getFullYear(), today.getMonth(), today.getDate()))
  d.setUTCDate(d.getUTCDate() + (8 - (d.getUTCDay() || 7)))
  return { from: d.toISOString().slice(0, 10) }
}

/** Friday evening and the weekend look at next week first. */
export const defaultChoice = (now: Date): Choice => ((now.getDay() === 5 && now.getHours() >= 17) || now.getDay() === 6 || now.getDay() === 0 ? 'next' : 'this')

/** `plan.week.apply` for what is shown: its window spelled out and the shown `changes`, never a recomputed list. */
export const applyInput = (w: Week) => ({ from: w.from, span: w.days.length, changes: w.changes.join(',') })

/** What to say after Apply (the screen re-reads in every case, so a stale proposal is replaced). */
export function applyOutcome(r: Result): { ok: boolean; text: string } {
  if (r.ok) {
    const planned = num(r.data, 'planned') ?? 0
    const left = num(r.data, 'unplaced') ?? 0
    return { ok: true, text: `${planned} task${planned === 1 ? '' : 's'} planned${left ? `, ${left} not placed` : ''}.` }
  }
  if (r.id === 'proposal_changed') return { ok: false, text: 'Your list changed since this proposal. Here is the new one: check it, then apply again.' }
  return outcomeLine(r)
}

/** `plan.block.list`. */
export const toBlocks = (o: Obj): Block[] =>
  list(o, 'blocks').flatMap((b) => {
    const name = str(b, 'name')
    return name ? [{ name, minutes: num(b, 'minutes') ?? 0, days: str(b, 'days') ?? '', environment: str(b, 'environment') ?? 'employer', problem: str(b, 'problem') }] : []
  })

/** `plan.block.set` input from the form; null while the form is not fillable. */
export function blockInput(name: string, minutes: string, days: string): { name: string; minutes: number; days: string } | null {
  const m = Number(minutes)
  if (!name.trim() || !Number.isInteger(m) || m < 1 || m > 1440) return null
  return { name: name.trim(), minutes: m, days: days.trim() || 'weekdays' }
}
