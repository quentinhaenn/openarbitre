// What a Needs you entry asks: its nature, the question, what acting and waiting do (ST-226). Pure, from served data only. Tested by needs.test.ts.
import { effectWords, goAgain, prOf as prOfCard, whereWords, type Card } from './card.ts'
import { groupVerbs, wayOf } from './pilotWrites.ts'
import { stateOf, stepWord, waitingStep } from './progress.ts'
import { shownOf, type Session } from './model.ts'
import { bandOf, blockingLine, conditionWords, type Blocking, type Refusal, type View } from './view.ts'
import { asking, askHref, asksDecision, owesSettling, sessionWait, type Wait, type WorkRow } from './work.ts'

export type Nature = 'authorization' | 'pr_review' | 'spec' | 'plan' | 'step' | 'arbitration' | 'intervention' | 'delivery' | 'by_hand'
export const NATURE_WORDS: Record<Nature, string> = {
  authorization: 'Authorization',
  pr_review: 'PR review',
  spec: 'Spec validation',
  plan: 'Plan validation',
  step: 'Step validation',
  arbitration: 'Arbitration',
  intervention: 'Session intervention',
  delivery: 'Uncertain delivery',
  by_hand: 'By hand',
}

/** `act` and `wait` are empty when the engine guarantees nothing; `session` when one session asks, not the work item. */
export type Need = { nature: Nature; question: string; fact: string; act: string; wait: string; session?: string }

const need = (nature: Nature, question: string, act = '', wait = '', fact = ''): Need => ({ nature, question, fact, act, wait })

const who = (s: Session) => (s.orchestrates ? `the orchestrator of ${s.orchestrates}` : `session ${s.id}${s.role ? ` (${s.role})` : ''}`)

const UNSEEN = 'Anvil cannot tell you if it fails or asks something.'

/** What one session asks of the pilot, first question first; empty when it asks nothing. */
export function sessionNeeds(s: Session, wait: Wait = sessionWait(s)): Need[] {
  const w = who(s)
  const ask = (nature: Nature, question: string, act = '', wait = '', fact = ''): Need => ({ ...need(nature, question, act, wait, fact), session: s.id })
  const out: Need[] = []
  const asks = asking(s) && wait.band === 'you' // not a replaced session, nor one Anvil no longer sees
  if (asks) {
    const [act, idle] = ['Answer in its terminal: it goes on with your answer.', 'It does nothing until you answer.']
    out.push(shownOf(s) === 'waiting_permission' ? ask('authorization', `Do you allow what ${w} asks?`, act, idle) : ask('arbitration', `What do you answer ${w}?`, act, idle))
  }
  if (owesSettling(s)) {
    const n = s.unconfirmedReplies!
    out.push(ask('delivery', `Did ${n === 1 ? 'the last message' : `${n} messages`} reach ${w}?`, 'Say it arrived, or send it again: the next messages can then go.', 'It gets no other message.'))
  }
  if (wait.band === 'trouble' && s.lifecycle === 'lost') out.push(ask('intervention', `Is ${w} still running?`, 'Declare it ended once you have checked.', 'It still counts toward the session limit.', wait.cause))
  else if (wait.band === 'trouble') out.push(ask('intervention', `Is ${w} still working?`, 'Check its terminal, then stop it or let it go on.', UNSEEN, wait.cause))
  else if (wait.band === 'you' && out.length === 0) out.push(ask('intervention', `${cap(w)} ended without a verified result. Relaunch it or close it?`, 'Read its terminal first.', 'Nobody works on it.'))
  return out
}

const cap = (t: string) => t.charAt(0).toUpperCase() + t.slice(1)

const SPEC = ['sheet', 'story', 'specs', 'archi']
const CODE = /^(review|code|impl)/

/** The validation of `phase`; `pr`: the pull request the engine serves; `declared`: no engine record moves on the verdict, nothing is promised; `lost`: a lost session forbids to resume. */
export function phaseNeed(phase: string, pr = 0, { declared = false, lost = false } = {}): Need {
  const [act, wait] = declared
    ? ['', ''] // its reasons say it (ST-232 R-6)
    : [`Validate: this step is closed. ${lost ? 'To resume it instead, first declare its lost session ended.' : 'Resume: an agent takes it up again with your note.'}`, 'It stays on this step, no agent works on it.']
  if (SPEC.includes(phase)) return need('spec', `Do you validate the ${stepWord(phase)}?`, act, wait)
  if (phase === 'plan') return need('plan', 'Do you validate the plan?', act, wait)
  if (pr > 0 && CODE.test(phase)) return need('pr_review', `Do you accept pull request #${pr}?`, `${act} Merging still needs your go.`, wait)
  return need('step', phase ? `Do you accept the ${stepWord(phase)} step?` : 'Do you accept this step?', act, wait)
}

/** The conditions the engine raises today, but `waiting_pilot` and `launch_refused`; a later one is said in its own words. */
const CONDITION = new Map<string, Need>(Object.entries({
  merged_outside: need('pr_review', 'The pull request is merged. End the work item?', 'End closes it, then one cleanup runs.', 'The work item stays open.'),
  session_lost: need('intervention', 'Its session is lost. Is it still running?', 'Declare it ended once you have checked: the next agent can start.', 'No agent resumes this work, and the session still counts toward the limit.'),
  no_live_session: need('intervention', 'Its agent ended without a result. Start another one?', 'Resume starts a new agent.', 'Nobody works on it.'),
  observation_unavailable: need('intervention', 'Anvil cannot see its agent. Is it still working?', 'Check its terminal.', UNSEEN),
}))

/** `no_live_session` says why the agent is not working, by the served `hold` (RG-252-9). */
const HOLD = new Map<string, Need>(Object.entries({
  stopped: need('intervention', 'You stopped its agent. Start another one?', 'Resume starts a new agent.', 'Nobody works on it.'),
  quota: need('intervention', 'Its agent reached the limit of its provider. Start another one?', 'Resume starts a new agent: wait for the limit to reset first.', 'Nobody works on it.'),
  runs: need('intervention', 'Its agent ended three times without handing over. Start another one?', 'Resume starts a new agent.', 'Nobody works on it.'),
}))

/** The need of a blocking condition; `no_live_session` takes its words from the served hold. */
const conditionNeed = (condition: string, hold: string | undefined): Need =>
  (condition === 'no_live_session' ? HOLD.get(hold ?? '') : undefined) ?? CONDITION.get(condition) ?? need('intervention', conditionWords(condition).words)

/** Why no agent started decides what the pilot can do about it. */
function refusedNeed(r?: Refusal): Need {
  const story = r?.after ? `story ${r.after}` : 'another story'
  if (r?.cause === 'prerequisite_abandoned') return need('arbitration', `It waits for ${story}, which was abandoned. Drop the dependency, or this work?`, '', 'It cannot start.')
  if (r?.cause === 'prerequisite_not_started') return need('arbitration', `It waits for ${story}, which has not started. Start that one first?`, '', 'It cannot start.')
  if (r?.id === 'escalation_exhausted') return need('arbitration', 'Every tier of agent failed three times. What is the cause?', 'Resume with a higher cap starts a new attempt.', 'Nobody works on it.')
  if (r?.id === 'cycle_cap_reached') return need('arbitration', 'It reached its launch limit. Allow another round?', 'Resume with a higher cap starts a new attempt.', 'Nobody works on it.')
  return need('intervention', 'No agent could start. Try again?', 'Resume tries again.', 'Nobody works on it.')
}

/** Since when, why, and what else holds, on one line. */
const factOf = (b: Blocking, view: View, now: number): string => {
  const l = blockingLine(b, now)
  return [b.condition === 'launch_refused' && view.refusal?.message, l.since && cap(l.since), l.also && `Also: ${l.also}`].filter(Boolean).join(' · ')
}

/** A blocked task's note without the "blocked:" some agents start it with. */
export const unblocked = (note: string): string => note.replace(/^blocked:\s*/i, '')

export const and = (xs: string[]) => (xs.length < 2 ? xs.join('') : `${xs.slice(0, -1).join(', ')} and ${xs.at(-1)}`)

/** What the work item itself asks, as served, else as its story declares; null when it asks nothing. */
function itemNeed(w: WorkRow, now: number): Need | null {
  const { view, story } = w
  if (story && stateOf(story) === 'unreadable') return need('intervention', 'Its record cannot be read. Can you repair it in the repository?')
  const b = view?.blocking
  if (view && b) {
    if (!['you', 'trouble'].includes(bandOf(b)) && !asksDecision(w)) return null
    const n = b.condition === 'waiting_pilot' ? phaseNeed(view.phase ?? '', view.pr, { lost: b.detail.includes('session_lost') }) : b.condition === 'launch_refused' ? refusedNeed(view.refusal) : conditionNeed(b.condition, view.hold)
    return { ...n, fact: factOf(b, view, now) }
  }
  if (!story) return null
  if (asksDecision(w)) return phaseNeed(waitingStep(story), 0, { declared: true })
  const blocked = story.tasks.filter((t) => t.status === 'blocked')
  if (blocked.length === 0) return null
  const why = (t: (typeof blocked)[number]) => unblocked(t.note) || 'No reason declared.'
  const [first, ...more] = blocked
  return more.length === 0
    ? need('intervention', `What unblocks task ${first.id}?`, '', '', why(first))
    : need('intervention', `What unblocks tasks ${and(blocked.map((t) => t.id))}?`, '', '', blocked.map((t) => `${t.id}: ${why(t)}`).join('\n'))
}

/** Every question of a Needs you row, never none: its sessions' first, the work item's own last, above its buttons (R-2). */
export function rowNeeds(w: WorkRow, now: number): Need[] {
  const item = itemNeed(w, now)
  const all = w.sessions.flatMap((v) => sessionNeeds(v.s, v.wait))
  const out = item && w.view?.blocking ? [...all.filter((n) => n.nature !== 'intervention'), item] : [...all, ...(item ? [item] : [])]
  return out.length > 0 ? out : [need('intervention', w.wait.cause)]
}

/** What a request asks. Its state decides: only a waiting one says what a yes does. */
export function cardNeed(c: Card): Need {
  const nature: Nature = c.kind === 'decision' ? 'arbitration' : c.kind === 'by_hand' ? 'by_hand' : c.scope === 'merge' ? 'pr_review' : 'authorization'
  const why = c.status ?? c.why ?? ''
  const fact = c.kind === 'authorize' && c.state === 'waiting' ? [c.title, why].filter(Boolean).join(' · ') : why
  const again = goAgain(c)
  if (c.state === 'stale' && !again) return need(nature, 'This request is out of date. Send it back?', 'Its agent reads that it must ask again.', 'Nothing runs.', fact)
  if (c.state !== 'waiting' && !again) return need(nature, c.title, '', '', fact)
  if (c.kind === 'decision') return need(nature, c.question || c.title, c.options.length > 0 ? `The agent reads your choice: ${c.options.map((o) => o.label).join(' / ')}.` : 'The agent reads your choice.', 'The question stays open.', fact)
  if (c.kind === 'by_hand') return need(nature, c.title, 'Do it, then mark it done.', 'The request stays open.', fact)
  const pr = prOfCard(c)
  const where = whereWords(c.scope, c.targetBranch)
  const question = c.scope === 'merge' && pr ? `Merge pull request #${pr.n}${c.targetBranch ? ` into ${c.targetBranch}` : ''} of ${pr.repo}?` : `Allow ${c.command ? `“${c.command}”` : 'this command'}${where ? ` on ${where}` : ''}?`
  return need(nature, question, effectWords(c.scope, c.targetBranch) ?? 'The agent runs it.', 'Nothing runs.', fact)
}

export const questionNeed = (statement: string): Need => need('arbitration', statement, 'Your answer is kept as a decision.', 'It stays open in Knowledge.')

export const sessionLink = (id: string) => ({ label: `Open session ${id} in Work`, href: '#/agents' })

/** The link that handles an entry when no served gesture does; null when the row's own buttons do (R-4). */
export function handleOf(w: WorkRow, n: Need): { label: string; href: string } | null {
  if (n.nature === 'delivery') return null
  if (n.session) return sessionLink(n.session)
  const { main } = groupVerbs(w.view?.verbs ?? [])
  if (asksDecision(w)) return main.some((v) => wayOf(v) === 'page') ? null : { label: 'Review and decide', href: askHref(w) }
  return main.length > 0 ? null : { label: 'Open in Work', href: askHref(w) }
}
