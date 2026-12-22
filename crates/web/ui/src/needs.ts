// What a Needs you entry asks: its nature, the question, what acting and waiting do (ST-226). Pure, from served data only. Tested by needs.test.ts.
import { effectWords, prOf as prOfCard, whereWords, type Card } from './card.ts'
import { groupVerbs, wayOf } from './pilotWrites.ts'
import { stateOf, stepWord, waitingStep } from './progress.ts'
import type { Session } from './model.ts'
import { bandOf, blockingLine, conditionWords, type Blocking, type View } from './view.ts'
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
  const of = (n: Need): Need => ({ ...n, session: s.id })
  const w = who(s)
  const out: Need[] = []
  if (asking(s)) {
    const permission = wait.cause === 'Asking a permission.'
    out.push(of(need(permission ? 'authorization' : 'arbitration', permission ? `Do you allow what ${w} asks?` : `What do you answer ${w}?`, 'Answer in its terminal: it goes on with your answer.', 'It does nothing until you answer.')))
  }
  if (owesSettling(s)) {
    const n = s.unconfirmedReplies!
    out.push(of(need('delivery', `Did ${n === 1 ? 'the last message' : `${n} messages`} reach ${w}?`, 'Say it arrived, or send it again: the next messages can then go.', 'It gets no other message.')))
  }
  if (out.length > 0) return out
  if (s.lifecycle === 'lost') return [of(need('intervention', `Is ${w} still running?`, 'Declare it ended once you have checked: the next agent can start.', 'No agent resumes this work, and the session still counts toward the limit.', wait.cause))]
  if (wait.band === 'you') return [of(need('intervention', `${cap(w)} ended without a verified result. Relaunch it or close it?`, 'Read its terminal first.', 'Nobody works on it.'))]
  if (wait.band === 'trouble') return [of(need('intervention', `Is ${w} still working?`, 'Check its terminal, then stop it or let it go on.', UNSEEN, wait.cause))]
  return out
}

const cap = (t: string) => t.charAt(0).toUpperCase() + t.slice(1)

const SPEC = ['sheet', 'story', 'specs', 'archi']
const CODE = /^(review|code|impl)/

/** The validation of `phase`; `declared`: no engine record moves on the verdict, a session reads it. */
export function phaseNeed(phase: string, pr = 0, declared = false): Need {
  const [act, wait] = declared
    ? ['Your verdict is recorded for the session that drives this work.', 'It stays on this step.']
    : ['Validate it: the work goes to its next step. Send it back: an agent does it again with your note.', 'It stays on this step, no agent works on it.']
  if (SPEC.includes(phase)) return need('spec', `Do you validate the ${stepWord(phase)}?`, act, wait)
  if (phase === 'plan') return need('plan', 'Do you validate the plan?', act, wait)
  if (pr > 0 && CODE.test(phase)) return need('pr_review', `Do you accept pull request #${pr}?`, `${act} Merging still needs your go.`, wait)
  return need('step', phase ? `Do you accept the ${stepWord(phase)} step?` : 'Do you accept this step?', act, wait)
}

const CONDITION = new Map<string, Need>(Object.entries({
  merged_outside: need('pr_review', 'The pull request is merged. End the work item?', 'End closes it, then cleans its working copies.', 'The work item stays open.'),
  rejection_outstanding: need('pr_review', 'You rejected part of the change. Send it back?', 'An agent corrects it with your note.', 'The merge stays blocked.'),
  rejection_unknown: need('intervention', 'The rejections cannot be read. Is the change still to correct?', '', 'The merge stays blocked.'),
  pr_patch_changed: need('pr_review', 'The pull request changed since you validated it. Do you still accept it?', 'Your new verdict covers the version you read.', 'Your earlier validation does not cover the new version.'),
  session_lost: need('intervention', 'Its session is lost. Is it still running?', 'Declare it ended once you have checked: the next agent can start.', 'No agent resumes this work, and the session still counts toward the limit.'),
  launch_refused: need('intervention', 'No agent could start. Try again?', 'Resume starts a new attempt.', 'Nobody works on it.'),
  no_live_session: need('intervention', 'Its agent ended without a result. Start another one?', 'Resume starts a new agent.', 'Nobody works on it.'),
  observation_unavailable: need('intervention', 'Anvil cannot see its agent. Is it still working?', 'Check its terminal.', UNSEEN),
  delivery_failed: need('delivery', 'A question did not reach its agent. Send it again?'),
  prerequisite_abandoned: need('arbitration', 'It waits for an abandoned story. Drop the dependency, or this work?', '', 'It cannot continue.'),
  prerequisite_not_started: need('arbitration', 'It waits for a story that has not started. Start that story?', '', 'It cannot continue.'),
  law_changed_since_plan: need('plan', 'A law changed after you validated the plan. Does the plan still hold?'),
}))

/** Since when, why, and what else holds, on one line. */
const factOf = (b: Blocking, view: View, now: number): string => {
  const l = blockingLine(b, now)
  return [b.condition === 'launch_refused' && view.refusal, l.since && cap(l.since), l.also && `Also: ${l.also}`].filter(Boolean).join(' · ')
}

/** What the work item itself asks, as served, else as its story declares; null when it asks nothing. */
function itemNeed(w: WorkRow, now: number): Need | null {
  const { view, story } = w
  if (story && stateOf(story) === 'unreadable') return need('intervention', 'Its record cannot be read. Can you repair it in the repository?')
  const b = view?.blocking
  if (view && b) {
    if (!['you', 'trouble'].includes(bandOf(b)) && !asksDecision(w)) return null
    const n = b.condition === 'waiting_pilot' ? phaseNeed(view.phase ?? '', view.pr) : (CONDITION.get(b.condition) ?? need('intervention', conditionWords(b.condition).words))
    return { ...n, fact: factOf(b, view, now) }
  }
  if (!story) return null
  if (asksDecision(w)) return phaseNeed(waitingStep(story), w.pr, true)
  const blocked = story.tasks.find((t) => t.status === 'blocked')
  return blocked ? need('intervention', `What unblocks task ${blocked.id}?`, '', '', blocked.note || 'No reason declared.') : null
}

/** Every question of a Needs you row, the first one first; never empty (R-2). */
export function rowNeeds(w: WorkRow, now: number): Need[] {
  const item = itemNeed(w, now)
  const said = w.sessions.flatMap((v) => (asking(v.s) || owesSettling(v.s) ? sessionNeeds(v.s, v.wait) : []))
  const out = [...said.filter((n) => n.nature !== 'delivery'), ...(item ? [item] : []), ...said.filter((n) => n.nature === 'delivery')]
  if (out.length > 0) return out
  const left = w.sessions.flatMap((v) => sessionNeeds(v.s, v.wait))
  return left.length > 0 ? left : [need('intervention', w.wait.cause)]
}

/** What a request asks. Its state decides: only a waiting one says what a yes does. */
export function cardNeed(c: Card): Need {
  const nature: Nature = c.kind === 'decision' ? 'arbitration' : c.kind === 'by_hand' ? 'by_hand' : c.scope === 'merge' ? 'pr_review' : 'authorization'
  const fact = c.status ?? c.why ?? ''
  if (c.state === 'stale') return need(nature, 'This request is out of date. Send it back?', 'Its agent reads that it must ask again.', 'Nothing runs.', fact)
  if (c.state !== 'waiting') return need(nature, c.title, '', '', fact)
  if (c.kind === 'decision') return need(nature, c.question || c.title, c.options.length > 0 ? `The agent reads your choice: ${c.options.map((o) => o.label).join(' / ')}.` : 'The agent reads your choice.', 'The question stays open.', fact)
  if (c.kind === 'by_hand') return need(nature, c.title, 'Do it, then mark it done: the agent reads that it can go on.', 'The request stays open.', fact)
  const pr = prOfCard(c)
  const where = whereWords(c.scope)
  const question = c.scope === 'merge' && pr ? `Merge pull request #${pr.n} into main of ${pr.repo}?` : `Allow ${c.command ? `“${c.command}”` : 'this command'}${where ? ` on ${where}` : ''}?`
  return need(nature, question, effectWords(c.scope) ?? 'The agent runs it.', 'Nothing runs.', fact)
}

export const questionNeed = (statement: string): Need => need('arbitration', statement, 'Your answer is kept as a decision.', 'It stays open in Knowledge.')

export const SESSION_LINK = { label: 'Open the session in Work', href: '#/agents' }

/** The link that handles an entry when no served gesture does; null when the row's own buttons do (R-4). */
export function handleOf(w: WorkRow, n: Need): { label: string; href: string } | null {
  if (n.nature === 'delivery') return null
  if (n.session) return SESSION_LINK
  const { main } = groupVerbs(w.view?.verbs ?? [])
  if (asksDecision(w)) return main.some((v) => wayOf(v) === 'page') ? null : { label: 'Review and decide', href: askHref(w) }
  return main.length > 0 ? null : { label: 'Open in Work', href: askHref(w) }
}

/** "Authorization 2 · PR review 1", in the order of the natures. */
export const naturesLine = (all: Need[]): string =>
  (Object.keys(NATURE_WORDS) as Nature[]).flatMap((k) => { const n = all.filter((x) => x.nature === k).length; return n > 0 ? [`${NATURE_WORDS[k]} ${n}`] : [] }).join(' · ')
