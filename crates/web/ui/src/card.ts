// A request (gesture) card: a pure function of the `agents.gesture.show` data, and the pilot call it can make.
// Ported from the Leptos `card.rs`; field names are the show contract. Words: wireframe/jargon.md.
import { UNKNOWN_OUTCOME, list, num, str, strings, type Obj, type Result } from './api.ts'
import { PR_SENTENCE } from './prs.ts'

export type Kind = 'authorize' | 'by_hand' | 'decision'
export type State = 'waiting' | 'blocked' | 'authorized' | 'stale' | 'executing' | 'answered' | 'done' | 'sent_back' | 'withdrawn'
export type Action =
  | { t: 'go' }
  | { t: 'withdraw' }
  | { t: 'sendBack' }
  | { t: 'done' }
  | { t: 'defer'; minutes: number }
  | { t: 'choose'; key: string; label: string }
  | { t: 'tick'; index: number; on: boolean }
  | { t: 'subAdd'; text: string }

export type RunState = 'running' | 'done' | 'failed' | 'unknown'
export type Outcome = { result: string; at: number; cause?: string; code?: number }

/** A sub-step of a request (ST-56): ticked by the pilot, read by the session. */
export type Sub = { text: string; done: boolean }

export type Card = {
  id: string
  title: string
  kind: Kind
  state: State
  actions: Action[]
  command?: string
  scope?: string
  copy?: string
  target?: string
  /** The branch and the head a merge go is fixed to (ST-208). */
  targetBranch?: string
  head?: string
  /** Why a merge cannot be authorized: its branch or head is unknown. */
  goLocked?: string
  category?: string
  address?: string
  question?: string
  steps: string[]
  /** The agent's own words on why it asks (ST-60); absent when it gave none. */
  why?: string
  subs: Sub[]
  options: { key: string; label: string }[]
  objects: { kind: string; locator: string }[]
  fingerprint?: string
  critical: boolean
  verified: boolean
  /** The session that deposited it (and may have run it); empty when unknown. */
  session: string
  /** Sentence replacing the actions (blocked, authorized, stale...). */
  status?: string
  staleReason?: string
  staleInstruction?: string
  modifiedAt: number
  /** "Remind me" (ST-58): the request sits below the others until then (ms). */
  deferredUntil?: number
  /** How the last run ended (ST-61); none for a request never run or whose go is newer than the run. */
  run?: RunState
  /** Row line of an unknown outcome: the cause and the time. */
  unknownLine?: string
  /** Version of the main object as displayed (sent back with every pilot call). */
  mainVersion?: string
  /** What a production go must be typed with: the target, else the main object's locator. */
  confirmText?: string
}

const KINDS: Kind[] = ['authorize', 'by_hand', 'decision']
const STATES: State[] = ['waiting', 'authorized', 'stale', 'executing', 'answered', 'done', 'sent_back', 'withdrawn']

/** "14:02 UTC" from milliseconds since the epoch. */
export function clockText(ms: number): string {
  const m = Math.floor(ms / 60000)
  const p = (n: number) => String(n).padStart(2, '0')
  return `${p(Math.floor(m / 60) % 24)}:${p(m % 60)} UTC`
}

const CAUSE: Record<string, string> = {
  lost: 'the executor lost contact',
  timeout: 'the run passed its time limit',
  interrupted: 'you stopped it',
}
/** Plain words for an unknown outcome's cause. */
export const causeWords = (cause?: string) => (cause && CAUSE[cause]) || 'the executor could not tell'

/** Run state of a card (ST-61 RG-1.2): the first matching row wins. */
export function runOf(state: State, outcome: Outcome | undefined, authorizedAt: number | undefined, lost: boolean): RunState | undefined {
  if (state === 'executing') return lost ? 'unknown' : 'running'
  if (state !== 'waiting' && state !== 'authorized' && state !== 'done') return undefined
  if (!outcome) return undefined
  if (state !== 'done' && authorizedAt !== undefined && outcome.at < authorizedAt) return undefined
  if (state === 'done' && outcome.result !== 'success') return undefined
  return outcome.result === 'success' ? 'done' : outcome.result === 'failure' ? 'failed' : outcome.result === 'unknown' ? 'unknown' : undefined
}

/** Stale reasons of a merge a new go answers (ST-208). */
const MOVED = ['target_moved', 'pr_head_moved']
/** A go cleared because the pull request moved: it can be given again from the card. */
export const goAgain = (c: Pick<Card, 'kind' | 'state' | 'staleReason'>) => c.kind === 'authorize' && c.state === 'stale' && MOVED.includes(c.staleReason ?? '')

/** A merge whose go is still to give: the pull requests can be read again before it. */
export const canReread = (c: Pick<Card, 'kind' | 'state' | 'staleReason' | 'scope'>) => c.scope === 'merge' && c.kind === 'authorize' && (c.state === 'waiting' || goAgain(c))

const UNPINNED = 'This pull request is not in the last refresh, so its commit and its target branch are unknown. Refresh the pull requests, then authorize. If it is still missing, it is closed or not in your lists: send the request back.'

/** `null` when the document is not a gesture card. */
export function toCard(d: Obj): Card | null {
  const kind = KINDS.find((k) => k === str(d, 'form'))
  const stored = STATES.find((s) => s === str(d, 'state'))
  const id = str(d, 'id')
  const modifiedAt = num(d, 'modified_at')
  if (!kind || !stored || !id || modifiedAt === undefined) return null
  const state: State = stored === 'waiting' && d.playable !== true ? 'blocked' : stored
  const options = list(d, 'options').flatMap((o) => (str(o, 'key') && str(o, 'label') ? [{ key: str(o, 'key')!, label: str(o, 'label')! }] : []))
  const objects = list(d, 'objects').flatMap((o) => (str(o, 'kind') && str(o, 'locator') ? [{ kind: str(o, 'kind')!, locator: str(o, 'locator')! }] : []))
  const main = list(d, 'objects')[0]
  const mainSeen = main ? str(main, 'seen_version') : undefined
  const target = str(d, 'target') || undefined
  const od = d.outcome as Obj | undefined
  const outcome: Outcome | undefined = od && str(od, 'result') && num(od, 'at') !== undefined ? { result: str(od, 'result')!, at: num(od, 'at')!, cause: str(od, 'cause'), code: num(od, 'code') } : undefined
  const run = runOf(state, outcome, num(d, 'authorized_at'), d.run_lost === true)
  const scope = str(d, 'scope')
  const targetBranch = str(d, 'target_branch') || undefined
  const head = str(d, 'head') || undefined
  const staleReason = str(d, 'stale_reason')
  const again = goAgain({ kind, state, staleReason })
  const goLocked = canReread({ kind, state, staleReason, scope }) && !(targetBranch && head) ? UNPINNED : undefined
  const offered: Action[] =
    state === 'waiting'
      ? kind === 'authorize'
        ? [{ t: 'go' }, { t: 'sendBack' }, { t: 'done' }]
        : kind === 'by_hand'
          ? [{ t: 'done' }, { t: 'sendBack' }]
          : [...options.map((o): Action => ({ t: 'choose', key: o.key, label: o.label })), { t: 'sendBack' }]
      : state === 'authorized'
        ? [{ t: 'withdraw' }, { t: 'sendBack' }]
        : state === 'stale'
          ? again
            ? [{ t: 'go' }, { t: 'sendBack' }]
            : [{ t: 'sendBack' }]
          : []
  const baseActions = goLocked ? offered.filter((a) => a.t !== 'go') : offered
  const actions = run === 'unknown' ? baseActions.filter((a) => a.t !== 'done') : baseActions
  const when = (k: string) => (num(d, k) === undefined ? '' : clockText(num(d, k)!))
  const answer = d.answer as Obj | undefined
  const note = str(d, 'note')
  const status: Record<State, string | undefined> = {
    waiting: undefined,
    blocked: `Blocked by: ${strings(d, 'blockers').map((b) => (b === 'unknown' ? 'unknown (source unreachable)' : b)).join(', ')}`,
    authorized: `Authorized at ${when('authorized_at')}`,
    stale: again
      ? 'The pull request moved after your go, so nothing was merged. Read what it is now, then authorize it again.'
      : `${staleReason === 'origin_changed' ? 'Its work item or project changed' : `Source changed (${staleReason ?? ''})`}: ${str(d, 'stale_instruction') ?? ''}`,
    executing: `Running since ${when('executing_since')}`,
    answered: `Answered: ${answer ? (str(answer, 'label') ?? '') : ''}`,
    done: 'Done',
    sent_back: note ? `Sent back: ${note}` : 'Sent back',
    withdrawn: 'Withdrawn by the agent',
  }
  const at = run === 'unknown' && state === 'executing' ? when('executing_since') : outcome ? clockText(outcome.at) : ''
  const since = at ? ` since ${at}` : ''
  const cause = causeWords(state === 'executing' ? 'lost' : outcome?.cause)
  const runStatus: Record<RunState, string | undefined> = {
    running: undefined,
    done: `Ran successfully at ${at}.`,
    failed: `Run failed ${outcome?.code === undefined ? '(ended by a signal)' : `(exit ${outcome.code})`} at ${at}. ${state === 'authorized' ? 'The go still stands; withdraw it to stop a retry.' : 'The go was used up.'}`,
    unknown: `Outcome unknown${since}: ${cause}. The command may or may not have happened; running it again could repeat it. Check the live state first.${state === 'authorized' ? ' The server refuses a re-run while this go stands: withdraw it, then give a new go to run again.' : ''}`,
  }
  return {
    id,
    title: str(d, 'title') ?? 'Request',
    kind,
    state,
    actions,
    command: str(d, 'command'),
    scope,
    targetBranch,
    head,
    goLocked,
    copy: str(d, 'copy'),
    target,
    category: str(d, 'category'),
    address: str(d, 'address'),
    question: str(d, 'question'),
    steps: strings(d, 'steps'),
    why: str(d, 'why') || undefined,
    subs: list(d, 'subs').flatMap((o) => (str(o, 'text') ? [{ text: str(o, 'text')!, done: o.done === true }] : [])),
    options,
    objects,
    fingerprint: str(d, 'fingerprint'),
    critical: d.critical === true,
    verified: d.verified === true,
    session: str(d, 'session') ?? '',
    status: (run && runStatus[run]) || status[state],
    run,
    unknownLine: run === 'unknown' ? `Outcome unknown, do not retry · ${cause}${at ? ` · since ${at}` : ''}` : undefined,
    staleReason,
    staleInstruction: str(d, 'stale_instruction'),
    modifiedAt,
    deferredUntil: num(d, 'deferred_until'),
    mainVersion: mainSeen && /^\d+$/.test(mainSeen) ? mainSeen : undefined,
    confirmText: target ?? (main ? str(main, 'locator') : undefined),
  }
}

/** Shown instead of a pilot call the card cannot send (no fingerprint to confirm). */
export const noVersionSentence = 'This request has no version to confirm: reload.'

/** The pilot action and its body for `POST /api/pilot/<name>`; the page adds `confirm` and `proof`; null without a fingerprint. */
export function pilotCall(c: Card, a: Action, note = ''): { name: string; body: { input: Obj; seen: { fingerprint: string; version?: string } } } | null {
  if (!c.fingerprint || (a.t === 'go' && c.goLocked)) return null
  const id = c.id
  const [name, input]: [string, Obj] =
    a.t === 'go'
      ? ['agents.gesture.grant', { id, fingerprint: c.fingerprint, ...(c.scope === 'merge' ? { target_branch: c.targetBranch, head: c.head } : {}) }]
      : a.t === 'withdraw'
        ? ['agents.gesture.revoke', { id }]
        : a.t === 'done'
          ? ['agents.gesture.done', { id }]
          : a.t === 'defer'
            ? ['agents.gesture.defer', { id, minutes: a.minutes }]
            : a.t === 'sendBack'
              ? ['agents.gesture.send-back', note ? { id, note } : { id }]
              : a.t === 'tick'
                ? ['agents.gesture.tick', { id, index: a.index, untick: !a.on }]
                : a.t === 'subAdd'
                  ? ['agents.gesture.sub-add', { id, text: a.text }]
                  : ['anvil.item.choose', { id, option: a.key }]
  const seen: { fingerprint: string; version?: string } = { fingerprint: c.fingerprint }
  if (c.mainVersion !== undefined) seen.version = c.mainVersion
  return { name, body: { input, seen } }
}

export const SUBS_MAX = 12
export const SUB_MAX = 200
const OVER: State[] = ['done', 'withdrawn', 'answered', 'sent_back']

/** Sub-steps ticked and in all. */
export const subsCount = (c: Pick<Card, 'subs'>) => ({ done: c.subs.filter((s) => s.done).length, total: c.subs.length })

/** Pinned (frames 10a): has sub-steps, not all ticked, not closed. */
export const isPinned = (c: Pick<Card, 'subs' | 'state'>) => {
  const n = subsCount(c)
  return n.total > 0 && n.done < n.total && !OVER.includes(c.state)
}

/** Sub-steps can be ticked and added while the request is open. */
export const subsOpen = (c: Pick<Card, 'state'>) => !OVER.includes(c.state)

/** The confirmation Close asks while sub-steps are not ticked; `null` when there is nothing to confirm. */
export function closeAsk(c: Pick<Card, 'subs'>): string | null {
  const open = c.subs.length - subsCount(c).done
  return open > 0 ? `${open} sub-step${open === 1 ? '' : 's'} not ticked. Close anyway?` : null
}

/** The last tick does not close the request: it only turns the button into "Complete and close". */
export const closeLabel = (c: Pick<Card, 'subs'>) => (c.subs.length > 0 && closeAsk(c) === null ? 'Complete and close' : 'Close')

/** Deferred means `deferredUntil` is still ahead; the stored time is never cleared when it passes. */
export const isDeferred = (c: Pick<Card, 'deferredUntil'>, now: number) => c.deferredUntil !== undefined && c.deferredUntil > now

/** The cards not deferred first, then the deferred, each group in its given order. */
export const byDeferral = <T extends Pick<Card, 'deferredUntil'>>(cards: T[], now: number): T[] => [
  ...cards.filter((c) => !isDeferred(c, now)),
  ...cards.filter((c) => isDeferred(c, now)),
]

/** "Reminds you at 14:02 UTC" for a deferred card. */
export const deferredLine = (c: Pick<Card, 'deferredUntil'>) => `Reminds you at ${clockText(c.deferredUntil ?? 0)}`

const AFTERNOON_H = 14
const MORNING_H = 9
/** The "Remind me" choices in local time (wireframe jargon.md): an hour; this afternoon, only before noon; tomorrow morning. */
export function deferChoices(now: Date): { label: string; minutes: number }[] {
  const at = (days: number, h: number) => {
    const t = new Date(now)
    t.setDate(t.getDate() + days)
    t.setHours(h, 0, 0, 0)
    return Math.ceil((t.getTime() - now.getTime()) / 60000)
  }
  return [
    { label: 'in 1 hour', minutes: 60 },
    ...(now.getHours() < 12 ? [{ label: 'this afternoon', minutes: at(0, AFTERNOON_H) }] : []),
    { label: 'tomorrow', minutes: at(1, MORNING_H) },
  ]
}

/** What pressing Go needs before the request can be made (a production go is typed). */
export type GoPlan = { t: 'direct' } | { t: 'confirm'; text: string } | { t: 'unnameable' }
export const goPlan = (c: Card): GoPlan =>
  c.scope !== 'production' ? { t: 'direct' } : c.confirmText ? { t: 'confirm', text: c.confirmText } : { t: 'unnameable' }

/** `body` plus the production confirmation and the proof, when there are some. */
export const withExtras = (body: Obj, confirm?: string, proof?: Obj): Obj => ({
  ...body,
  ...(confirm !== undefined ? { confirm } : {}),
  ...(proof ? { proof } : {}),
})

// Plain words (jargon.md): where a scope lands, and its effect.
const WHERE: Record<string, string> = { production: 'the live product', preprod: 'the test environment', draft: 'a draft' }
const EFFECT: Record<string, string> = {
  production: 'Changes the live product that customers use.',
  preprod: 'Test environment only. Customers see nothing.',
  draft: 'A draft: nothing is published or visible to others.',
}
/** A merge names its branch, and stays vague without one. */
export const whereWords = (scope?: string, branch?: string) =>
  scope === 'merge' ? (branch ? `the branch ${branch}` : 'a branch of the repository') : (scope && WHERE[scope]) || undefined
export const effectWords = (scope?: string, branch?: string) =>
  scope === 'merge' ? `Changes ${branch ? `the branch ${branch}` : 'a branch of the repository'}.` : (scope && EFFECT[scope]) || undefined

/** The badge of a row: what kind of request, not a guessed risk. */
export function levelOf(c: Pick<Card, 'kind' | 'scope' | 'critical'>): { label: string; tone: 'critical' | 'live' | 'merge' | 'test' | 'hands' | 'choice' } {
  if (c.critical) return { label: 'Critical · Touch ID', tone: 'critical' }
  if (c.kind === 'by_hand') return { label: 'By hand', tone: 'hands' }
  if (c.kind === 'decision') return { label: 'Your choice', tone: 'choice' }
  if (c.scope === 'production') return { label: 'Live product', tone: 'live' }
  if (c.scope === 'merge') return { label: 'Merge', tone: 'merge' }
  return { label: c.scope === 'preprod' ? 'Test environment' : 'Draft', tone: 'test' }
}

// Refusal ids to plain sentences. The id is never the only text.
const SENTENCE: Record<string, [string, boolean]> = {
  ...PR_SENTENCE,
  presence_required: ['open the Touch ID window first.', false],
  login_gh_missing: ['the server cannot find gh (GitHub CLI). Install it (brew install gh), then run `anvil serve install` again so the service sees your PATH.', false],
  presence_secret: ['this page has no Touch ID session (it was reloaded, or the window was reopened elsewhere); open the window again with Touch ID.', false],
  proof_required: ['this target is critical; confirm with Touch ID.', false],
  proof_invalid: ['the proof was not accepted; try again from http://localhost.', false],
  proof_expired: ['the proof took too long; try again.', false],
  confirmation_required: ['type the name of the production target to confirm.', false],
  production_too_recent: ['this production change is too recent; wait.', true],
  nothing_to_name: ['nothing names this production change, so it cannot be confirmed.', false],
  object_changed: ['the pull request changed since you looked; read it again.', true],
  not_verifiable: ['the pull request cannot be checked now.', true],
  gesture_changed: ['this request or its pull request changed since you saw it; read it again.', true],
  gesture_not_playable: ['this request is blocked.', true],
  gesture_revision_stale: ['the working copy, the work item, the project or the pull request of this request changed.', true],
  merge_not_pinned: ['this merge carries its own command, which Anvil no longer runs. Send it back: its agent asks again with the pull request only.', false],
  gesture_executing: ['this request is running.', false],
  gesture_not_authorizable: ['this request cannot be authorized.', true],
  gesture_note_invalid: ['the note must be one line of 200 characters at most.', false],
  not_enrolled: ['enrol this device first.', false],
  authenticator_limit: ['eight authenticators are enrolled; remove one.', false],
  last_authenticator: ['the last authenticator cannot be removed.', false],
  lock_unreadable: ['the screen lock cannot be read on this machine.', false],
  settings_invalid: ['that setting is not valid.', true],
  orchestrator_exists: ['this project already has an orchestrator.', false],
  orchestrator_unknown: ['this project has no orchestrator.', false],
  launcher_cannot_push: ['this launcher cannot deliver messages to a session.', false],
  storage_unavailable: ['the store could not be read.', true],
}

/** The page's own ids: their message is said as it is (ST-214 RG-04). */
const OWN = new Set(['touch_id', 'enrol', 'unexpected'])

export function sentence(id: string, message: string): string {
  if (id === 'unreachable') return UNKNOWN_OUTCOME
  if (OWN.has(id)) return message
  if (id === 'pr_merge_unconfirmed') return SENTENCE[id][0].replace(/^./, (c) => c.toUpperCase())
  const s = SENTENCE[id]
  if (!s) return `Refused: ${message}`
  return s[1] && message ? `Refused: ${s[0]} ${message}` : `Refused: ${s[0]}`
}

/** How long a status line stays, in ms: longer when it says a doubt (ST-214 RG-08). */
export const lineMs = (text: string): number => (/\bmay (have|be|or)\b|not confirmed/.test(text) ? 20_000 : 6_000)

/** Empties a field once its text was accepted; what was typed meanwhile stays (ST-214 RG-12). */
export const clearIf = (was: string) => (now: string): string => (now === was ? '' : now)

/** The line shown after a pilot request. */
export const outcomeLine = (r: Result): { ok: boolean; text: string } =>
  r.ok ? { ok: true, text: r.data.changed === false ? 'Already answered.' : 'Done.' } : { ok: false, text: sentence(r.id, r.message) }

/** The last folder of a path ("/a/b/" gives "b"). */
export const folder = (p?: string) => p?.replace(/\/+$/, '').split('/').pop() || undefined

/** What a row offers: Review opens the panel; only a plain authorize outside production, merge and critical targets goes from the row. */
export const rowVerb = (c: Pick<Card, 'kind' | 'state' | 'scope' | 'critical' | 'run' | 'staleReason'>) =>
  c.run === 'unknown' ? 'Check live state' : c.state === 'stale' && !goAgain(c) ? 'Re-check' : c.kind !== 'authorize' ? 'Open' : c.critical || c.scope === 'production' || c.scope === 'merge' || c.state !== 'waiting' ? 'Review' : 'Authorize'

/** `owner/repo#N` of the main review object, as a pull request; anything else gives null (no link built from odd text). */
export const prOf = (c: Pick<Card, 'objects'>) => {
  const o = c.objects.find((x) => x.kind === 'code_review')
  const m = o && /^([\w.-]+\/[\w.-]+)#(\d+)$/.exec(o.locator)
  return m ? { repo: m[1], n: m[2] } : null
}
/** Frame 07a "Dismiss": the closest existing action is send-back (the request leaves the pilot's list, the agent reads this note). */
export const DISMISS_NOTE = 'Dismissed by the pilot: it is out of date.'

/** What "Check live state" tells the pilot (ST-61 RG-3.1). */
export const LIVE_SAID = 'Checked: runs settled, sources re-read. This cannot look inside a deploy target.'

/** Settle lost runs, then re-read the sources when offered; the first answer that is not ok is the result. Never a pilot call. */
export async function liveCheck(call: (action: string) => Promise<Result>, offered: (action: string) => boolean): Promise<Result> {
  const r = await call('agents.exec.recover')
  if (!r.ok) return r
  if (offered('anvil.source.refresh')) {
    const read = await call('anvil.source.refresh')
    if (!read.ok) return read
  }
  return r
}
