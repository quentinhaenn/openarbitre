// The served gestures and the one way to send them (ST-210 N-69, docs/contract/ST-217.md "Call recipe"). Pure; the page passes the transport. Tested by pilotWrites.test.ts.
import type { Obj, Result } from './api.ts'

export type Verb = { action: string; label: string; name: string; input: Obj; enabled: boolean; reason: string; takesNote: boolean; confirm: boolean }
export type Sent = { ok: boolean; text: string }
export type Transport = (name: string, input: Obj) => Promise<Result | null>

export const NOTE_MAX = 500
export const NOTHING_SENT = 'Nothing was sent: the Touch ID window is closed or another action is running.'

/** The gestures of a work item row: `actions`, then the `other_actions` it does not already list. */
export const itemVerbs = (_row: Obj): Verb[] => []

/** The gestures about one session of `agents.session.list`; the work item's own ones are left to its row. */
export const sessionVerbs = (_row: Obj): Verb[] => []

/** `page`: decided where the document is read; `cli`: needs an input no row holds; else `send`. */
export const wayOf = (_v: Verb): 'send' | 'page' | 'cli' => 'send'

/** A closed `reason` in words; an unknown one verbatim. */
export const reasonWords = (_reason: string): string => ''

/** What the pilot reads before the second act; never empty for a verb served with `confirm`. */
export const confirmWords = (_v: Verb): string => ''

/** The verbs a row shows first, the others it can send, and those the engine refuses now. */
export const groupVerbs = (_vs: Verb[]): { main: Verb[]; more: Verb[]; off: Verb[] } => ({ main: [], more: [], off: [] })

/** The input of a verb's call: what was served, plus `project`, `cites` and the note where that call takes them. */
export const callInput = (_v: Verb, _project: string, _note: string): Obj => ({})

/** Sends one served verb at most once, never retried; a refusal comes back in words. */
export const sendVerb = async (_send: Transport, _verbs: Verb[], _action: string, _o: { project?: string; note?: string; confirmed?: boolean } = {}): Promise<Sent> => ({ ok: false, text: '' })
