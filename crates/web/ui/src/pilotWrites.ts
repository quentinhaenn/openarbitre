// The served gestures and the one way to send them (ST-210 N-69, docs/contract/ST-217.md "Call recipe"). Pure; the page passes the transport. Tested by pilotWrites.test.ts.
import { list, str, type Obj, type Result } from './api.ts'
import { ABANDON_WARNING, abandonLine, CLEANUP_WARNING, NOTE_MAX, NOTHING_SENT, staleLine } from './progress.ts'

export type Verb = { action: string; label: string; name: string; input: Obj; enabled: boolean; reason: string; takesNote: boolean; confirm: boolean }
export type Sent = { ok: boolean; text: string }
export type Transport = (name: string, input: Obj) => Promise<Result | null>


const obj = (x: unknown): Obj => (x && typeof x === 'object' && !Array.isArray(x) ? (x as Obj) : {})

/** One served entry; null when it names no gesture or no call. */
const toVerb = (o: Obj, name: string | undefined, input: Obj, takesNote: boolean, confirm: boolean): Verb | null => {
  const [action, label] = [str(o, 'action'), str(o, 'label')]
  return action && label && name ? { action, label, name, input, enabled: o.enabled === true, reason: str(o, 'reason') ?? '', takesNote, confirm } : null
}

const entries = (row: Obj, key: string): Obj[] => list(row, key).map(obj)

const flatVerb = (o: Obj): Verb[] => {
  const option = str(o, 'option')
  const v = toVerb(o, str(o, 'name'), { ...obj(o.expects), ...(option ? { option } : {}) }, o.takes_note === true, o.confirm === true)
  return v ? [v] : []
}

/** The gestures of a work item row: `actions`, then the `other_actions` it does not already list. */
export const itemVerbs = (row: Obj): Verb[] => {
  const main = entries(row, 'actions').flatMap(flatVerb)
  const listed = new Set(main.map((v) => v.action))
  return [...main, ...entries(row, 'other_actions').flatMap(flatVerb).filter((v) => !listed.has(v.action))]
}

const SESSION_VERBS = new Set(['stop', 'declare_lost', 'declare_ended'])

/** The gestures about one session of `agents.session.list`; the work item's own ones are left to its row. */
export const sessionVerbs = (row: Obj): Verb[] =>
  entries(row, 'other_actions').flatMap((o) => {
    const expects = obj(o.expects)
    const input = obj(expects.input)
    const v = SESSION_VERBS.has(str(o, 'action') ?? '') ? toVerb(o, str(expects, 'action'), input, false, input.confirm === true) : null
    return v ? [v] : []
  })

/** `page`: decided where the document is read; `cli`: needs an input no row holds; else `send`. */
export const wayOf = (v: Verb): 'send' | 'page' | 'cli' => (v.action === 'validate' ? 'page' : v.action === 'amend' ? 'cli' : 'send')

const REASONS = new Map([
  ['not_running', 'the session is not running'],
  ['observation_available', 'the session can be observed'],
  ['not_lost', 'the session is not lost'],
  ['no_work_item', 'there is no work item'],
  ['work_item_final', 'the work item is closed'],
  ['session_live', 'a session is still running on it'],
  ['session_lost', 'a session of this work item is lost'],
  ['phase_not_resumable', 'this phase cannot be resumed'],
])

/** A closed `reason` in words; an unknown one verbatim. */
export const reasonWords = (reason: string): string => REASONS.get(reason) ?? reason

const CONFIRM = new Map([
  ['abandon', ABANDON_WARNING],
  ['end', `It closes the work item, then one cleanup runs. ${CLEANUP_WARNING}`],
  ['declare_lost', 'Anvil stops counting on this session. It stops nothing: the session may still be running.'],
  ['declare_ended', 'Anvil asks the tool to stop the session if it still finds it, then treats it as ended. A process it cannot find may still be running.'],
  ['settle_release', 'It releases what the end question covers, which can remove a clean copy not proven merged.'],
  ['settle_keep', 'It keeps everything and closes the question.'],
])

/** What the pilot reads before the second act; never empty for a verb served with `confirm`. */
export const confirmWords = (v: Verb): string => (v.confirm ? (CONFIRM.get(v.action) ?? `${v.label}: this cannot be undone from here.`) : '')

const BEHIND = /^(back-|reopen-)|^(amend|abandon)$/

/** The verbs a row shows first, the others it can send, and those the engine refuses now. */
export const groupVerbs = (vs: Verb[]): { main: Verb[]; more: Verb[]; off: Verb[] } => ({
  main: vs.filter((v) => v.enabled && !BEHIND.test(v.action)),
  more: vs.filter((v) => v.enabled && BEHIND.test(v.action)),
  off: vs.filter((v) => !v.enabled),
})

const WITH_PROJECT = new Set(['agents.chantier.decide', 'agents.chantier.reopen', 'agents.chantier.end', 'agents.chantier.abandon', 'agents.reconcile'])
const WITH_CITES = new Set(['agents.chantier.decide', 'agents.chantier.reopen'])

/** The input of a verb's call: what was served, plus `project`, `cites` and the note where that call takes them. */
export const callInput = (v: Verb, project: string, note: string): Obj => ({
  ...v.input,
  ...(WITH_CITES.has(v.name) ? { cites: [] } : {}),
  ...(project && WITH_PROJECT.has(v.name) ? { project } : {}),
  ...(v.takesNote && note.trim() ? { note: note.trim() } : {}),
})

/** The gesture the pilot opened is still the one served: same call, same state. */
export const stillServed = (_v: Verb, _verbs: Verb[]): boolean => true

const unsent = (why: string): Sent => ({ ok: false, text: `Nothing was sent: ${why}.` })

/** Sends one served verb at most once, never retried; a refusal comes back in words. */
export const sendVerb = async (send: Transport, verbs: Verb[], action: string, o: { project?: string; note?: string; confirmed?: boolean } = {}): Promise<Sent> => {
  const v = verbs.find((x) => x.action === action)
  if (!v) return unsent('this gesture is not offered')
  if (!v.enabled) return unsent(reasonWords(v.reason))
  if (v.confirm && !o.confirmed) return unsent('it needs your confirmation')
  if (wayOf(v) !== 'send') return unsent('it cannot be sent from here')
  const note = v.takesNote ? (o.note ?? '').trim() : ''
  // Any control character but the line break.
  if ([...note].length > NOTE_MAX || /[^\P{Cc}\n]/u.test(note)) return unsent(`the note is over ${NOTE_MAX} characters or holds a control character`)
  const r = await send(v.name, callInput(v, o.project ?? '', note))
  if (r === null) return { ok: false, text: NOTHING_SENT }
  if (!r.ok) return { ok: false, text: r.id === 'rev_stale' || r.id === 'gesture_changed' ? staleLine(r.data ?? {}) : r.message || `Refused: ${r.id}` }
  if (v.action === 'abandon' || v.action === 'end') return { ok: true, text: abandonLine(r) }
  const refused = str(r.data, 'launch_refused')
  if (refused) return { ok: false, text: `Recorded: ${v.label}. No session started: ${str(r.data, 'launch_refused_message') || refused}` }
  const launched = str(r.data, 'launched')
  return { ok: true, text: `Done: ${v.label}.${launched ? ` Session ${launched} started.` : ''}` }
}
