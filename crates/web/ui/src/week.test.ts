// The week view rules. Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { parse } from './api.ts'
import { agendaNote, applyInput, applyOutcome, blockInput, column, dayLabel, defaultChoice, toBlocks, toWeek, unplacedLine, windowFor } from './week.ts'

const week = toWeek({
  from: '2026-12-07',
  to: '2026-12-13',
  agenda: 'read',
  days: [
    { date: '2026-12-07', closed: false, capacity: 300, blocks: 60, load: 330, items: [{ id: 'a', title: 'A', duration: 200, new: false }, { id: 'b', title: 'B', duration: 130, new: true }] },
    { date: '2026-12-12', closed: true, capacity: 0, blocks: 0, load: 0, items: [] },
  ],
  unplaced: [{ id: 'u', title: 'U', duration: 30, reason: 'urgent', from: '2026-12-04', suggest: '2026-12-08' }, { bad: 1 }],
  changes: ['b@2026-12-07', 'c@2026-12-08'],
})!

test('a week keeps its days, items with the new mark, unplaced and changes', () => {
  assert.equal(week.days.length, 2)
  assert.deepEqual(week.days[0].items.map((i) => [i.id, i.isNew]), [['a', false], ['b', true]])
  assert.deepEqual(week.unplaced.map((u) => u.id), ['u'])
  assert.deepEqual(week.changes, ['b@2026-12-07', 'c@2026-12-08'])
  assert.equal(toWeek({}), null)
  assert.equal(toWeek({ from: 'a', to: 'b', days: [{ date: 'a', capacity: 1, load: 1, items: [{ id: 'x', title: 'X' }] }] })!.days[0].items[0].isNew, false)
})

test('a column shows net capacity, blocks, over load, and a closed day as closed', () => {
  assert.deepEqual(column(week.days[0]), { label: 'Mon 7 Dec', closed: false, load: '5 h 30 of 5 h', blocks: 'Blocks 1 h', over: true })
  assert.deepEqual(column(week.days[1]), { label: 'Sat 12 Dec', closed: true, load: '', blocks: '', over: false })
  assert.equal(column({ ...week.days[0], load: 300 }).over, false)
})

test('reason words: urgent carries the suggestion, the old day shows for a slipped item', () => {
  assert.equal(unplacedLine(week.unplaced[0]), 'Urgent or overdue: not placed for you, first day with room is Tue 8 Dec. Was planned for Fri 4 Dec.')
  assert.equal(unplacedLine({ id: 'x', title: 'x', duration: 1, reason: 'urgent' }), 'Urgent or overdue: not placed for you.')
  assert.equal(unplacedLine({ id: 'x', title: 'x', duration: 1, reason: 'too_long' }), 'Longer than any open day.')
  assert.equal(unplacedLine({ id: 'x', title: 'x', duration: 1, reason: 'no_room' }), 'No room left this week.')
})

test('only a port error id says the capacity is not the calendar', () => {
  assert.equal(agendaNote('none'), null)
  assert.equal(agendaNote('read'), null)
  assert.match(agendaNote('agenda_unreachable')!, /not your calendar's.*agenda_unreachable/)
})

test('an empty calendar is not fetched yet, not a read error', () => {
  assert.equal(agendaNote('empty'), 'Your calendar is not fetched yet: press Refresh. Until then days use your capacity setting.')
})

test('next week starts on the next Monday; this week is the server default', () => {
  assert.deepEqual(windowFor('this', new Date(2026, 11, 9)), {})
  assert.deepEqual(windowFor('next', new Date(2026, 11, 9)), { from: '2026-12-14' })
  assert.deepEqual(windowFor('next', new Date(2026, 11, 7)), { from: '2026-12-14' })
  assert.deepEqual(windowFor('next', new Date(2026, 11, 12)), { from: '2026-12-14' })
  assert.deepEqual(windowFor('next', new Date(2026, 11, 13)), { from: '2026-12-14' })
})

test('Friday evening and the weekend start on next week', () => {
  assert.equal(defaultChoice(new Date(2026, 11, 9, 10)), 'this')
  assert.equal(defaultChoice(new Date(2026, 11, 11, 16, 59)), 'this')
  assert.equal(defaultChoice(new Date(2026, 11, 11, 17)), 'next')
  assert.equal(defaultChoice(new Date(2026, 11, 12, 9)), 'next')
  assert.equal(defaultChoice(new Date(2026, 11, 13, 9)), 'next')
})

test('apply sends the shown changes, joined, with the window spelled out', () => {
  assert.deepEqual(applyInput(week), { from: '2026-12-07', span: 2, changes: 'b@2026-12-07,c@2026-12-08' })
  assert.equal(applyInput({ ...week, changes: [] }).changes, '')
})

test('apply: proposal_changed has its own words; other refusals keep theirs', () => {
  const refused = parse(JSON.stringify({ ok: false, error: { id: 'proposal_changed', message: 'm' } }))
  assert.deepEqual(applyOutcome(refused), { ok: false, text: 'Your list changed since this proposal. Here is the new one: check it, then apply again.' })
  const other = applyOutcome(parse(JSON.stringify({ ok: false, error: { id: 'week_window_invalid', message: 'bad window' } })))
  assert.equal(other.ok, false)
  assert.match(other.text, /bad window/)
  assert.deepEqual(applyOutcome(parse(JSON.stringify({ ok: true, data: { planned: 1, unplaced: 0 } }))), { ok: true, text: '1 task planned.' })
  assert.equal(applyOutcome(parse(JSON.stringify({ ok: true, data: { planned: 3, unplaced: 2 } }))).text, '3 tasks planned, 2 not placed.')
})

test('blocks: the form is fillable with a name and 1 to 1440 minutes; days default to weekdays', () => {
  assert.deepEqual(blockInput(' lunch ', '60', ''), { name: 'lunch', minutes: 60, days: 'weekdays' })
  assert.deepEqual(blockInput('gym', '1440', ' mon,wed '), { name: 'gym', minutes: 1440, days: 'mon,wed' })
  assert.equal(blockInput('', '60', ''), null)
  assert.equal(blockInput('x', '0', ''), null)
  assert.equal(blockInput('x', '1441', ''), null)
  assert.equal(blockInput('x', '1.5', ''), null)
  assert.deepEqual(toBlocks({ blocks: [{ name: 'lunch', minutes: 60, days: 'weekdays', title: 'Lunch' }, { name: 'bad', problem: 'days' }, {}] }).map((b) => [b.name, b.problem]), [['lunch', undefined], ['bad', 'days']])
})

test('day labels use the calendar date, not the time zone', () => {
  assert.equal(dayLabel('2026-12-07'), 'Mon 7 Dec')
  assert.equal(dayLabel('nope'), 'nope')
})
