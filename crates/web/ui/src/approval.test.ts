// Approving a phase on evidence that was shown (ST-239). Run: node --test src/
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import type { Obj } from './api.ts'
import { approveLock, checkedLines, citedRules, docKind, hunks, lineDiff, matching, stillShown, toChanges, toWaiting } from './approval.ts'
import type { Story } from './progress.ts'

const HEX = 'ab'.repeat(32)
const verb = (action: string, option: string, expects: Obj, takes_note = false) => ({ action, label: action, name: 'agents.chantier.decide', option, enabled: true, reason: '', takes_note, confirm: false, expects })
const entry = (kind: string, phase: string, head = '', warnings: string[] = []) => ({ at: 1, kind, phase, by: 's-1', note: '', base: head && `not-${head}`, head, warnings })
const approved = (phase: string) => ({ ...entry('validated', phase), by: 'pilot' })
const starts = (id: string) => (id === 's-1' ? 'z0' : '')
const show = (o: Obj = {}): Obj => ({
  chantier: 'st-9', project: 'p', current: 'code', end: '', rev: 9, digest: HEX, review: '',
  phases: [{ name: 'sheet', state: 'validated' }, { name: 'skeleton', state: 'validated' }, { name: 'code', state: 'to_validate' }, { name: 'review', state: 'closed' }],
  history: [entry('created', ''), entry('submitted', 'sheet', 'a1'), approved('sheet'), entry('submitted', 'skeleton', 'b1'), entry('submitted', 'skeleton', 'b2'), approved('skeleton'), entry('submitted', 'code', 'c1'), entry('submitted', 'code', 'c2', ['rule x.rs:0'])],
  actions: [verb('validate', 'validate', { chantier: 'st-9', rev: 9, digest: HEX }), verb('resume', 'resume', { chantier: 'st-9', rev: 9 }, true)],
  other_actions: [], ...o,
})

test('the waiting phase is read whatever its name, with its last hand-over and the commit last approved', () => {
  const w = toWaiting(show(), starts)!
  assert.deepEqual([w.chantier, w.project, w.phase, w.rev, w.digest, w.base, w.head, w.warnings], ['st-9', 'p', 'code', 9, HEX, 'b2', 'c2', ['rule x.rs:0']])
  assert.equal(w.approve!.input.option, 'validate')
  assert.equal(w.changes!.input.option, 'resume')
})

test('nothing waits when the phase runs, when the work item ended, or when no phase is current', () => {
  const phases = [{ name: 'code', state: 'in_progress' }]
  assert.deepEqual([toWaiting(show({ phases })), toWaiting(show({ end: 'abandoned' })), toWaiting(show({ current: '' })), toWaiting({})], [null, null, null, null])
})

test('a gesture the engine does not offer is not invented', () => {
  const w = toWaiting(show({ actions: [] }))!
  assert.deepEqual([w.approve, w.changes], [null, null])
})

const LINE = ['sheet', 'da', 'skeleton', 'code']
/** `current` waits after `history`. */
const waits = (current: string, history: Obj[], of = starts) => toWaiting(show({ current, phases: LINE.map((name) => ({ name, state: name === current ? 'to_validate' : 'closed' })), history }), of)!

test('what was refused is still shown after the work went back to an earlier phase', () => {
  const past = [entry('submitted', 'sheet', 'a1'), approved('sheet'), entry('submitted', 'da', 'a1'), approved('da'), entry('submitted', 'skeleton', 'b1'), approved('skeleton'), entry('submitted', 'code', 'c1'), { ...entry('resumed', 'da'), by: 'pilot' }, entry('submitted', 'da', 'c1')]
  assert.deepEqual([waits('da', past).base, waits('da', past).head], ['b1', 'c1'], 'the refused code is in what the devil\'s advocate hands over')
  assert.equal(waits('skeleton', [...past, approved('da'), entry('submitted', 'skeleton', 'b3')]).base, 'c1')
})

test('a phase that needed no approval is not a commit the pilot approved', () => {
  const past = [entry('submitted', 'sheet', 'a1'), approved('sheet'), entry('submitted', 'skeleton', 'b1'), entry('validated', 'skeleton'), entry('submitted', 'code', 'c1')]
  assert.equal(waits('code', past).base, 'a1')
})

test('a commit the pilot approved stays the base when its phase is reopened: it was seen', () => {
  const past = [entry('submitted', 'sheet', 'a1'), approved('sheet'), entry('submitted', 'skeleton', 'b1'), approved('skeleton'), { ...entry('reopened', 'skeleton'), by: 'pilot' }, entry('submitted', 'skeleton', 'b3')]
  assert.deepEqual([waits('skeleton', past).base, waits('skeleton', past).head], ['b1', 'b3'])
})

test('an approved hand-over without a commit is passed over, never taken as a base', () => {
  const past = [entry('submitted', 'sheet', 'a1'), approved('sheet'), entry('submitted', 'da'), approved('da'), entry('submitted', 'skeleton', 'b1')]
  assert.equal(waits('skeleton', past).base, 'a1')
})

test('before any approval the base is where the first session started, and nothing else stands for it', () => {
  const past = [entry('submitted', 'sheet', 'a1'), { ...entry('submitted', 'sheet', 'a2'), by: 's-2' }]
  assert.deepEqual([waits('sheet', past).base, waits('sheet', past).head], ['z0', 'a2'])
  assert.equal(waits('sheet', past, () => '').base, '')
  assert.deepEqual([waits('sheet', [entry('submitted', 'sheet')]).head], [''])
})

test('three phases hand over a document, the others a change', () => {
  assert.deepEqual(['sheet', 'da', 'review', 'skeleton', 'code', 'impl', 'constructor'].map(docKind), ['sheet', 'da', 'review', null, null, null, null])
})

test('approve waits for every part, and says the first reason', () => {
  const p = (state: 'reading' | 'missing' | 'folded' | 'shown', title = 'the sheet', why = '') => ({ title, state, why })
  assert.equal(approveLock([p('shown'), p('shown', 'the change')]), null)
  assert.equal(approveLock([p('shown'), p('folded', 'the change')]), 'Approve waits: open the change first.')
  assert.equal(approveLock([p('reading')]), 'Approve waits: reading the sheet.')
  assert.equal(approveLock([p('folded'), p('missing', 'the change', 'the commit cannot be read')]), 'Approve is locked: the commit cannot be read. You can request changes.')
  assert.equal(approveLock([]), 'Approve is locked: nothing was handed over to read. You can request changes.')
})

test('the document approved is the one shown: another text or an unreadable one stops the send', () => {
  const docs = (text: string): Obj => ({ docs: [{ name: 'sheet', text, n: 1, at: '' }] })
  assert.equal(stillShown('sheet', 'one', { ok: true, data: docs('one') }), null)
  assert.equal(stillShown('sheet', 'one', { ok: true, data: docs('two') }), 'the document changed since you read it: read it again')
  assert.equal(stillShown('da', 'one', { ok: true, data: docs('one') }), 'the document changed since you read it: read it again')
  assert.equal(stillShown('sheet', 'one', { ok: false, id: 'x', message: 'busy' }), 'the document could not be read again: busy')
})

const SHEET = '# ST-9\n**RG-9-1 x**\n**T-1 t**\n- Rules: RG-9-1, `REF-2`\n- Files: crates/a/src/x.rs, `crates/a/tests/y.rs`\n- Reuse: z\n**T-2 u**\n- Rules:\n- Files: crates/a/src/x.rs\n'
test('the rules of the tasks are read from the sheet, once each', () => {
  assert.deepEqual(citedRules(SHEET), ['RG-9-1', 'REF-2'])
  assert.deepEqual(citedRules('- Rules:\n'), [])
})

const [BASE, HEAD] = ['1'.repeat(40), '2'.repeat(40)]
const answer = (o: Obj = {}): Obj => ({ rev: HEAD, since: BASE, files: ['a'], changes: [{ path: 'a', kind: 'modified', file: true }], ...o })
test('the list of changes keeps every kind, with the old path of a rename', () => {
  const changes = [{ path: 'a', kind: 'added', file: true }, { path: 'aa', kind: 'modified', file: true, mode_changed: true }, { path: 'b', kind: 'modified', file: false }, { path: 'c', kind: 'deleted', file: true }, { path: 'd', kind: 'renamed', old_path: 'e', file: true }]
  assert.deepEqual(toChanges(answer({ changes }), BASE, HEAD), changes)
  assert.deepEqual(toChanges(answer({ changes: [] }), BASE, HEAD), [])
})

test('a list for other commits, or one that cannot be read whole, is no list', () => {
  const row = { path: 'a', kind: 'modified', file: true }
  for (const o of [{ rev: BASE }, { since: HEAD }, { since: undefined }, { changes: undefined }, { changes: [row, 7] }, { changes: [row, { ...row, kind: 'moved' }] }, { changes: [{ ...row, path: '' }] }, { changes: [{ ...row, kind: 'renamed' }] }, { changes: [{ path: 'a', kind: 'modified' }] }])
    assert.equal(toChanges(answer(o), BASE, HEAD), null, JSON.stringify(o))
})

test('a line diff keeps what is common and numbers both sides', () => {
  assert.deepEqual(lineDiff('a\nb\nc\n', 'a\nB\nc\nd\n'), [
    { t: ' ', text: 'a', a: 1, b: 1 }, { t: '-', text: 'b', a: 2 }, { t: '+', text: 'B', b: 2 }, { t: ' ', text: 'c', a: 3, b: 3 }, { t: '+', text: 'd', b: 4 },
  ])
  assert.deepEqual(lineDiff('', 'x\n'), [{ t: '+', text: 'x', b: 1 }])
  assert.deepEqual(lineDiff('x', 'x'), [{ t: ' ', text: 'x', a: 1, b: 1 }])
})

test('hunks keep the changed lines with their context and join the close ones', () => {
  const before = Array.from({ length: 30 }, (_, i) => `l${i + 1}`)
  const after = before.map((l, i) => (i === 4 || i === 9 || i === 25 ? `${l}!` : l))
  const got = hunks(lineDiff(before.join('\n'), after.join('\n')), 3)
  assert.deepEqual(got.map((h) => [h[0].a, h.at(-1)!.a, h.filter((l) => l.t !== ' ').length]), [[2, 13, 4], [23, 29, 2]])
  assert.deepEqual(hunks(lineDiff('same', 'same'), 3), [])
})

test('what Anvil checked is said by phase, and never more than it did', () => {
  const at = (o: Partial<Parameters<typeof checkedLines>[0]>) => checkedLines({ chantier: 'st-9', phase: 'code', head: 'c2', sealed: true, cited: 1, ...o }).join(' ')
  assert.match(at({ phase: 'skeleton' }), /ran the tests tagged with the rules the tasks cite, and refused any that did not fail/)
  assert.match(at({ phase: 'skeleton', cited: 0 }), /cite no rule: Anvil ran no test/)
  assert.match(at({}), /refused a task not done and a changed file outside the plan/)
  assert.match(at({}), /none of the red tests changed/)
  assert.doesNotMatch(at({ sealed: false }), /red tests/)
  assert.doesNotMatch(at({ cited: 0 }), /red tests/)
  assert.match(at({}), /It did not run the tests/)
  for (const o of [{ chantier: 'triage-1' }, { head: '' }, { phase: 'impl' }]) assert.equal(at(o), 'Anvil checked nothing in this hand-over.')
})

test('a name held by two projects gives both, and the project of the address picks one', () => {
  const s = (story: string, repo: string) => ({ story, repo }) as Story
  const projects = [{ name: 'p', repos: ['/p'] }, { name: 'q', repos: ['/q'] }]
  const all = [s('st-9', '/p'), s('ST-9', '/q'), s('st-8', '/p')]
  assert.deepEqual(matching(all, 'ST-9', undefined, projects).map((x) => x.repo), ['/p', '/q'])
  assert.deepEqual(matching(all, 'st-9', 'q', projects).map((x) => x.repo), ['/q'])
  assert.deepEqual(matching(all, 'st-9', 'r', projects), [])
})

test('the golden row of a waiting phase gives its two gestures', () => {
  const g = JSON.parse(readFileSync(new URL('../../../cli/tests/golden/chantier_view/05_rejection_outstanding.json', import.meta.url), 'utf8')).list as Obj
  const w = toWaiting({ ...g, current: 'code', end: '', phases: [{ name: 'code', state: 'to_validate' }], history: [] })!
  assert.deepEqual([w.approve!.action, w.changes!.action], ['validate', 'resume'])
})
