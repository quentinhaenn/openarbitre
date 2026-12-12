// Critical targets field of Settings: the chips shown, and when Save may run (ST-44b, ST-80). No I/O here.
import { strings, type Result } from './api.ts'

/** `null` until a read succeeded; Save is off while it is `null`. */
export type TargetsRead = { targets: string[] } | null

/** The stored list from the `agents.settings.get` answer; a missing or failed answer reads nothing. */
export const readTargets = (r: Result | null): TargetsRead => (r && r.ok ? { targets: [...new Set(strings(r.data, 'critical_targets'))] } : null)

/** The `anvil.settings.set` input for the window length: the key the gate and presence read. */
export const presenceMinutesInput = (n: number) => ({ key: 'anvil.presence_minutes', value: String(n) })

export const canSave = (read: TargetsRead) => read !== null

/** The list with `raw` (trimmed) added at the end; blank and already listed text change nothing. */
export const addTarget = (targets: string[], raw: string): string[] => {
  const t = raw.trim()
  return !t || targets.includes(t) ? targets : [...targets, t]
}

export const removeTarget = (targets: string[], t: string): string[] => targets.filter((x) => x !== t)

/** Chip colours (theme-mapped Tailwind scales); one label always gets the same one. */
export const TONES = ['bg-error/10 text-error ring-error/40', 'bg-attention/10 text-attention ring-attention/40', 'bg-success/10 text-success ring-success/40', 'bg-hover text-ink ring-line-strong', 'bg-hover text-ink ring-line-strong', 'bg-hover text-ink ring-line-strong'] as const
export const toneOf = (label: string): string => TONES[[...label].reduce((n, c) => n + c.codePointAt(0)!, 0) % TONES.length]
