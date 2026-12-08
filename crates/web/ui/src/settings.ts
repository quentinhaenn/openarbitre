// Critical targets field of Settings: the chips shown, and when Save may run (ST-44b, ST-80). No I/O here.
import { strings, type Result } from './api.ts'

/** `null` until a read succeeded; Save is off while it is `null`. */
export type TargetsRead = { targets: string[] } | null

/** The stored list from the `agents.settings.get` answer; a missing or failed answer reads nothing. */
export const readTargets = (r: Result | null): TargetsRead => (r && r.ok ? { targets: [...new Set(strings(r.data, 'critical_targets'))] } : null)

/** The `arbitre.settings.set` input for the window length: the key the gate and presence read. */
export const presenceMinutesInput = (n: number) => ({ key: 'arbitre.presence_minutes', value: String(n) })

export const canSave = (read: TargetsRead) => read !== null

/** The list with `raw` (trimmed) added at the end; blank and already listed text change nothing. */
export const addTarget = (targets: string[], raw: string): string[] => {
  const t = raw.trim()
  return !t || targets.includes(t) ? targets : [...targets, t]
}

export const removeTarget = (targets: string[], t: string): string[] => targets.filter((x) => x !== t)

/** Chip colours (theme-mapped Tailwind scales); one label always gets the same one. */
export const TONES = ['bg-rose-50 text-rose-800 ring-rose-200', 'bg-amber-50 text-amber-900 ring-amber-200', 'bg-emerald-50 text-emerald-800 ring-emerald-200', 'bg-sky-50 text-sky-800 ring-sky-200', 'bg-violet-50 text-violet-800 ring-violet-200', 'bg-teal-50 text-teal-800 ring-teal-200'] as const
export const toneOf = (label: string): string => TONES[[...label].reduce((n, c) => n + c.codePointAt(0)!, 0) % TONES.length]
