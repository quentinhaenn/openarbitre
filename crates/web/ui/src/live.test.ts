import assert from 'node:assert/strict'
import { test } from 'node:test'
import { blockRequests, excerptInput, excerptRef, excerptTarget, live, loadReport, locatorIn, locatorOfSel, outcomeOf, refusalWords, reportInput, reposFor, selOf, toWindow } from './live.ts'
import { comparison } from './reviewFixtures.test-util.ts'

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

test('a renamed and modified file: old side reads old_path at the base, new side the new path at the head', () => {
  const c = { head: H, base: { resolved: B }, observations: [], blocks: [{ occurrence: 'b1', path: 'src/new.rs', old_path: 'src/old.rs', fragments: [], old: { start: 3, end: 4 }, new: { start: 5, end: 6 } }, { occurrence: 'b2', path: 'src/same.rs', fragments: [] }] }
  assert.deepEqual(excerptTarget('old', 'src/new.rs', c), { ref: B, path: 'src/old.rs' })
  assert.deepEqual(excerptTarget('new', 'src/new.rs', c), { ref: H, path: 'src/new.rs' })
  assert.deepEqual(excerptTarget('old', 'src/same.rs', c), { ref: B, path: 'src/same.rs' })
  assert.equal(excerptTarget('old', 'src/new.rs', undefined), null)
})

/** A `fetch` that answers only when told to, and rejects when its request is aborted, as a browser does. */
function heldFetch() {
  const real = globalThis.fetch
  const open: { pr: string; page: string | null; answer: (report: object, comparison?: object) => void; aborted: boolean; superseded: () => void }[] = []
  globalThis.fetch = ((_url: string, init: RequestInit) => new Promise((resolve, reject) => {
    const call = { pr: JSON.parse(String(init.body)).pr as string, page: new Headers(init.headers).get('X-Anvil-Page'), aborted: false, superseded: () => resolve(new Response(JSON.stringify({ ok: false, error: { id: 'superseded', message: 'not started' } }), { status: 503 })), answer: (report: object, comparison?: object) => resolve(new Response(JSON.stringify({ ok: true, data: { report, comparison } }))) }
    init.signal?.addEventListener('abort', () => { call.aborted = true; reject(new DOMException('aborted', 'AbortError')) })
    open.push(call)
  })) as typeof fetch
  return { open, restore: () => void (globalThis.fetch = real) }
}

test('five quick selections keep one report in flight, the last one', { timeout: 2000 }, async () => {
  const f = heldFetch()
  try {
    const all = [1, 2, 3, 4, 5].map((n) => loadReport(`acme/quick#${n}`, H))
    assert.deepEqual(f.open.map((c) => [c.pr, c.aborted]), [1, 2, 3, 4, 5].map((n) => [`acme/quick#${n}`, n < 5]))
    assert.ok(f.open[0].page && f.open.every((c) => c.page === f.open[0].page), 'every request names the same page')
    f.open[4].answer({ status: 'complete' })
    await Promise.all(all)
    assert.equal(live.get('acme/quick#5')?.kind, 'ok')
    for (const n of [1, 2, 3, 4]) assert.equal(live.get(`acme/quick#${n}`), undefined, `#${n} is not read, neither loading nor down`)
  } finally {
    f.restore()
  }
})

test('an abandoned report is read again when selected; an answered one stays while another loads', { timeout: 2000 }, async () => {
  const f = heldFetch()
  try {
    const a = loadReport('acme/back#1', H)
    const b = loadReport('acme/back#2', H)
    f.open[1].answer({ status: 'complete' })
    await Promise.all([a, b])
    const again = loadReport('acme/back#1', H)
    assert.equal(f.open.length, 3)
    assert.equal(live.get('acme/back#2')?.kind, 'ok')
    f.open[2].answer({ status: 'complete' })
    await again
    assert.equal(live.get('acme/back#1')?.kind, 'ok')
  } finally {
    f.restore()
  }
})

test('a report read again keeps its id only while what it shows is the same (ST-235 R-2)', { timeout: 2000 }, async () => {
  const f = heldFetch()
  try {
    const id = async (report: object, comparison?: object) => {
      const p = loadReport('acme/again#1', H)
      f.open.at(-1)!.answer(report, comparison)
      await p
      const s = live.get('acme/again#1')
      return s?.kind === 'ok' ? s.fx.id : null
    }
    const dec = (text: string, state: string) => ({ id: 'd-1', after: { text }, review: { state } })
    const first = await id({ base: { resolved: B }, decisions: [dec('adds a', 'to_review')] })
    assert.ok(first)
    assert.equal(await id({ base: { resolved: B }, decisions: [dec('adds a', 'accepted')], interpretation: { run: 'r2' } }), first, 'a verdict or a new run changes no text')
    const moved = await id({ base: { resolved: H }, decisions: [dec('adds a', 'to_review')] })
    assert.notEqual(moved, first, 'another base: the old side is another text')
    assert.notEqual(await id({ base: { resolved: H }, decisions: [dec('adds b', 'to_review')] }), moved, 'another decision text')
    const cmp = (tip: string, base: string, path: string) => id({ base: { resolved: H }, decisions: [] }, { key: tip, head: H, base: { requested_oid: tip, resolved: base }, blocks: [{ path }], observations: [] })
    const read = await cmp('t1', B, 'a.rs')
    assert.equal(await cmp('t2', B, 'a.rs'), read, 'only the tip of the default branch moved')
    const other = await cmp('t2', B, 'b.rs')
    assert.notEqual(other, read, 'other blocks')
    assert.notEqual(await cmp('t2', H, 'b.rs'), other, 'another commit to read the old side at')
    const seen = (claim: string) => id({ base: { resolved: H }, decisions: [] }, { head: H, base: { resolved: H }, blocks: [], observations: [{ id: 'o1', evidence: [{ claim }] }] })
    assert.notEqual(await seen('one'), await seen('two'), 'another observation')
  } finally {
    f.restore()
  }
})

test('the same selection twice sends one request, and loading says since when', { timeout: 2000 }, async () => {
  const f = heldFetch()
  try {
    const before = Date.now()
    const a = loadReport('acme/twice#1', H)
    await loadReport('acme/twice#1', H)
    assert.equal(f.open.length, 1)
    const s = live.get('acme/twice#1')
    assert.ok(s?.kind === 'loading' && s.since >= before && s.since <= Date.now())
    f.open[0].answer({ status: 'complete' })
    await a
  } finally {
    f.restore()
  }
})

test('a report the server dropped before starting it is asked once more, then shown as refused', { timeout: 2000 }, async () => {
  const f = heldFetch()
  const tick = () => new Promise((r) => setTimeout(r, 5))
  try {
    const a = loadReport('acme/late#1', H)
    f.open[0].superseded()
    await tick()
    assert.equal(f.open.length, 2)
    assert.equal(live.get('acme/late#1')?.kind, 'loading')
    f.open[1].answer({ status: 'complete' })
    await a
    assert.equal(live.get('acme/late#1')?.kind, 'ok')
    const b = loadReport('acme/late#2', H)
    f.open[2].superseded()
    await tick()
    f.open[3].superseded()
    await b
    assert.equal(f.open.length, 4)
    assert.deepEqual([live.get('acme/late#2')].map((s) => s?.kind === 'refused' && s.id), ['superseded'])
  } finally {
    f.restore()
  }
})

test('the repository named like the pull request is tried first, the others keep their order', () => {
  assert.deepEqual(reposFor('o/anvil#12', ['/r/a', '/r/not-anvil', '/r/anvil/', '/r/b']), ['/r/anvil/', '/r/a', '/r/not-anvil', '/r/b'])
  assert.deepEqual(reposFor('o/none#1', ['/r/a', '/r/b']), ['/r/a', '/r/b'])
})

// ST-245 rule 6: Review stores a question under a lowercased key; the link from it opens the listed row.
test('a selection names the pull request as the list spells it, whatever its capitals', () => {
  const rows = [{ locator: 'Acme/Other#7' }, { locator: 'Acme/App#7' }]
  assert.equal(locatorIn(rows, 'pr:acme/app#7'), 'Acme/App#7')
  assert.equal(locatorIn(rows, 'pr:Acme/App#7'), 'Acme/App#7')
  assert.equal(locatorIn(rows, 'pr:acme/app#70'), 'acme/app#70')
  assert.equal(locatorIn(rows, 'f476'), null)
})
