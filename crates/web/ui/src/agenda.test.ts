import assert from 'node:assert/strict'
import { test } from 'node:test'
import { addDefaultProject, dayInput, blockSetInput, blocksInScope, capacityText, loadText, itemsInScope, nowTop, projectsInScope, slot, syncView, weekDayLoad } from './agenda.ts'
import type { Sync, SyncOp } from './calendarSync.ts'
import type { Item } from './model.ts'
import { toBlocks } from './week.ts'

test('timeline placement: 08:00 to 20:00, 44 px an hour, clipped to the window', () => {
  assert.deepEqual(slot(540, 600, 44), { top: 44, height: 44 })
  assert.deepEqual(slot(420, 540, 44), { top: 0, height: 44 })
  assert.deepEqual(slot(1170, 1320, 44), { top: 506, height: 22 })
  assert.equal(slot(360, 480, 44), null)
  assert.equal(slot(1200, 1260, 44), null)
})

test('the now line: inside 08:00 to 20:00 only', () => {
  assert.equal(nowTop(705, 44), 165)
  assert.equal(nowTop(479, 44), null)
  assert.equal(nowTop(1201, 44), null)
  assert.equal(nowTop(480, 44), 0)
})

test('capacity reads net over base, an override is flagged', () => {
  assert.deepEqual(capacityText({ minutes: 300, base: 360, overridden: true }), { text: '5 h/6 h', overridden: true })
  assert.deepEqual(capacityText({ minutes: 330, base: 330, overridden: false }), { text: '5 h 30/5 h 30', overridden: false })
  assert.deepEqual(capacityText({ minutes: 0, base: 0, overridden: false }), { text: 'day off', overridden: false })
})

test('week load: the day load against the capacities of the environments in scope', () => {
  const d = { date: '2026-12-14', closed: false, capacity: 0, blocks: 0, load: 400, items: [] }
  assert.deepEqual(weekDayLoad(d, [300, 60]), { text: '6 h 40 of 6 h', over: true })
  assert.deepEqual(weekDayLoad(d, [300, 120]), { text: '6 h 40 of 7 h', over: false })
  assert.deepEqual(weekDayLoad({ ...d, closed: true }, [300]), { text: 'Closed', over: false })
})

const op = (environment: string, key: string): SyncOp => ({ op: 'create', key, title: 't', start: '2026-12-14T09:00', end: '2026-12-14T10:00', environment, kind: 'focusTime', result: 'planned' })
const sync = (ops: SyncOp[], unresolved: Sync['unresolved'] = []): Sync => ({ counts: { create: ops.length, update: 0, delete: 0, applied: 0, skipped: 0, unresolved: unresolved.length }, ops, unresolved, stopped: '', written: false })

test('sync drawer: operations grouped by environment, filtered by the scope', () => {
  const s = sync([op('personal', '2026-12-14/ab/personal'), op('employer', '2026-12-14/cd/employer'), op('employer', '2026-12-14/daily/employer')])
  assert.deepEqual(syncView(s, 'all').groups.map((g) => [g.environment, g.ops.length]), [['employer', 2], ['personal', 1]])
  assert.deepEqual(syncView(s, 'personal').groups.map((g) => [g.environment, g.ops.length]), [['personal', 1]])
  assert.equal(syncView(s, 'personal').noSlot, null)
})

test('sync drawer: an item without a slot is said, in the scope of its environment', () => {
  const s = sync([op('employer', '2026-12-14/cd/employer')], [{ key: '2026-12-14/ef/personal', reason: 'no_slot' }, { key: '2026-12-14/gh/employer', reason: 'unknown_environment' }])
  assert.equal(syncView(s, 'all').noSlot, 'No slot found for 2 items: 2026-12-14/ef/personal, 2026-12-14/gh/employer.')
  assert.equal(syncView(s, 'personal').noSlot, 'No slot found for 1 item: 2026-12-14/ef/personal.')
  assert.equal(syncView(sync([]), 'all').noSlot, null)
})

test('recurring blocks: listed with their environment, filtered by the scope, declared with one', () => {
  const blocks = toBlocks({ blocks: [{ name: 'lunch', minutes: 60, days: 'weekdays', environment: 'personal' }, { name: 'standup', minutes: 15, days: 'weekdays' }] })
  assert.deepEqual(blocks.map((b) => [b.name, b.environment]), [['lunch', 'personal'], ['standup', 'employer']])
  assert.deepEqual(blocksInScope(blocks, 'employer').map((b) => b.name), ['standup'])
  assert.deepEqual(blocksInScope(blocks, 'all').map((b) => b.name), ['lunch', 'standup'])
  assert.deepEqual(blockSetInput(' gym ', '45', '', 'personal'), { name: 'gym', minutes: 45, days: 'weekdays', environment: 'personal' })
  assert.equal(blockSetInput('', '45', '', 'personal'), null)
})

const projects = [{ name: 'api', environment: 'employer' }, { name: 'home', environment: 'personal' }]
const item = (id: string): Item => ({ id, title: id, type: 'task', position: 0, priority: 'normal', urgent: false, overdue: false, slipped: false, later: false, minutes: 10, proposed: false, creator: 'me' })

test('task add and list are scoped to the project and the environment', () => {
  assert.deepEqual(projectsInScope(projects, { env: 'personal', project: null }).map((p) => p.name), ['home'])
  assert.deepEqual(projectsInScope(projects, { env: 'all', project: null }).map((p) => p.name), ['api', 'home'])
  assert.equal(addDefaultProject({ env: 'all', project: 'api' }, projects), 'api')
  assert.equal(addDefaultProject({ env: 'personal', project: null }, projects), 'home')
  assert.equal(addDefaultProject({ env: 'all', project: null }, projects), '')
  const of = new Map([['a', { project: 'api', environment: 'employer' }], ['b', { project: 'home', environment: 'personal' }]])
  assert.deepEqual(itemsInScope([item('a'), item('b'), item('c')], of, { env: 'personal', project: null }).map((i) => i.id), ['b', 'c'])
  assert.deepEqual(itemsInScope([item('a'), item('b'), item('c')], of, { env: 'all', project: 'api' }).map((i) => i.id), ['a'])
})

test('the_header_load_reads_day_off_when_the_day_has_no_capacity', () => {
  assert.equal(loadText(0, 0), 'day off')
  assert.equal(loadText(35, 0), '0 h 35, day off')
  assert.equal(loadText(400, 480), '6 h 40 of 8 h')
})

test('the day gauge asks for the scoped environment only', () => {
  assert.deepEqual(dayInput({ env: 'all', project: null }), {})
  assert.deepEqual(dayInput({ env: 'personal', project: null }), { environment: 'personal' })
})
