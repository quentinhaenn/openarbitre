// The served gestures and the one way to send them (ST-210 N-69, docs/contract/ST-217.md "Call recipe"). Pure; the page passes the transport. Tested by pilotWrites.test.ts.
import { list, obj, str, strings, type Obj, type Result } from './api.ts'
import { ABANDON_WARNING, abandonLine, CLEANUP_WARNING, NOTE_MAX, NOTHING_SENT, noteWent, refusalLine } from './progress.ts'

export type Verb = { action: string; label: string; name: string; input: Obj; enabled: boolean; reason: string; takesNote: boolean; confirm: boolean }
export type Sent = { ok: boolean; text: string }
export type Transport = (name: string, input: Obj) => Promise<Result | null>

/** One served entry; null when it names no gesture or no call. */
const toVerb = (o: Obj, name: string | undefined, input: Obj, takesNote: boolean, confirm: boolean): Verb | null => {
  const [action, label] = [str(o, 'action'), str(o, 'label')]
  return action && label && name ? { action, label, name, input, enabled: o.enabled === true, reason: str(o, 'reason') ?? '', takesNote, confirm } : null
}

const flatVerb = (o: Obj): Verb[] => {
  const option = str(o, 'option')
  const v = toVerb(o, str(o, 'name'), { ...obj(o.expects), ...(option ? { option } : {}) }, o.takes_note === true, o.confirm === true)
  return v ? [v] : []
}

/** The gestures of a work item row: `actions`, then the `other_actions` it does not already list. */
export const itemVerbs = (row: Obj): Verb[] => {
  const main = list(row, 'actions').flatMap(flatVerb)
  const listed = new Set(main.map((v) => v.action))
  return [...main, ...list(row, 'other_actions').flatMap(flatVerb).filter((v) => !listed.has(v.action))]
}

const SESSION_VERBS = new Set(['stop', 'declare_lost', 'declare_ended'])

/** The gestures about one session of `agents.session.list`; the work item's own ones are left to its row. */
export const sessionVerbs = (row: Obj): Verb[] =>
  list(row, 'other_actions').flatMap((o) => {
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
  ['cycle_cap_reached', 'the launch cap of this work item is reached'],
  ['repo_not_trusted', 'the tool does not trust this repository yet'],
])

/** A closed `reason` in words; an unknown one verbatim. */
export const reasonWords = (reason: string): string => REASONS.get(reason) ?? reason

const CONFIRM = new Map([
  ['abandon', ABANDON_WARNING],
  ['end', `It closes the work item, then one cleanup runs. ${CLEANUP_WARNING}`],
  ['clean_up', 'The work item is already closed. Anvil frees its containers, ended sessions and clean copies. Unless it was abandoned, its merge is read again first. What Anvil keeps, it asks you about.'],
  ['declare_lost', 'Anvil marks the session lost. It stops nothing: the session still counts toward the session limit and blocks a resume until you declare it ended, and it may still be running.'],
  ['declare_ended', 'Anvil asks the tool to stop the session if it still finds it, then treats it as ended. A process it cannot find may still be running.'],
  ['settle_release', 'It releases what the end question covers, which can remove a clean copy not proven merged.'],
  ['settle_keep', 'It keeps everything and closes the question.'],
])

/** What the pilot reads before the second act; never empty for a verb served with `confirm`. */
export const confirmWords = (v: Verb): string => (v.confirm ? (CONFIRM.get(v.action) ?? `${v.label}: this cannot be undone from here.`) : '')

const BEHIND = /^(back-|reopen-)|^(amend|delegate|undelegate|abandon)$/

/** The verbs a row shows first, the others it can send, and those the engine refuses now. */
export const groupVerbs = (vs: Verb[]): { main: Verb[]; more: Verb[]; off: Verb[] } => ({
  main: vs.filter((v) => v.enabled && !BEHIND.test(v.action)),
  more: vs.filter((v) => v.enabled && BEHIND.test(v.action)),
  off: vs.filter((v) => !v.enabled),
})

const WITH_PROJECT = new Set(['agents.chantier.decide', 'agents.chantier.delegate', 'agents.chantier.reopen', 'agents.chantier.end', 'agents.chantier.abandon', 'agents.chantier.settle', 'agents.reconcile'])
const WITH_CITES = new Set(['agents.chantier.decide', 'agents.chantier.reopen'])

/** The input of a verb's call: what was served, plus `project`, `cites` and the note where that call takes them. */
export const callInput = (v: Verb, project: string, note: string): Obj => ({
  ...v.input,
  ...(WITH_CITES.has(v.name) ? { cites: [] } : {}),
  ...(project && WITH_PROJECT.has(v.name) ? { project } : {}),
  ...(v.takesNote && note.trim() ? { note: note.trim() } : {}),
})

/** The gesture the pilot opened is still the one served: same call, same state. */
export const stillServed = (v: Verb, verbs: Verb[]): boolean => verbs.some((x) => x.enabled && JSON.stringify(x) === JSON.stringify(v))

const unsent = (why: string): Sent => ({ ok: false, text: `Nothing was sent: ${why}.` })

const SKIPPED = new Map([
  ['terminal', 'the last refusal is final'],
  ['tries_exhausted', 'it was tried too many times'],
  ['backoff', 'it waits before the next try'],
  ['blocked_by_session', 'a session already holds this phase'],
  ['legacy_unscoped', 'its record names no project and several exist: it is read-only'],
])

const FOUND = new Map([
  ['yes', 'Anvil stopped it.'],
  ['no', 'The tool no longer lists it.'],
  ['unknown', 'The tool could not be read: its process may still be running.'],
])

/** These answer with what the cleanup did. */
const CLEANS = new Set(['agents.chantier.end', 'agents.chantier.abandon', 'agents.chantier.settle'])

/** The line of an accepted call, by verb name. */
const doneLine = (v: Verb, data: Obj, note: string): Sent => {
  if (v.action === 'settle_keep') return { ok: true, text: `Done: ${v.label}. Everything is kept and the question is closed.` }
  if (CLEANS.has(v.name)) return { ok: true, text: abandonLine({ ok: true, data }) }
  const say = (...more: (string | false | undefined)[]) => [`Done: ${v.label}.`, ...more].filter(Boolean).join(' ')
  if (v.name === 'agents.reconcile') {
    const launched = list(data, 'launched').map((x) => `Session ${str(x, 'session')} started.`)
    const refused = list(data, 'refused').map((x) => reasonWords(str(x, 'id') ?? ''))
    const skipped = list(data, 'skipped').map((x) => SKIPPED.get(str(x, 'why') ?? '') ?? str(x, 'why') ?? '')
    const left = [
      refused.length > 0 && `${launched.length ? 'Not' : 'No session'} started: ${refused.join(', ')}.`,
      skipped.length > 0 && `Not started: ${skipped.join(', ')}.`,
      ...strings(data, 'lost').map((id) => `Session ${id} is lost.`),
    ].filter(Boolean)
    return { ok: left.length === 0, text: say(...launched, ...left, launched.length + left.length === 0 && 'Nothing to start.') }
  }
  if (v.name === 'agents.session.declare-ended') return { ok: true, text: say(FOUND.get(str(data, 'found') ?? ''), str(data, 'reconcile') === 'due' && 'The next agent can start: use Reconcile now.') }
  const refused = str(data, 'launch_refused')
  if (refused) return { ok: false, text: `Recorded: ${v.label}. No session started: ${str(data, 'launch_refused_message') || refused}` }
  const launched = str(data, 'launched')
  const carried = !!note && !!launched && !str(data, 'sent_to') // the launch message holds the note
  return { ok: true, text: say(note && !carried && noteWent(data), launched && `Session ${launched} started${carried ? ' with your note' : ''}.`) }
}

/** What a decision lacks of its identity, `null` when whole (ST-239 R-7). */
const unnamed = (input: Obj): string | null => {
  if (!str(input, 'chantier')) return 'the work item is not named'
  if (!str(input, 'project')) return 'the project of this work item is not known'
  if (!Number.isInteger(input.rev)) return 'the revision of this work item is not known'
  if (input.option === 'validate' && !/^[0-9a-f]{64}$/.test(str(input, 'digest') ?? '')) return 'what was handed over has no digest'
  return null
}

/** Sends one served verb at most once, never retried; a refusal comes back in words. `page`: the evidence was shown, so `validate` may leave. */
export const sendVerb = async (send: Transport, verbs: Verb[], action: string, o: { project?: string; note?: string; confirmed?: boolean; page?: boolean; extra?: Obj } = {}): Promise<Sent> => {
  const v = verbs.find((x) => x.action === action)
  if (!v) return unsent('this gesture is not offered')
  if (!v.enabled) return unsent(reasonWords(v.reason))
  if (v.confirm && !o.confirmed) return unsent('it needs your confirmation')
  if (wayOf(v) !== 'send' && !(wayOf(v) === 'page' && o.page)) return unsent('it cannot be sent from here')
  const note = v.takesNote ? (o.note ?? '').trim() : ''
  // Any control character but the line break.
  if ([...note].length > NOTE_MAX || /[^\P{Cc}\n]/u.test(note)) return unsent(`the note is over ${NOTE_MAX} characters or holds a control character`)
  const input = { ...callInput(v, o.project ?? '', note), ...o.extra }
  const lacks = v.name === 'agents.chantier.decide' ? unnamed(input) : null
  if (lacks) return unsent(lacks)
  const r = await send(v.name, input)
  if (r === null) return { ok: false, text: NOTHING_SENT }
  return r.ok ? doneLine(v, r.data, note) : { ok: false, text: refusalLine(r, `Refused: ${r.id}`) }
}

/** Why every gesture is paused; empty when the service is live (ST-211 WK-60). */
export const pausedLine = (conn: string, fixture = false): string => (fixture || conn === 'live' ? '' : 'The local service is not answering.')
