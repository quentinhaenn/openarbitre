// The served gestures: read, grouped, sent once (ST-210 N-69, N-70; ST-211 WK-23, 24, 61, 65, 66). Run: node --test src/
import assert from 'node:assert/strict'
import { readdirSync, readFileSync } from 'node:fs'
import { test } from 'node:test'
import { UNKNOWN_OUTCOME, type Obj, type Result } from './api.ts'
import { confirmWords, pausedLine, groupVerbs, itemVerbs, reasonWords, sendVerb, sessionVerbs, stillServed, wayOf, type Verb } from './pilotWrites.ts'
import { NOTE_MAX, NOTHING_SENT } from './progress.ts'

const DIR = new URL('../../../cli/tests/golden/chantier_view/', import.meta.url)
const golden = (name: string): Obj => JSON.parse(readFileSync(new URL(`${name}.json`, DIR), 'utf8')).list
const ids = (vs: Verb[]) => vs.map((v) => v.action)
const verb = (o: Partial<Verb> = {}): Verb => ({ action: 'resume', label: 'Resume', name: 'agents.chantier.decide', input: { chantier: 'at-10', rev: 8, option: 'resume' }, enabled: true, reason: '', takesNote: true, confirm: false, ...o })

/** A transport that records its calls. */
const wire = (answer: Result | null = { ok: true, data: {} }) => {
  const calls: [string, Obj][] = []
  return { calls, send: async (name: string, input: Obj) => (calls.push([name, input]), answer) }
}

test('golden 05: every served gesture once, in served order, nothing added', () => {
  const vs = itemVerbs(golden('05_rejection_outstanding'))
  assert.deepEqual(ids(vs), ['validate', 'resume', 'back-sheet', 'back-da', 'back-skeleton', 'reopen-sheet', 'reopen-da', 'reopen-skeleton', 'reopen-code', 'amend', 'delegate', 'abandon', 'stop', 'declare_lost', 'declare_ended', 'reconcile_now'])
  assert.deepEqual(vs[1], verb())
  assert.deepEqual(vs.at(-1), { action: 'reconcile_now', label: 'Reconcile now', name: 'agents.reconcile', input: { chantier: 'at-10' }, enabled: true, reason: '', takesNote: false, confirm: false })
})

test('golden 11: a lost session offers declaring it ended; resume stays listed with its reason', () => {
  const vs = itemVerbs(golden('11_session_lost'))
  assert.deepEqual(vs.find((v) => v.action === 'declare_ended'), { action: 'declare_ended', label: 'Declare s-7 ended', name: 'agents.session.declare-ended', input: { confirm: true, id: 's-7' }, enabled: true, reason: '', takesNote: false, confirm: true })
  const resume = vs.find((v) => v.action === 'resume')!
  assert.deepEqual([resume.enabled, resume.reason], [false, 'session_lost'])
})

test('every golden: enablement is the engine\'s, and every reason has words', () => {
  let off = 0
  for (const f of readdirSync(DIR)) {
    const row = golden(f.replace('.json', ''))
    const served = new Map([...((row.other_actions ?? []) as Obj[]), ...((row.actions ?? []) as Obj[])].map((a) => [a.action, a]))
    const vs = itemVerbs(row)
    assert.equal(vs.length, served.size, f)
    for (const v of vs) {
      assert.equal(v.enabled, served.get(v.action)!.enabled, `${f} ${v.action}`)
      if (!v.enabled) (off++, assert.notEqual(reasonWords(v.reason), v.reason, v.reason))
      if (v.confirm) assert.notEqual(confirmWords(v), '', v.action)
    }
  }
  assert.ok(off > 20)
})

test('a session row nests its call under expects; the work item gestures are left to the item', () => {
  const e = (action: string, to: string, input: Obj, enabled = true, reason = '') => ({ action, label: action, enabled, reason, expects: { action: to, input } })
  const vs = sessionVerbs({ id: 's-1', other_actions: [e('stop', 'agents.session.stop', { id: 's-1' }), e('declare_lost', 'agents.session.declare-lost', { id: 's-1', confirm: true }, false, 'observation_available'), e('declare_ended', 'agents.session.declare-ended', { id: 's-1', confirm: true }, false, 'not_lost'), e('reconcile_now', 'agents.reconcile', { chantier: 'c' }), e('resume', 'agents.chantier.decide', { chantier: 'c', option: 'resume', rev: 2 })] })
  assert.deepEqual(vs, [
    { action: 'stop', label: 'stop', name: 'agents.session.stop', input: { id: 's-1' }, enabled: true, reason: '', takesNote: false, confirm: false },
    { action: 'declare_lost', label: 'declare_lost', name: 'agents.session.declare-lost', input: { id: 's-1', confirm: true }, enabled: false, reason: 'observation_available', takesNote: false, confirm: true },
    { action: 'declare_ended', label: 'declare_ended', name: 'agents.session.declare-ended', input: { id: 's-1', confirm: true }, enabled: false, reason: 'not_lost', takesNote: false, confirm: true },
  ])
})

test('an older server or a malformed entry offers nothing; only a literal true enables', () => {
  assert.deepEqual([itemVerbs({}), sessionVerbs({ id: 's-1' }), itemVerbs({ actions: 'x', other_actions: [3, null, { action: 'stop' }, { label: 'Stop', name: 'n' }] })], [[], [], []])
  assert.equal(itemVerbs({ actions: [{ action: 'resume', label: 'Resume', name: 'agents.chantier.decide', option: 'resume', expects: {}, enabled: 'yes' }] })[0].enabled, false)
})

test('validate is decided where the document is read, amend needs a phase list; the rest is sent', () => {
  assert.deepEqual(['validate', 'amend', 'resume', 'back-plan', 'abandon', 'stop'].map((action) => wayOf(verb({ action }))), ['page', 'cli', 'send', 'send', 'send', 'send'])
})

// CTDD: RG-252-1: delegate is served (golden 05) and groups behind, between amend and abandon
test('grouping: the answer first, sending back, reopening, amending, delegating and abandoning behind, refusals apart', () => {
  const g = groupVerbs(itemVerbs(golden('05_rejection_outstanding')))
  assert.deepEqual(ids(g.main), ['validate', 'resume', 'reconcile_now'])
  assert.deepEqual(ids(g.more), ['back-sheet', 'back-da', 'back-skeleton', 'reopen-sheet', 'reopen-da', 'reopen-skeleton', 'reopen-code', 'amend', 'delegate', 'abandon'])
  assert.deepEqual(ids(g.off), ['stop', 'declare_lost', 'declare_ended'])
})

test('an unknown reason is shown verbatim, never looked up on the prototype', () => {
  assert.deepEqual(['brand_new', 'constructor', '__proto__'].map(reasonWords), ['brand_new', 'constructor', '__proto__'])
})

test('a call is the served input plus what only the page holds', async () => {
  const w = wire()
  const vs = [verb(), verb({ action: 'reopen-plan', name: 'agents.chantier.reopen', input: { chantier: 'at-10', phase: 'plan', rev: 8 }, takesNote: false }), verb({ action: 'reconcile_now', name: 'agents.reconcile', input: { chantier: 'at-10' }, takesNote: false }), verb({ action: 'stop', name: 'agents.session.stop', input: { id: 's-7' }, takesNote: false }), verb({ action: 'settle_keep', name: 'agents.chantier.settle', input: { chantier: 'at-10', answer: 'keep' }, takesNote: false })]
  for (const v of vs) await sendVerb(w.send, vs, v.action, { project: 'atlas', note: v.takesNote ? '  use the old path ' : undefined })
  assert.deepEqual(w.calls, [
    ['agents.chantier.decide', { chantier: 'at-10', rev: 8, option: 'resume', cites: [], project: 'atlas', note: 'use the old path' }],
    ['agents.chantier.reopen', { chantier: 'at-10', phase: 'plan', rev: 8, cites: [], project: 'atlas' }],
    ['agents.reconcile', { chantier: 'at-10', project: 'atlas' }],
    ['agents.session.stop', { id: 's-7' }],
    ['agents.chantier.settle', { chantier: 'at-10', answer: 'keep', project: 'atlas' }],
  ])
})

const HEX = 'ab'.repeat(32)
const approve = (o: Obj = {}) => verb({ action: 'validate', label: 'Approve', takesNote: false, input: { chantier: 'at-10', rev: 8, digest: HEX, option: 'validate', ...o } })
test('a decision carries project, work item and revision, an approval its digest; a missing one is said, never dropped (ST-239 R-7)', async () => {
  const w = wire()
  const said = async (v: Verb, project = 'atlas') => (await sendVerb(w.send, [v], v.action, { project, page: true })).text
  assert.equal(await said(verb(), ''), 'Nothing was sent: the project of this work item is not known.')
  assert.equal(await said(approve(), ''), 'Nothing was sent: the project of this work item is not known.')
  assert.equal(await said(verb({ input: { rev: 8, option: 'resume' } })), 'Nothing was sent: the work item is not named.')
  assert.equal(await said(verb({ input: { chantier: 'at-10', option: 'resume' } })), 'Nothing was sent: the revision of this work item is not known.')
  for (const digest of [undefined, '', 'dg']) assert.equal(await said(approve({ digest })), 'Nothing was sent: what was handed over has no digest.')
  assert.deepEqual(w.calls, [])
})

test('an approval leaves from the page that shows the evidence only, with the cycle it confirms (ST-239 R-9)', async () => {
  const w = wire()
  await sendVerb(w.send, [approve()], 'validate', { project: 'atlas' })
  assert.deepEqual(w.calls, [])
  await sendVerb(w.send, [approve()], 'validate', { project: 'atlas', page: true, extra: { cycle: 'light', size: 'S' } })
  await sendVerb(w.send, [approve()], 'validate', { project: 'atlas', page: true })
  assert.deepEqual(w.calls, [
    ['agents.chantier.decide', { chantier: 'at-10', rev: 8, digest: HEX, option: 'validate', cites: [], project: 'atlas', cycle: 'light', size: 'S' }],
    ['agents.chantier.decide', { chantier: 'at-10', rev: 8, digest: HEX, option: 'validate', cites: [], project: 'atlas' }],
  ])
})

test('nothing is sent for a verb not served, refused by the engine, unconfirmed, or not sendable from a row', async () => {
  const w = wire()
  const vs = [verb({ action: 'off', enabled: false, reason: 'session_lost' }), verb({ action: 'abandon', confirm: true, takesNote: false }), verb({ action: 'validate' }), verb({ action: 'amend' })]
  const said = [await sendVerb(w.send, vs, 'invented'), await sendVerb(w.send, vs, 'off', { confirmed: true }), await sendVerb(w.send, vs, 'abandon'), await sendVerb(w.send, vs, 'validate'), await sendVerb(w.send, vs, 'amend')]
  assert.deepEqual(w.calls, [])
  assert.deepEqual(said.map((s) => s.ok), [false, false, false, false, false])
  for (const s of said) assert.match(s.text, /Nothing was sent/)
  assert.ok(said[1].text.includes(reasonWords('session_lost')))
  await sendVerb(w.send, vs, 'abandon', { confirmed: true, project: 'atlas' })
  assert.equal(w.calls.length, 1)
})

test('a note: 500 characters pass, 501 or a control character do not, a line break does; none where the verb takes none', async () => {
  const w = wire()
  assert.equal((await sendVerb(w.send, [verb()], 'resume', { project: 'atlas', note: '🙂'.repeat(NOTE_MAX) })).ok, true)
  for (const note of ['a'.repeat(501), 'a\u0007b']) assert.equal((await sendVerb(w.send, [verb()], 'resume', { project: 'atlas', note })).ok, false)
  assert.equal(w.calls.length, 1)
  assert.equal((await sendVerb(w.send, [verb()], 'resume', { project: 'atlas', note: 'a\nb' })).ok, true)
  await sendVerb(w.send, [verb({ takesNote: false })], 'resume', { project: 'atlas', note: 'lost' })
  assert.equal('note' in w.calls.at(-1)![1], false)
  await sendVerb(w.send, [verb()], 'resume', { project: 'atlas', note: '  \n ' })
  assert.equal('note' in w.calls.at(-1)![1], false, 'a blank note is no note')
})

test('a refusal is said and never retried', async () => {
  const say = async (r: Result | null) => {
    const w = wire(r)
    const s = await sendVerb(w.send, [verb()], 'resume', { project: 'atlas' })
    assert.equal(w.calls.length, 1)
    assert.equal(s.ok, false)
    return s.text
  }
  assert.equal(await say(null), NOTHING_SENT)
  assert.equal(await say({ ok: false, id: 'unreachable', message: UNKNOWN_OUTCOME }), UNKNOWN_OUTCOME)
  assert.match(await say({ ok: false, id: 'rev_stale', message: 'x', data: { rev: 9, state: { current: 'review' } } } as Result), /moved since you read it \(now at revision 9, phase review\)/)
  assert.equal(await say({ ok: false, id: 'session_lost', message: 'A session of this work item is lost.' } as Result), 'A session of this work item is lost.')
  assert.equal(await say({ ok: false, id: 'odd_id', message: '' } as Result), 'Refused: odd_id')
})

test('done is said, and a launch the engine refused after the decision is not hidden', async () => {
  const said = async (data: Obj, v = verb()) => (await sendVerb(wire({ ok: true, data }).send, [v], v.action, { project: 'atlas', confirmed: true })).text
  assert.equal(await said({}), 'Done: Resume.')
  assert.equal(await said({ launched: 's-12', launch_refused: '' }), 'Done: Resume. Session s-12 started.')
  assert.equal(await said({ launch_refused: 'cycle_cap_reached', launch_refused_message: 'The cap is reached.' }), 'Recorded: Resume. No session started: The cap is reached.')
  assert.match(await said({ end: 'abandoned', released: 2, kept: ['copy /x: unmerged'], unavailable: [] }, verb({ action: 'abandon', label: 'Abandon', name: 'agents.chantier.abandon', confirm: true })), /^Ended as abandoned: 2 resources released, kept: copy \/x: unmerged/)
})

test('reconcile says what started, what was refused and what was left, never a bare Done', async () => {
  const v = verb({ action: 'reconcile_now', label: 'Reconcile now', name: 'agents.reconcile', input: { chantier: 'at-10' }, takesNote: false })
  const said = async (data: Obj) => sendVerb(wire({ ok: true, data }).send, [v], v.action, { project: 'atlas' })
  assert.deepEqual(await said({ launched: [], refused: [], skipped: [], lost: [] }), { ok: true, text: 'Done: Reconcile now. Nothing to start.' })
  assert.deepEqual(await said({ launched: [{ chantier: 'at-10', session: 's-12', attempt: 3 }], refused: [], skipped: [], lost: [] }), { ok: true, text: 'Done: Reconcile now. Session s-12 started.' })
  assert.deepEqual(await said({ launched: [], refused: [{ chantier: 'at-10', attempt: 3, id: 'session_cap', class: 'transient' }], skipped: [], lost: [] }), { ok: false, text: 'Done: Reconcile now. No session started: session_cap.' })
  const left = await said({ launched: [], refused: [], skipped: [{ chantier: 'at-10', why: 'tries_exhausted' }], lost: ['s-9'] })
  assert.equal(left.ok, false)
  assert.match(left.text, /^Done: Reconcile now\. Not started: .*tried too many times.*Session s-9 is lost\.$/)
  for (const why of ['terminal', 'backoff', 'blocked_by_session']) assert.doesNotMatch((await said({ skipped: [{ why }] })).text, new RegExp(why))
})

test('settling and declaring ended report what the engine did, and what it could not see', async () => {
  const said = async (v: Verb, data: Obj) => (await sendVerb(wire({ ok: true, data }).send, [v], v.action, { project: 'atlas', confirmed: true })).text
  const settle = verb({ action: 'settle_release', label: 'Release', name: 'agents.chantier.settle', input: { chantier: 'at-10', answer: 'release' }, takesNote: false, confirm: true })
  assert.equal(await said(settle, { end: 'ended', released: 1, kept: ['copy /x: unmerged'], unavailable: ['docker'] }), 'Ended as ended: 1 resource released, kept: copy /x: unmerged. Not readable: docker.')
  const keep = verb({ ...settle, action: 'settle_keep', label: 'Keep', input: { chantier: 'at-10', answer: 'keep' } })
  assert.equal(await said(keep, { end: 'ended', released: 0, kept: [], unavailable: [] }), 'Done: Keep. Everything is kept and the question is closed.')
  const ended = verb({ action: 'declare_ended', label: 'Declare s-7 ended', name: 'agents.session.declare-ended', input: { id: 's-7', confirm: true }, takesNote: false, confirm: true })
  assert.equal(await said(ended, { found: 'yes', reconcile: 'none' }), 'Done: Declare s-7 ended. Anvil stopped it.')
  assert.equal(await said(ended, { found: 'no', reconcile: 'none' }), 'Done: Declare s-7 ended. The tool no longer lists it.')
  assert.equal(await said(ended, { found: 'unknown', reconcile: 'due' }), 'Done: Declare s-7 ended. The tool could not be read: its process may still be running. The next agent can start: use Reconcile now.')
})

test('ST-240 cleaning up a closed work item asks first, and says it frees nothing on an old merge', async () => {
  const clean = verb({ action: 'clean_up', label: 'Clean up', name: 'agents.chantier.end', input: { chantier: 'at-10', rev: 9 }, takesNote: false, confirm: true })
  assert.equal(confirmWords(clean), 'The work item is already closed. Anvil frees its containers, ended sessions and clean copies. Unless it was abandoned, its merge is read again first. What Anvil keeps, it asks you about.')
  const w = wire({ ok: true, data: { end: 'ended', released: 2, kept: [], unavailable: [] } })
  assert.equal((await sendVerb(w.send, [clean], 'clean_up', { confirmed: true })).text, 'Ended as ended: 2 resources released, nothing kept.')
})

test('a note says where it went, and when no session could receive it', async () => {
  const said = async (sent_to: string, note: string, launched = '') => (await sendVerb(wire({ ok: true, data: { sent_to, launched } }).send, [verb()], 'resume', { project: 'atlas', note })).text
  assert.match(await said('orchestrator', 'x'), /^Done: Resume\. Your note went to the project's orchestrator\.$/)
  assert.match(await said('', 'x'), /no session could receive it/)
  assert.equal(await said('', ''), 'Done: Resume.')
  // The launch message carries the note.
  assert.equal(await said('', 'x', 's-12'), 'Done: Resume. Session s-12 started with your note.')
  assert.equal(await said('submitter', 'x'), 'Done: Resume. Your note went to the session that handed this phase over, because the project has no orchestrator.')
})

test('a lost session still counts: the confirmation says so', () => {
  assert.match(confirmWords(verb({ action: 'declare_lost', confirm: true })), /still counts.*may still be running/i)
})

test('an opened gesture is sent only while the engine still serves the same one', () => {
  const v = verb({ action: 'declare_ended', name: 'agents.session.declare-ended', input: { id: 's-7', confirm: true }, confirm: true })
  assert.equal(stillServed(v, [verb(), { ...v, input: { ...v.input } }]), true)
  for (const now of [[], [{ ...v, input: { id: 's-8', confirm: true } }], [{ ...v, enabled: false, reason: 'not_lost' }], [{ ...v, action: 'other' }]]) assert.equal(stillServed(v, now), false)
  assert.equal(stillServed(verb(), [verb({ input: { chantier: 'at-10', rev: 9, option: 'resume' } })]), false)
})

test('gestures pause while the service is not live, never on the fixture (WK-60)', () => {
  assert.deepEqual([pausedLine('down'), pausedLine('loading'), pausedLine('live'), pausedLine('down', true)], ['The local service is not answering.', 'The local service is not answering.', '', ''])
})
