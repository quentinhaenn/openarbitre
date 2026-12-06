// The real-or-greyed decision and the Touch ID chip. Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { availability, catalogueOf, GREYED } from './greyed.ts'
import { chipText, originNote, toPresence } from './presence.ts'

const cat = catalogueOf({ actions: [{ name: 'plan.list' }, { name: 'agents.session.list' }, { bad: 1 }] })

test('a part is real only when the catalogue offers every action it needs', () => {
  assert.deepEqual(availability(cat, ['plan.list']), { real: true })
  assert.deepEqual(availability(cat, ['plan.list', 'plan.move']), { real: false, missing: ['plan.move'] })
  assert.deepEqual(availability(cat, []), { real: true })
})

test('an unread catalogue greys everything', () => {
  assert.deepEqual(availability(null, ['plan.list']), { real: false, missing: ['plan.list'] })
})

test('every greyed part names the story or says there is none', () => {
  for (const [id, g] of Object.entries(GREYED)) assert.match(g.story, /ST-\d+|no story yet|after the V1/, id)
})

test('the chip shows the time left, rounded up, and why a window closed', () => {
  const p = toPresence({ authenticators: [{ id: 'k', label: 'Touch ID' }], open: true, remaining_s: 840, minutes: 15 })!
  assert.equal(chipText(p), 'Touch ID window · 14 min')
  assert.equal(chipText({ ...p, remainingS: 45 }), 'Touch ID window · 45 s')
  assert.equal(chipText({ ...p, remainingS: 61 }), 'Touch ID window · 2 min')
  assert.equal(chipText({ ...p, open: false, reason: 'screen_locked' }), 'Touch ID window closed: the screen was locked')
  assert.equal(chipText({ ...p, open: false }), 'Touch ID window closed')
  assert.equal(toPresence({}), null)
})

test('proofs only work at localhost', () => {
  assert.equal(originNote('http://localhost:8406'), null)
  assert.match(originNote('http://127.0.0.1:8406')!, /http:\/\/localhost:8406/)
  assert.match(originNote('')!, /8406/)
})
