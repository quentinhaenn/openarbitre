import assert from 'node:assert/strict'
import { readdirSync, readFileSync } from 'node:fs'
import { test } from 'node:test'
import { Unreachable, type Obj, type Result } from './api.ts'
import { calendarProblem, calendarRefreshInput, createCalendar, createSnapshot, listInput, toCalendarMeta, type CalendarState, moved, refreshInput, shouldRefresh, snapshotLabel, toMeta, type Io, type Snapshot } from './snapshot.ts'

const NOW = 10_000_000
const ok = (data: Obj): Result => ({ ok: true, data })
const no = (id: string, message: string): Result => ({ ok: false, id, message })
const row = (n: number) => ({ locator: `o/r#${n}`, head: 'abc' })
const doc = (o: { at?: number; v?: number; status?: string; prs?: Obj[] } = {}): Obj => ({
  environment: 'employer', viewer: 'me', truncated: false, prs: o.prs ?? [row(1)],
  fetched_at: o.at ?? NOW, snapshot_version: o.v ?? 1, status: o.status ?? 'ok',
})
const version = (o: { at: number; v: number; status?: string }): Obj => ({ environment: 'employer', fetched_at: o.at, snapshot_version: o.v, status: o.status ?? 'ok' })

type Step = Result | Error | Promise<Result>
/** A server that answers each action from its own queue (the last answer repeats) and records every call. */
function fake(answers: Record<string, Step[]>) {
  const calls: [string, Obj][] = []
  const next = async (action: string, input: Obj) => {
    calls.push([action, input])
    const q = answers[action]
    assert.ok(q?.length, `unexpected ${action}`)
    const a = q.length > 1 ? q.shift()! : q[0]
    if (a instanceof Error) throw a
    return a
  }
  const io: Io = { read: next, post: next, now: () => NOW }
  const seen: Snapshot[] = []
  const c = createSnapshot('employer', io, (s) => seen.push(s))
  return { c, calls, seen, names: () => calls.map((x) => x[0]) }
}
const locators = (s: Snapshot) => s.list?.prs.map((p) => p.locator)
const later = () => {
  let done!: (r: Result) => void
  const p = new Promise<Result>((r) => (done = r))
  return { p, done }
}

test('inputs: force only when asked', () => {
  assert.deepEqual(listInput('personal'), { environment: 'personal' })
  assert.deepEqual(refreshInput('employer'), { environment: 'employer' })
  assert.deepEqual(refreshInput('employer', true), { environment: 'employer', force: 'yes' })
})

test('meta of an answer; null without the three fields', () => {
  assert.deepEqual(toMeta(doc({ at: 5, v: 2, status: 'failed:x' })), { fetchedAt: 5, version: 2, status: 'failed:x' })
  for (const k of ['fetched_at', 'snapshot_version', 'status']) assert.equal(toMeta({ ...doc(), [k]: undefined }), null, k)
})

test('moved: version, fetch time or status', () => {
  const m = { fetchedAt: 5, version: 2, status: 'ok' }
  assert.equal(moved(null, m), true)
  assert.equal(moved(m, { ...m }), false)
  assert.equal(moved(m, { ...m, version: 3 }), true)
  assert.equal(moved(m, { ...m, fetchedAt: 6 }), true)
  assert.equal(moved(m, { ...m, status: 'failed:x' }), true)
})

test('refresh on open: 120 s old or more, or not ok', () => {
  const m = (age: number, status = 'ok') => ({ fetchedAt: NOW - age, version: 1, status })
  assert.equal(shouldRefresh(m(119_999), NOW), false)
  assert.equal(shouldRefresh(m(120_000), NOW), true)
  assert.equal(shouldRefresh(m(0, 'failed:x'), NOW), true)
  assert.equal(shouldRefresh({ fetchedAt: 0, version: 0, status: 'never' }, NOW), true)
})

test('age labels at their boundaries', () => {
  const at = (age: number) => snapshotLabel({ fetchedAt: NOW - age, version: 1, status: 'ok' }, NOW)
  assert.equal(snapshotLabel({ fetchedAt: 0, version: 0, status: 'never' }, NOW), 'not fetched yet')
  assert.equal(at(-5_000), 'updated just now')
  assert.equal(at(59_999), 'updated just now')
  assert.equal(at(60_000), 'updated 1 min ago')
  assert.equal(at(3_599_999), 'updated 59 min ago')
  assert.equal(at(3_600_000), 'updated 1 h ago')
  assert.equal(at(86_399_999), 'updated 23 h ago')
  assert.equal(at(86_400_000), 'updated 1 d ago')
})

test('load reads the snapshot and fetches nothing', async () => {
  const f = fake({ 'prs.list': [ok(doc({ at: 1 }))] })
  await f.c.load()
  assert.deepEqual(f.calls, [['prs.list', { environment: 'employer' }]])
  assert.deepEqual(locators(f.c.state()), ['o/r#1'])
  assert.equal(f.c.state().old, false)
  assert.equal(f.seen.at(-1), f.c.state())
})

test('a read that is not an answer keeps the last good list, marked old', async () => {
  const bad: Step[] = [no('storage_unavailable', 'the store is busy'), ok({ nonsense: 1 }), new Unreachable()]
  const f = fake({ 'prs.list': [ok(doc()), ...bad, ok(doc({ prs: [row(2)] }))] })
  await f.c.load()
  for (let i = 0; i < bad.length; i++) {
    await f.c.load()
    assert.deepEqual(locators(f.c.state()), ['o/r#1'], `answer ${i}`)
    assert.equal(f.c.state().old, true, `answer ${i}`)
    assert.notEqual(f.c.state().error, '', `answer ${i}`)
  }
  await f.c.load()
  assert.deepEqual(locators(f.c.state()), ['o/r#2'])
  assert.deepEqual([f.c.state().old, f.c.state().error], [false, ''])
})

test('a failed fetch keeps the rows of the snapshot and says why', async () => {
  const f = fake({ 'prs.list': [ok(doc({ status: 'failed:GitHub cannot be reached' }))] })
  await f.c.load()
  assert.deepEqual(locators(f.c.state()), ['o/r#1'])
  assert.equal(f.c.state().old, true)
  assert.equal(f.c.state().error, 'GitHub cannot be reached')
})

test('a slow earlier read never overwrites a later one', async () => {
  const slow = later()
  const f = fake({ 'prs.list': [slow.p, ok(doc({ v: 2, prs: [row(2)] }))] })
  const first = f.c.load()
  await f.c.load()
  slow.done(ok(doc()))
  await first
  assert.deepEqual(locators(f.c.state()), ['o/r#2'])
})

test('open on a fresh snapshot does not fetch', async () => {
  const f = fake({ 'prs.list': [ok(doc({ at: NOW - 119_999 }))] })
  await f.c.open()
  assert.deepEqual(f.names(), ['prs.list'])
})

test('open on a snapshot never fetched fetches once, without force, then reads it', async () => {
  const f = fake({ 'prs.list': [ok(doc({ at: 0, v: 0, status: 'never', prs: [] })), ok(doc())], 'prs.refresh': [ok({})] })
  await f.c.open()
  assert.deepEqual(f.calls, [['prs.list', { environment: 'employer' }], ['prs.refresh', { environment: 'employer' }], ['prs.list', { environment: 'employer' }]])
  assert.deepEqual(locators(f.c.state()), ['o/r#1'])
  assert.equal(f.c.state().refreshing, false)
})

test('open does not fetch when the snapshot cannot be read', async () => {
  const f = fake({ 'prs.list': [no('pr_account_unset', 'no account')] })
  await f.c.open()
  assert.deepEqual(f.names(), ['prs.list'])
})

test('the button forces a fetch whatever the age, one at a time', async () => {
  const gate = later()
  const f = fake({ 'prs.list': [ok(doc())], 'prs.refresh': [gate.p] })
  const a = f.c.refresh()
  assert.equal(f.c.state().refreshing, true)
  const b = f.c.refresh()
  gate.done(ok({}))
  await Promise.all([a, b])
  assert.deepEqual(f.calls, [['prs.refresh', { environment: 'employer', force: 'yes' }], ['prs.list', { environment: 'employer' }]])
  assert.equal(f.c.state().refreshing, false)
})

test('a refused or lost fetch is said, survives the next read, and clears on the next good one', async () => {
  const f = fake({ 'prs.list': [ok(doc())], 'prs.refresh': [no('sandbox_no_write', 'a sandbox store cannot reach the outside'), new Unreachable(), ok({})] })
  await f.c.load()
  await f.c.refresh()
  assert.match(f.c.state().refreshError, /sandbox/)
  assert.deepEqual(locators(f.c.state()), ['o/r#1'])
  await f.c.load()
  assert.match(f.c.state().refreshError, /sandbox/)
  await f.c.refresh()
  assert.equal(f.c.state().refreshError, 'The server cannot be reached.')
  assert.equal(f.c.state().refreshing, false)
  await f.c.refresh()
  assert.equal(f.c.state().refreshError, '')
})

test('a poll re-reads only when the snapshot moved, and never fetches', async () => {
  const f = fake({
    'prs.list': [ok(doc({ at: 1, v: 1 })), ok(doc({ at: 2, v: 2, prs: [row(2)] }))],
    'prs.version': [ok(version({ at: 1, v: 1 })), no('x', 'y'), new Unreachable(), ok(version({ at: 2, v: 2 }))],
  })
  await f.c.load()
  for (let i = 0; i < 3; i++) await f.c.poll()
  assert.deepEqual(f.names(), ['prs.list', 'prs.version', 'prs.version', 'prs.version'])
  assert.deepEqual([locators(f.c.state()), f.c.state().old], [['o/r#1'], false])
  await f.c.poll()
  assert.deepEqual(f.names().slice(4), ['prs.version', 'prs.list'])
  assert.deepEqual(locators(f.c.state()), ['o/r#2'])
})

test('after a lost read, the next poll reads again even if nothing moved', async () => {
  const f = fake({ 'prs.list': [ok(doc()), new Unreachable(), ok(doc())], 'prs.version': [ok(version({ at: NOW, v: 1 }))] })
  await f.c.load()
  await f.c.load()
  await f.c.poll()
  assert.equal(f.c.state().old, false)
  await f.c.poll()
  assert.deepEqual(f.names(), ['prs.list', 'prs.list', 'prs.version', 'prs.list', 'prs.version'])
})

test('one reading of the snapshot: Review has none of its own', () => {
  const src = new URL('./', import.meta.url)
  const review = readFileSync(new URL('screens/Review.tsx', src), 'utf8')
  assert.doesNotMatch(review, /prs\.(list|refresh|version)|setInterval|useRead\('prs\.list/)
  const walk = (u: URL): [string, string][] =>
    readdirSync(u, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? walk(new URL(`${e.name}/`, u)) : /\.tsx?$/.test(e.name) && !/\.(test|cases)\.ts$/.test(e.name) ? [[e.name, readFileSync(new URL(e.name, u), 'utf8')] as [string, string]] : []))
  const reads = walk(src).filter(([, t]) => /\b(read|useRead)\(\s*'prs\.(list|version|refresh)'/.test(t)).map(([n]) => n)
  assert.deepEqual(reads.filter((n) => n !== 'snapshot.ts'), [])
})

const calVersion = (o: { at?: number; v?: number; status?: string; agenda?: string } = {}): Obj => ({ revision: o.v ?? 1, fetched_at: o.at ?? NOW, status: o.status ?? 'ok', agenda: o.agenda ?? 'read' })
const never = calVersion({ at: 0, v: 0, status: 'never', agenda: 'empty' })
const wrote = (b: boolean): Result => ok({ ran: b, wrote: b, revision: 1, fetched_at: NOW, status: 'ok' })
function calendar(answers: Record<string, Step[]>) {
  const calls: [string, Obj][] = []
  const next = async (action: string, input: Obj) => {
    calls.push([action, input])
    const q = answers[action]
    assert.ok(q?.length, `unexpected ${action}`)
    const a = q.length > 1 ? q.shift()! : q[0]
    if (a instanceof Error) throw a
    return a
  }
  const count = { wrote: 0 }
  const seen: CalendarState[] = []
  const c = createCalendar({ read: next, post: next, now: () => NOW }, (s) => seen.push(s), () => count.wrote++)
  return { c, calls, seen, count, names: () => calls.map((x) => x[0]) }
}

test('calendar inputs: force only when asked', () => {
  assert.deepEqual(calendarRefreshInput(), {})
  assert.deepEqual(calendarRefreshInput(true), { force: 'yes' })
})

test('calendar meta of a version answer; null without the four fields', () => {
  assert.deepEqual(toCalendarMeta(calVersion({ at: 5, v: 2, status: 'failed:x', agenda: 'empty' })), { fetchedAt: 5, version: 2, status: 'failed:x', agenda: 'empty' })
  for (const k of ['revision', 'fetched_at', 'status', 'agenda']) assert.equal(toCalendarMeta({ ...calVersion(), [k]: undefined }), null, k)
})

test('open on a never fetched calendar fetches it, unforced, and re-reads', async () => {
  const f = calendar({ 'plan.calendar.version': [ok(never), ok(calVersion())], 'plan.calendar.refresh': [wrote(true)] })
  await f.c.open()
  assert.deepEqual(f.calls, [['plan.calendar.version', {}], ['plan.calendar.refresh', {}], ['plan.calendar.version', {}]])
  assert.deepEqual(f.c.state(), { meta: { fetchedAt: NOW, version: 1, status: 'ok', agenda: 'read' }, refreshError: '', refreshing: false })
  assert.equal(f.count.wrote, 1)
  assert.equal(f.seen.some((s) => s.refreshing), true)
})

test('open does not fetch a fresh calendar, nor when none is connected', async () => {
  for (const v of [calVersion({ at: NOW - 119_999 }), calVersion({ at: 0, v: 0, status: 'never', agenda: 'none' })]) {
    const f = calendar({ 'plan.calendar.version': [ok(v)] })
    await f.c.open()
    assert.deepEqual(f.names(), ['plan.calendar.version'])
  }
  const old = calendar({ 'plan.calendar.version': [ok(calVersion({ at: NOW - 120_000 }))], 'plan.calendar.refresh': [wrote(false)] })
  await old.c.open()
  assert.deepEqual(old.names(), ['plan.calendar.version', 'plan.calendar.refresh', 'plan.calendar.version'])
  assert.equal(old.count.wrote, 0)
})

test('the button forces a fetch whatever the age', async () => {
  const f = calendar({ 'plan.calendar.version': [ok(calVersion())], 'plan.calendar.refresh': [wrote(true)] })
  await f.c.refresh()
  assert.deepEqual(f.calls[0], ['plan.calendar.refresh', { force: 'yes' }])
  assert.equal(f.count.wrote, 1)
})

test('one refresh at a time', async () => {
  const gate = later()
  const f = calendar({ 'plan.calendar.version': [ok(calVersion())], 'plan.calendar.refresh': [gate.p] })
  const first = f.c.refresh()
  await f.c.refresh()
  gate.done(wrote(true))
  await first
  assert.equal(f.names().filter((n) => n === 'plan.calendar.refresh').length, 1)
  assert.equal(f.c.state().refreshing, false)
})

test('a refused or unreachable refresh is said and the meta stays', async () => {
  for (const [answer, text] of [[no('sandbox_no_write', 'no outside'), /no outside|sandbox/], [new Unreachable(), /cannot be reached/]] as const) {
    const f = calendar({ 'plan.calendar.version': [ok(calVersion())], 'plan.calendar.refresh': [answer] })
    await f.c.refresh()
    assert.match(f.c.state().refreshError, text)
    assert.equal(f.c.state().meta?.version, 1)
    assert.equal(f.c.state().refreshing, false)
    assert.equal(f.count.wrote, 0)
  }
})

test('a failed version read keeps the last meta', async () => {
  const f = calendar({ 'plan.calendar.version': [ok(calVersion()), no('x', 'y'), new Unreachable()] })
  for (let i = 0; i < 3; i++) await f.c.load()
  assert.equal(f.c.state().meta?.version, 1)
})

test('a superseded version read does not overwrite the newer one', async () => {
  const gate = later()
  const f = calendar({ 'plan.calendar.version': [gate.p, ok(calVersion({ v: 2 }))] })
  const slow = f.c.load()
  await f.c.load()
  gate.done(ok(calVersion({ v: 1 })))
  await slow
  assert.equal(f.c.state().meta?.version, 2)
})

test('what is wrong with the calendar shown', () => {
  const s = (status: string, at = NOW, refreshError = ''): CalendarState => ({ meta: { fetchedAt: at, version: 1, status, agenda: 'read' }, refreshError, refreshing: false })
  assert.equal(calendarProblem(s('ok')), '')
  assert.equal(calendarProblem(s('never', 0)), '')
  assert.equal(calendarProblem(s('failed:google_down')), 'The last calendar refresh failed (google_down): these are the last events read.')
  assert.equal(calendarProblem(s('failed:google_down', 0)), 'The calendar could not be fetched (google_down).')
  assert.equal(calendarProblem(s('failed:google_down', NOW, 'The server cannot be reached.')), 'The server cannot be reached.')
})
