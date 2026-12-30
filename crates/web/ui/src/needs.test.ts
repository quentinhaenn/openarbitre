// The nature, question and consequences of each Needs you entry (ST-226). Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { toCard } from './card.ts'
import type { Session } from './model.ts'
import { cardNeed, handleOf, phaseNeed, questionNeed, rowNeeds, sessionNeeds } from './needs.ts'
import { toView } from './view.ts'
import { buildRows, looseAsks, needsRows, sessionWait } from './work.ts'
import { workFixture } from './workFixture.ts'

const NOW = Date.parse('2026-12-22T12:00:00Z')
const fx = workFixture(NOW)
const base: Session = { ...fx.sessions[1], id: 's-1', role: 'coder', orchestrates: '', chantier: '' }
const rowsOf = (views = fx.views, sessions = fx.sessions, stories = fx.stories) => buildRows(sessions, stories, NOW, 0, views)
const row = (k: string, rows = rowsOf()) => rows.find((r) => r.key === k)!
const natures = (k: string) => rowNeeds(row(k), NOW).map((n) => n.nature)
const served = (condition: string, o: object = {}, blocking: object = {}) => {
  const view = toView({ chantier: 'st-1', project: 'p', blocking: { condition, owner: 'pilot', detail: [], ...blocking }, ...o })!
  return rowNeeds(buildRows([], [], NOW, 0, [view])[0], NOW)
}

test('each kind of entry of the fixture has its nature', () => {
  assert.deepEqual(Object.fromEntries(needsRows(rowsOf()).map((r) => [r.key, natures(r.key)])), {
    'fx-2': ['authorization', 'delivery', 'spec'],
    'fx-3': ['intervention'],
    'fx-5': ['intervention'],
    'fx-6': ['spec'],
    'fx-7': ['plan'],
    'fx-8': ['pr_review'],
    'fx-9': ['spec'],
    'fx-10': ['intervention'],
    'fx-11': ['intervention'],
    'fx-12': ['intervention'],
  })
  assert.deepEqual(looseAsks(fx.sessions).map((s) => sessionNeeds(s)[0].nature), ['arbitration'])
  assert.deepEqual(fx.cards.map((c) => cardNeed(c).nature), ['authorization', 'pr_review', 'arbitration', 'by_hand'])
  assert.equal(questionNeed('x').nature, 'arbitration')
})

test('the phase to validate decides between spec, plan, pull request and step', () => {
  const of = (phase: string, pr?: number) => [phaseNeed(phase, pr).nature, phaseNeed(phase, pr).question]
  assert.deepEqual(of('sheet'), ['spec', 'Do you validate the sheet?'])
  assert.deepEqual(of('archi'), ['spec', 'Do you validate the architecture?'])
  assert.deepEqual(of('plan', 12), ['plan', 'Do you validate the plan?'])
  assert.deepEqual(of('review', 12), ['pr_review', 'Do you accept pull request #12?'])
  assert.deepEqual(of('review'), ['step', 'Do you accept the review step?'])
  assert.deepEqual(of('da', 12), ['step', 'Do you accept the challenge step?'])
  assert.deepEqual(of(''), ['step', 'Do you accept this step?'])
})

test('a validation closes the step and promises no other; accepting a pull request does not merge it', () => {
  assert.equal(phaseNeed('sheet').act, 'Validate: this step is closed. Resume: an agent takes it up again with your note.')
  assert.equal(phaseNeed('review', 12).act, 'Validate: this step is closed. Resume: an agent takes it up again with your note. Merging still needs your go.')
})

test('the phase and the pull request come from the served row', () => {
  assert.equal(served('waiting_pilot', { current: 'sheet' })[0].nature, 'spec')
  assert.equal(served('waiting_pilot', { current: 'review', pr: 7 })[0].question, 'Do you accept pull request #7?')
})

test('a decision behind another condition keeps the leading one and says the other', () => {
  const [n, ...rest] = served('merged_outside', { current: 'review', pr: 7 }, { detail: ['waiting_pilot'] })
  assert.deepEqual([n.nature, n.question, n.wait, n.fact, rest.length], ['pr_review', 'The pull request is merged. End the work item?', 'The work item stays open.', 'Also: Waiting for your decision', 0])
})

test('the conditions the engine raises have their own question', () => {
  const of = (c: string) => [served(c)[0].nature, served(c)[0].question, served(c)[0].act]
  assert.deepEqual(of('session_lost'), ['intervention', 'Its session is lost. Is it still running?', 'Declare it ended once you have checked: the next agent can start.'])
  assert.deepEqual(of('no_live_session'), ['intervention', 'Its agent ended without a result. Start another one?', 'Resume starts a new agent.'])
  assert.deepEqual(of('observation_unavailable'), ['intervention', 'Anvil cannot see its agent. Is it still working?', 'Check its terminal.'])
})

// CTDD: RG-252-9
test('a served hold asks no_live_session in its own words', () => {
  const of = (hold?: string) => {
    const n = served('no_live_session', hold === undefined ? {} : { hold })[0]
    return [n.nature, n.question, n.act]
  }
  assert.deepEqual(of('stopped'), ['intervention', 'You stopped its agent. Start another one?', 'Resume starts a new agent.'])
  assert.deepEqual(of('quota'), ['intervention', 'Its agent reached the limit of its provider. Start another one?', 'Resume starts a new agent: wait for the limit to reset first.'])
  assert.deepEqual(of('runs'), ['intervention', 'Its agent ended three times without handing over. Start another one?', 'Resume starts a new agent.'])
  assert.deepEqual(of(), ['intervention', 'Its agent ended without a result. Start another one?', 'Resume starts a new agent.'])
})

test('why a launch was refused decides the question', () => {
  const of = (launch_refused: object) => served('launch_refused', { launch_refused })[0]
  const plain = of({ id: 'copy_missing', message: 'no copy' })
  assert.deepEqual([plain.nature, plain.question, plain.fact], ['intervention', 'No agent could start. Try again?', 'no copy'])
  const gone = of({ id: 'story_blocked', message: 'm', cause: 'prerequisite_abandoned', after: 'st-3' })
  assert.deepEqual([gone.nature, gone.question, gone.act], ['arbitration', 'It waits for story st-3, which was abandoned. Drop the dependency, or this work?', ''])
  assert.equal(of({ id: 'story_blocked', cause: 'prerequisite_not_started', after: 'st-3' }).question, 'It waits for story st-3, which has not started. Start that one first?')
  assert.equal(of({ id: 'cycle_cap_reached' }).question, 'It reached its launch limit. Allow another round?')
  assert.deepEqual([of({ id: 'escalation_exhausted' }).nature, of({ id: 'escalation_exhausted' }).question], ['arbitration', 'Every tier of agent failed three times. What is the cause?'])
  assert.equal(of({ id: 'cycle_cap_reached' }).act, 'Resume with a higher cap starts a new attempt.')
})

test('an unknown condition is said verbatim and promises nothing', () => {
  assert.deepEqual(served('brand_new'), [{ nature: 'intervention', question: 'brand_new', fact: '', act: '', wait: '' }])
})

test('a story that waits on its specs asks for the specs, not the plan', () => {
  const story = { ...fx.stories[0], steps: [{ name: 'specs', state: 'to_validate', reason: '' }] }
  const r = row('fx-1', rowsOf([], [], [story]))
  assert.equal(r.wait.cause, 'Waiting for your review: specs.')
  assert.deepEqual([rowNeeds(r, NOW)[0].question, rowNeeds(r, NOW)[0].act, rowNeeds(r, NOW)[0].wait], ['Do you validate the specs?', '', '']) // ST-232 R-6: its reasons say it
})

test('a lost session forbids to resume the step it stopped on', () => {
  const [n] = served('waiting_pilot', { current: 'sheet' }, { detail: ['session_lost'] })
  assert.equal(n.act, 'Validate: this step is closed. To resume it instead, first declare its lost session ended.')
})

test('a blocked task no engine view covers does not hide a lost session', () => {
  const story = { ...fx.stories[0], tasks: [{ ...fx.stories[0].tasks[0], id: 'T-9', status: 'blocked', note: 'no key' }] }
  const got = rowNeeds(row('fx-1', rowsOf([], [{ ...base, chantier: 'FX-1', lifecycle: 'lost' }], [story])), NOW)
  assert.deepEqual(got.map((n) => n.question), ['Is session s-1 (coder) still running?', 'What unblocks task T-9?'])
})

test('a permission request never hides the validation its declared story waits for', () => {
  const story = { ...fx.stories[0], tasks: [], steps: [{ name: 'specs', state: 'to_validate', reason: '' }] }
  const r = row('fx-1', rowsOf([], [{ ...base, chantier: 'FX-1', shown: 'waiting_permission' }], [story]))
  assert.deepEqual(rowNeeds(r, NOW).map((n) => n.nature), ['authorization', 'spec'])
})

test('a pull request number planned in a task is not a pull request to accept', () => {
  const story = { ...fx.stories[3], tasks: [{ ...fx.stories[3].tasks[0], pr: 2 }], steps: [{ name: 'review', state: 'to_validate', reason: '' }] }
  assert.equal(rowNeeds(row('fx-4', rowsOf([], [], [story])), NOW)[0].question, 'Do you accept the review step?')
})

test('a replaced session, or one Anvil no longer sees, is not one that asks', () => {
  const asks = { ...base, shown: 'waiting_permission', attempt: 1, lifecycle: 'running' }
  assert.deepEqual(sessionNeeds(asks, sessionWait(asks, { attempt: 2 })), [])
  assert.deepEqual(sessionNeeds({ ...asks, observation: 'unavailable' }).map((n) => n.nature), ['intervention'])
})

test('a session asks for a permission, an answer, or a word on its messages', () => {
  const of = (o: Partial<Session>) => sessionNeeds({ ...base, ...o }).map((n) => [n.nature, n.question, n.session])
  assert.deepEqual(of({ shown: 'waiting_permission' }), [['authorization', 'Do you allow what session s-1 (coder) asks?', 's-1']])
  assert.deepEqual(of({ shown: 'waiting_answer', orchestrates: 'anvil' }), [['arbitration', 'What do you answer the orchestrator of anvil?', 's-1']])
  assert.deepEqual(of({ unconfirmedReplies: 2 }), [['delivery', 'Did 2 messages reach session s-1 (coder)?', 's-1']])
  assert.deepEqual(of({ shown: 'waiting_permission', unconfirmedReplies: 1 }).map((x) => x[0]), ['authorization', 'delivery'])
  assert.deepEqual(of({}), [])
})

test('a lost session asks to be checked before it is declared ended', () => {
  const [n] = sessionNeeds({ ...base, lifecycle: 'lost' })
  assert.deepEqual([n.nature, n.question, n.act], ['intervention', 'Is session s-1 (coder) still running?', 'Declare it ended once you have checked.'])
  assert.deepEqual(sessionNeeds({ ...base, lifecycle: 'lost', unconfirmedReplies: 1 }).map((x) => x.nature), ['delivery', 'intervention'])
})

const card = (o: object) => toCard({ id: 'g-1', title: 'T', form: 'authorize', state: 'waiting', playable: true, modified_at: 1, objects: [], ...o })!

test('a request asks its own question and says what a yes changes', () => {
  const pr = { scope: 'merge', objects: [{ kind: 'code_review', locator: 'acme/app#12' }] }
  const merge = cardNeed(card({ ...pr, target_branch: 'release', head: 'abc1234def' }))
  assert.deepEqual([merge.question, merge.act, merge.wait], ['Merge pull request #12 into release of acme/app?', 'Changes the branch release.', 'Nothing runs.'])
  assert.equal(cardNeed(card(pr)).question, 'Merge pull request #12 of acme/app?', 'no branch is guessed')
  const moved = cardNeed(card({ ...pr, target_branch: 'release', head: 'abc1234def', state: 'stale', stale_reason: 'target_moved' }))
  assert.equal(moved.question, 'Merge pull request #12 into release of acme/app?')
  assert.equal(cardNeed(card({ scope: 'preprod', command: 'make up' })).question, 'Allow “make up” on the test environment?')
  assert.equal(cardNeed(card({ command: 'make up', why: 'It is late' })).fact, 'T · It is late')
  const pick = cardNeed(card({ form: 'decision', question: 'Which name?', options: [{ key: 'a', label: 'Ann' }, { key: 'b', label: 'Bea' }] }))
  assert.deepEqual([pick.question, pick.act], ['Which name?', 'The agent reads your choice: Ann / Bea.'])
})

test('a request that no longer waits promises nothing', () => {
  const done = cardNeed(card({ state: 'authorized', authorized_at: 0 }))
  assert.deepEqual([done.question, done.act, done.wait, done.fact], ['T', '', '', 'Authorized at 00:00 UTC'])
  assert.equal(cardNeed(card({ state: 'stale' })).question, 'This request is out of date. Send it back?')
})

test('an entry carries a link only when no button of its row handles it', () => {
  const handle = (k: string, i = 0) => handleOf(row(k), rowNeeds(row(k), NOW)[i])
  assert.deepEqual(handle('fx-2'), { label: 'Open session fx-perm in Work', href: '#/agents' })
  assert.equal(handle('fx-2', 1), null)
  assert.equal(handle('fx-2', 2), null) // Validate is served: "Review and decide" stands in the buttons
  assert.deepEqual(handle('fx-7'), { label: 'Review and decide', href: '#/roadmap?g=FX-7' })
})

test('several blocked tasks of a story are one question that lists each with its note', () => {
  const tasks = (ids: string[]) => ids.map((id, i) => ({ id, status: 'blocked', note: i ? '' : 'blocked: needs a key', at: '', pr: 0 }))
  const of = (ids: string[]) => rowNeeds(row('fx-10', rowsOf([], [], [{ ...fx.stories[9], tasks: tasks(ids) }])), NOW).map((n) => [n.nature, n.question, n.fact])
  assert.deepEqual(of(['T-8']), [['intervention', 'What unblocks task T-8?', 'needs a key']])
  assert.deepEqual(of(['T-8', 'T-9']), [['intervention', 'What unblocks tasks T-8 and T-9?', 'T-8: needs a key\nT-9: No reason declared.']])
})
