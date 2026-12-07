// Critical targets field of Settings: the text shown, and when Save may run (ST-44b). No I/O here.
import { strings, type Result } from './api.ts'

/** `null` until a read succeeded; Save is off while it is `null`. */
export type TargetsRead = { text: string } | null

/** The field's text from the `agents.settings.get` answer; a missing or failed answer reads nothing. */
export const readTargets = (r: Result | null): TargetsRead => (r && r.ok ? { text: strings(r.data, 'critical_targets').join('\n') } : null)

export const canSave = (read: TargetsRead) => read !== null

export const toList = (text: string) => text.split('\n').map((t) => t.trim()).filter(Boolean)
