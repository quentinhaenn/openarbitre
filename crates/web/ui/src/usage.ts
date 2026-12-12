// View logic of the usage gauges (ST-43 RG-ST43-4.2): `agents.limits.show` output to what the top bar shows. Pure.
import { list, num, str, type Obj } from './api.ts'

export const ACTION = 'agents.limits.show'
const OLD_MS = 15 * 60_000
const HIGH = 80
const DAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat']

export type WindowView = {
  kind: 'value' | 'old' | 'reset' | 'unavailable'
  /** Full words: value or reason. */
  text: string
  /** Chip text. */
  short: string
  /** Only for `value` and `old`: the bar. */
  pct?: number
  level: 'normal' | 'high'
}
export type AlertView = { key: string; text: string }
export type ModeView = { id: 'normal' | 'economy' | 'reserve'; label: string; tone: 'ok' | 'warn' | 'crit'; hint: string }
export type UsageView = { five_hour: WindowView; seven_day: WindowView; alerts: AlertView[]; mode?: ModeView }
const MODES: Record<string, ModeView> = {
  normal: { id: 'normal', label: 'Normal', tone: 'ok', hint: 'Normal: usage is below 75 % of the 5-hour and 7-day limits; agents launch as usual.' },
  economy: { id: 'economy', label: 'Economy', tone: 'warn', hint: 'Economy: usage is 75 % or more; closed codeur tasks drop to the cheapest tier, and background roles (setup, inbox triage) do not launch. Your own gestures still run.' },
  reserve: { id: 'reserve', label: 'Reserve', tone: 'crit', hint: 'Reserve: usage is 90 % or more; no agent launches on its own, only your own gestures run, to keep the last of the quota for you.' },
}

/** Tooltip text of a gauge: what the window is and what the chip state means. */
export function windowHint(which: 'five_hour' | 'seven_day', v: WindowView): string {
  const what = which === 'five_hour' ? 'The 5-hour window: usage of the rolling 5-hour session limit.' : 'The 7-day window: usage of the weekly limit.'
  const state: Record<WindowView['kind'], string> = {
    value: 'Percentage used; the time is when the window resets.',
    old: `"old": the last reading is more than ${OLD_MS / 60_000} minutes old, so the figure may be out of date.`,
    reset: 'The window has reset; waiting for a new reading.',
    unavailable: 'No reading is available.',
  }
  return `${what} ${state[v.kind]}`
}

const two = (n: number) => String(n).padStart(2, '0')

/** Local `HH:MM`, with the weekday when not the day of `nowMs`. */
export function resetTime(ms: number, nowMs: number): string {
  const d = new Date(ms)
  const hm = `${two(d.getHours())}:${two(d.getMinutes())}`
  return d.toDateString() === new Date(nowMs).toDateString() ? hm : `${DAYS[d.getDay()]} ${hm}`
}

const pctOf = (v: unknown): number | undefined => {
  const n = typeof v === 'string' && v.trim() !== '' ? Number(v) : NaN
  return n >= 0 && n <= 100 ? n : undefined
}

const bad: WindowView = { kind: 'unavailable', text: 'cannot read the usage', short: 'cannot read', level: 'normal' }

function windowView(g: unknown, nowMs: number): WindowView {
  if (!g || typeof g !== 'object') return bad
  const o = g as Obj
  const kind = str(o, 'kind')
  if (kind === 'unavailable') {
    const reason = str(o, 'reason') || 'no reading yet'
    return { kind: 'unavailable', text: `unavailable: ${reason}`, short: 'unavailable', level: 'normal' }
  }
  const resets = num(o, 'resets_at')
  if (resets === undefined) return bad
  if (kind === 'reset' || nowMs >= resets) return { kind: 'reset', text: 'window reset, waiting for a new reading', short: 'reset', level: 'normal' }
  const pct = pctOf(o.pct)
  const read = num(o, 'read_at')
  if (kind !== 'value' || pct === undefined || read === undefined) return bad
  const when = resetTime(resets, nowMs)
  const level = pct >= HIGH ? 'high' : 'normal'
  const age = nowMs - read
  if (age > OLD_MS) {
    const min = Math.floor(age / 60_000)
    return { kind: 'old', text: `${pct} % · resets ${when} · read ${min} min ago`, short: `${pct} % · old`, pct, level }
  }
  return { kind: 'value', text: `${pct} % · resets ${when}`, short: `${pct} % · ${when}`, pct, level }
}

export function usageView(data: Obj, nowMs: number): UsageView {
  const g = data.gauges && typeof data.gauges === 'object' ? (data.gauges as Obj) : {}
  const alerts = list(data, 'alerts').flatMap((a) => {
    const resets = num(a, 'resets_at')
    const pct = pctOf(a.pct)
    if (resets === undefined || pct === undefined || resets <= nowMs) return []
    return [{ key: String(resets), text: `5-hour usage reached ${pct} %: sessions may stop at the limit. It resets ${resetTime(resets, nowMs)}.` }]
  })
  const mode = typeof data.mode === 'string' && Object.hasOwn(MODES, data.mode) ? MODES[data.mode] : undefined
  return { five_hour: windowView(g.five_hour, nowMs), seven_day: windowView(g.seven_day, nowMs), alerts, ...(mode ? { mode: { ...mode } } : {}) }
}

/** The overview sub-line for the sessions at a limit hit; none at 0 or when unreadable. */
export function blockedText(data: Obj): string | undefined {
  const n = num(data, 'blocked')
  return n !== undefined && n > 0 ? `${n} blocked by the usage limit` : undefined
}
