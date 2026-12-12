// The day timeline rules. Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { clock, eventTitle, hours, place, toTimeline } from './timeline.ts'

const e = (from: number, to: number, kind: 'meeting' | 'block' = 'meeting', allDay = false, title = '') => ({ from, to, allDay, kind, title })

test('a timeline keeps well-formed events and drops the others', () => {
  const t = toTimeline({ date: '2026-12-07', agenda: 'read', now: 845, events: [{ from: 540, to: 600, kind: 'meeting', all_day: false }, { from: 600, to: 600, kind: 'meeting' }, { from: 1, to: 2, kind: 'other' }, { from: 0, to: 1440, kind: 'meeting', all_day: true }] })!
  assert.deepEqual(t.events, [e(540, 600), e(0, 1440, 'meeting', true)])
  assert.equal(t.now, 845)
  assert.equal(toTimeline({ date: '2026-12-07' }), null)
  assert.equal(toTimeline({ now: 1 }), null)
})

test('the hours are 8 to 18, widened to a timed event and not by an all-day one', () => {
  assert.deepEqual(hours([e(540, 600)]), { start: 8, end: 18 })
  assert.deepEqual(hours([e(390, 600), e(1000, 1140)]), { start: 6, end: 19 })
  assert.deepEqual(hours([e(0, 1440, 'meeting', true)]), { start: 8, end: 18 })
})

test('overlapping events take lanes, a cluster shares its lane count, a later event is alone', () => {
  const p = place([e(600, 660), e(540, 630), e(630, 700), e(900, 960)])
  assert.deepEqual(p.map((x) => [x.from, x.lane, x.lanes]), [[540, 0, 2], [600, 1, 2], [630, 0, 2], [900, 0, 1]])
})

test('touching events do not overlap: they neither share a lane nor widen the cluster before them', () => {
  assert.deepEqual(place([e(540, 600), e(600, 660)]).map((x) => [x.lane, x.lanes]), [[0, 1], [0, 1]])
  const p = place([e(540, 600), e(540, 600), e(600, 660)])
  assert.deepEqual(p.map((x) => [x.lane, x.lanes]), [[0, 2], [1, 2], [0, 1]])
})

test('clock pads the minutes', () => {
  assert.equal(clock(545), '9:05')
  assert.equal(clock(0), '0:00')
})

test('an event shows its title, trimmed; only an empty title falls back to its kind', () => {
  const t = toTimeline({ date: 'd', now: 1, events: [{ from: 1, to: 2, kind: 'meeting', title: ' Dentist ' }, { from: 3, to: 4, kind: 'meeting', title: '' }, { from: 5, to: 6, kind: 'block' }] })!
  assert.deepEqual(t.events.map(eventTitle), ['Dentist', 'Meeting', 'Planned block'])
})

test('an empty timeline is a timeline, not an error', () => {
  assert.deepEqual(toTimeline({ date: 'd', now: 1, agenda: 'empty', events: [] }), { date: 'd', agenda: 'empty', now: 1, events: [] })
})
