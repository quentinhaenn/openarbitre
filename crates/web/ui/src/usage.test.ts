// The usage view. Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { blockedText, resetTime, usageView, windowHint } from './usage.ts'

const at = (d: number, h: number, m: number) => new Date(2026, 11, d, h, m).getTime() // 7 Dec 2026 is a Monday
const NOW = at(7, 11, 0)
const val = (pct: string, extra = {}) => ({ kind: 'value', pct, resets_at: at(7, 14, 20), read_at: NOW - 60_000, old: false, ...extra })
const view = (five: unknown, now = NOW, alerts: unknown[] = []) => usageView({ gauges: { five_hour: five, seven_day: val('40') }, alerts }, now)

test('a value shows its percentage, reset time and a bar', () => {
  assert.deepEqual(view(val('23.5')).five_hour, { kind: 'value', text: '23.5 % · resets 14:20', short: '23.5 % · 14:20', pct: 23.5, level: 'normal' })
})

test('high from 80 included, not from 79.9', () => {
  assert.equal(view(val('79.9')).five_hour.level, 'normal')
  assert.equal(view(val('80')).five_hour.level, 'high')
})

test('a reading is old after 15 minutes, not at 14 or 15', () => {
  const age = (min: number) => view(val('50', { read_at: NOW - min * 60_000 })).five_hour
  assert.equal(age(14).kind, 'value')
  assert.equal(age(15).kind, 'value')
  const old = age(16)
  assert.equal(old.kind, 'old')
  assert.equal(old.text, '50 % · resets 14:20 · read 16 min ago')
  assert.equal(old.pct, 50)
})

test('a page open past the reset shows reset, no value and no bar', () => {
  const v = view(val('90'), at(7, 14, 20)).five_hour
  assert.deepEqual(v, { kind: 'reset', text: 'window reset, waiting for a new reading', short: 'reset', level: 'normal' })
  assert.equal(view(val('90', { read_at: at(7, 14, 18) }), at(7, 14, 19)).five_hour.kind, 'value')
  assert.equal(view({ kind: 'reset', resets_at: at(7, 9, 0) }).five_hour.kind, 'reset')
})

test('unavailable gives the reason, no bar, no percentage', () => {
  const v = view({ kind: 'unavailable', reason: 'no session has reported yet' }).five_hour
  assert.deepEqual(v, { kind: 'unavailable', text: 'unavailable: no session has reported yet', short: 'unavailable', level: 'normal' })
  assert.equal(view({ kind: 'unavailable' }).five_hour.text, 'unavailable: no reading yet')
})

test('a reset on another day names the weekday', () => {
  assert.equal(resetTime(at(8, 9, 5), NOW), 'Tue 09:05')
  assert.equal(resetTime(at(7, 23, 59), NOW), '23:59')
  assert.equal(view(val('10', { resets_at: at(8, 9, 5) })).five_hour.text, '10 % · resets Tue 09:05')
})

test('malformed data degrades to unavailable and never throws', () => {
  const cannot = { kind: 'unavailable', text: 'cannot read the usage', short: 'cannot read', level: 'normal' }
  for (const g of [null, 'x', 7, {}, { kind: 'value' }, val('abc'), val('101'), val('-1'), val(''), val('50', { resets_at: 'soon' }), val('50', { read_at: undefined }), { ...val('50'), pct: 50 }]) {
    assert.deepEqual(view(g).five_hour, cannot, JSON.stringify(g))
  }
  assert.deepEqual(usageView({}, NOW), { five_hour: cannot, seven_day: cannot, alerts: [] })
})

test('alerts: live ones with their words, past or malformed ones dropped', () => {
  const live = { window: 'five_hour', pct: '82.5', resets_at: at(7, 14, 20), at: NOW }
  const a = view(val('82.5'), NOW, [live, { ...live, resets_at: NOW }, { ...live, pct: 'x' }, { pct: '90' }]).alerts
  assert.deepEqual(a, [{ key: String(at(7, 14, 20)), text: '5-hour usage reached 82.5 %: sessions may stop at the limit. It resets 14:20.' }])
})

test('the overview says how many sessions the limit blocks, and nothing at 0 or on bad data', () => {
  assert.equal(blockedText({ blocked: 2 }), '2 blocked by the usage limit')
  assert.equal(blockedText({ blocked: 1 }), '1 blocked by the usage limit')
  assert.equal(blockedText({ blocked: 0 }), undefined)
  assert.equal(blockedText({ blocked: -1 }), undefined)
  assert.equal(blockedText({ blocked: '2' }), undefined)
  assert.equal(blockedText({}), undefined)
})

test('the quota mode comes from the engine and is shown as a word and a tone', () => {
  const m = (mode: unknown) => usageView({ gauges: {}, alerts: [], mode }, NOW).mode
  const w = (id: string) => { const { hint, ...rest } = m(id)!; return { ...rest, hint: hint.split(':')[0] } }
  assert.deepEqual(w('normal'), { id: 'normal', label: 'Normal', tone: 'ok', hint: 'Normal' })
  assert.deepEqual(w('economy'), { id: 'economy', label: 'Economy', tone: 'warn', hint: 'Economy' })
  assert.deepEqual(w('reserve'), { id: 'reserve', label: 'Reserve', tone: 'crit', hint: 'Reserve' })
  assert.match(m('economy')!.hint, /75 %/)
  assert.match(m('reserve')!.hint, /90 %/)
  assert.equal(m('turbo'), undefined)
  assert.equal(usageView({ gauges: {}, alerts: [] }, NOW).mode, undefined)
})

test('windowHint names the window and explains "old"', () => {
  const v = { kind: 'old', text: '', short: '', level: 'normal' } as const
  assert.match(windowHint('five_hour', v), /^The 5-hour window:.*"old": the last reading is more than 15 minutes old/)
  assert.match(windowHint('seven_day', { ...v, kind: 'value' }), /^The 7-day window: usage of the weekly limit\. Percentage used/)
})
