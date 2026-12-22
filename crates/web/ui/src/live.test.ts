import assert from 'node:assert/strict'
import { test } from 'node:test'
import { blockRequests, excerptInput, excerptRef, excerptTarget, locatorOfSel, outcomeOf, refusalWords, reportInput, selOf, toWindow } from './live.ts'
import { buildModel } from './renderDecision.ts'
import { comparison, report } from './reviewFixtures.test-util.ts'

const H = 'a'.repeat(40)
const B = 'b'.repeat(40)

test('a live selection round-trips; anything else is not live', () => {
  assert.equal(selOf('acme/app#7'), 'pr:acme/app#7')
  assert.equal(locatorOfSel('pr:acme/app#7'), 'acme/app#7')
  assert.equal(locatorOfSel('f476'), null)
  assert.equal(locatorOfSel('pr:acme/app'), null)
  assert.equal(locatorOfSel('pr:../x#1'), null)
  assert.equal(locatorOfSel(undefined), null)
})

test('diff.report input is the signed shape: pr and head, no base the list does not give', () => {
  assert.deepEqual(reportInput('acme/app#7', H), { pr: 'acme/app#7', head: H })
})

test('an ok answer carries the report and the optional comparison', () => {
  const o = outcomeOf({ ok: true, data: { report: { status: 'unavailable' } } })
  assert.equal(o.kind, 'ok')
  assert.equal(o.kind === 'ok' && o.comparison, undefined)
})

test('an answer with no report is refused as unexpected, never drawn', () => {
  const o = outcomeOf({ ok: true, data: {} })
  assert.equal(o.kind, 'refused')
  assert.equal(o.kind === 'refused' && o.id, 'unexpected')
})

test('every signed refusal has its own words, which keep the id', () => {
  const ids = ['pr_input_invalid', 'pr_not_local', 'head_unavailable', 'base_unavailable', 'git_unsupported', 'partial_clone_unsupported', 'unsafe_attributes', 'invalid_rev', 'comparison_conflict']
  const seen = new Set<string>()
  for (const id of ids) {
    const w = refusalWords(id, 'detail')
    assert.ok(w.includes(id), id)
    assert.ok(!seen.has(w), `${id} shares words`)
    seen.add(w)
  }
  assert.match(refusalWords('head_unavailable', ''), /never fetches/)
  assert.match(refusalWords('pr_not_local', ''), /anvil diff summarize/)
})

test('an unknown refusal is shown verbatim with its id', () => {
  assert.equal(outcomeOf({ ok: false, id: 'strange', message: 'odd thing' }).kind, 'refused')
  assert.equal(refusalWords('strange', 'odd thing'), 'strange: odd thing')
})

test('excerpt refs: new reads the head, old the resolved merge base, never the requested oid', () => {
  const c = { head: H, base: { resolved: B, requested_oid: 'c'.repeat(40) }, blocks: [], observations: [] }
  assert.equal(excerptRef('new', c), H)
  assert.equal(excerptRef('old', c), B)
  assert.equal(excerptRef('new', undefined), null)
  assert.equal(excerptRef('sideways', c), null)
})

test('excerpt input is the flat diff.excerpt shape', () => {
  assert.deepEqual(excerptInput('/r', H, 'a/b.rs', 'new', { start: 3, end: 5 }, 12), { repo: '/r', ref: H, path: 'a/b.rs', side: 'new', start: 3, end: 5, context: 12 })
})

test('an excerpt answer becomes a window of the side, lines as given', () => {
  const w = toWindow({ side: 'new', path: 'p.rs', window: { start: 2, end: 3 }, lines: [{ line: 2, text: 'a', in_range: false }, { line: 3, text: 'b', in_range: true }] }, 'ctx')
  assert.deepEqual(w, { side: 'new', path: 'p.rs', start: 2, end: 3, lines: [[2, 'a', 'ctx'], [3, 'b', 'ctx']] })
  assert.equal(toWindow({ side: 'new', path: 'p.rs', lines: [] }, 'ctx'), null)
  assert.equal(toWindow({ side: 'new', path: 'p.rs', window: { start: 1, end: 1 }, lines: [{ line: 'x', text: 1 }] }, 'ctx'), null)
})

test('full-diff requests: one per block side that has a range, capped', () => {
  const c = comparison('comparison-f476')
  const all = blockRequests(c, 10_000)
  assert.ok(all.length > 0)
  assert.ok(all.every((r) => r.start >= 1 && r.end >= r.start))
  assert.equal(blockRequests(c, 2).length, 2)
  const one = blockRequests({ ...c, blocks: [{ occurrence: 'x', path: 'p', fragments: [], old: undefined, new: { start: 4, end: 6 } }] }, 5)
  assert.deepEqual(one, [{ side: 'new', path: 'p', start: 4, end: 6 }])
})

test('a live model says this report, not a fixture, and keeps verdicts inert', () => {
  const m = buildModel(report('ex2-deterministic-complete'), comparison('comparison-f476'), { live: true })
  assert.ok(m.verdicts.length > 0)
  for (const v of m.verdicts) {
    assert.equal(v.enabled, false)
    assert.ok(!/ample data|fixture|allowed_actions|B\.3/.test(v.reason), v.reason)
  }
  assert.match(buildModel(report('ex2-deterministic-complete'), comparison('comparison-f476')).verdicts[0].reason, /Sample data/)
})

test('a renamed and modified file: old side reads old_path at the base, new side the new path at the head', () => {
  const c = { head: H, base: { resolved: B }, observations: [], blocks: [{ occurrence: 'b1', path: 'src/new.rs', old_path: 'src/old.rs', fragments: [], old: { start: 3, end: 4 }, new: { start: 5, end: 6 } }, { occurrence: 'b2', path: 'src/same.rs', fragments: [] }] }
  assert.deepEqual(excerptTarget('old', 'src/new.rs', c), { ref: B, path: 'src/old.rs' })
  assert.deepEqual(excerptTarget('new', 'src/new.rs', c), { ref: H, path: 'src/new.rs' })
  assert.deepEqual(excerptTarget('old', 'src/same.rs', c), { ref: B, path: 'src/same.rs' })
  assert.equal(excerptTarget('old', 'src/new.rs', undefined), null)
})
