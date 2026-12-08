// The real-or-greyed decision and the Touch ID chip. Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { availability, catalogueOf, DAY_NEEDS, GREYED, modulesOf, TIMELINE_NEEDS, WEEK_NEEDS } from './greyed.ts'
import { chipText, originNote, toPresence } from './presence.ts'

const cat = catalogueOf({ actions: [{ name: 'plan.list' }, { name: 'agents.session.list' }, { bad: 1 }] })

test('a part is real only when the catalogue offers every action it needs', () => {
  assert.deepEqual(availability(cat, ['plan.list']), { real: true })
  assert.deepEqual(availability(cat, ['plan.list', 'plan.move']), { real: false, missing: ['plan.move'] })
  assert.deepEqual(availability(cat, []), { real: true })
})

const mods = modulesOf({ modules: [{ id: 'agents', enabled: false }, { id: 'plan', enabled: true }] })

test('a missing action of an off module of the build says module off (ST-65)', () => {
  assert.deepEqual(availability(cat, ['agents.gesture.list'], mods), { real: false, missing: ['agents.gesture.list'], moduleOff: 'agents' })
})

test('a missing action of an on module, or of a module not in the build, is not built (ST-65)', () => {
  assert.deepEqual(availability(cat, ['plan.move'], mods), { real: false, missing: ['plan.move'] })
  assert.deepEqual(availability(cat, ['nope.x'], mods), { real: false, missing: ['nope.x'] })
})

test('an unread catalogue or module list gives no module-off reason (ST-65)', () => {
  assert.deepEqual(availability(null, ['agents.gesture.list'], mods), { real: false, missing: ['agents.gesture.list'] })
  assert.deepEqual(availability(cat, ['agents.gesture.list'], null), { real: false, missing: ['agents.gesture.list'] })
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

test('each week control greys alone when the server lacks its action', () => {
  const all = ['plan.week', 'plan.week.apply', 'plan.block.list', 'plan.block.set', 'plan.block.remove']
  assert.deepEqual(availability(new Set(all), [...WEEK_NEEDS.view, ...WEEK_NEEDS.apply]), { real: true })
  const without = (a: string) => new Set(all.filter((x) => x !== a))
  assert.deepEqual(availability(without('plan.week'), WEEK_NEEDS.view), { real: false, missing: ['plan.week'] })
  assert.deepEqual(availability(without('plan.week.apply'), WEEK_NEEDS.apply), { real: false, missing: ['plan.week.apply'] })
  assert.deepEqual(availability(without('plan.block.list'), WEEK_NEEDS.blockList), { real: false, missing: ['plan.block.list'] })
  assert.deepEqual(availability(without('plan.block.set'), WEEK_NEEDS.blockSet), { real: false, missing: ['plan.block.set'] })
  assert.deepEqual(availability(without('plan.block.remove'), WEEK_NEEDS.blockRemove), { real: false, missing: ['plan.block.remove'] })
  assert.deepEqual(availability(without('plan.block.set'), WEEK_NEEDS.blockRemove), { real: true })
})

test('the timeline is real only with plan.day.timeline', () => {
  assert.deepEqual(availability(new Set(['plan.day.timeline']), [...TIMELINE_NEEDS]), { real: true })
  assert.deepEqual(availability(new Set(['plan.day']), [...TIMELINE_NEEDS]), { real: false, missing: ['plan.day.timeline'] })
})

test('each day control greys alone when the server lacks its action', () => {
  const all = ['plan.arbitrate', 'plan.arbitrate.apply', 'arbitre.item.answer']
  const without = (a: string) => new Set(all.filter((x) => x !== a))
  assert.deepEqual(availability(new Set(all), [...DAY_NEEDS.apply, ...DAY_NEEDS.answer]), { real: true })
  assert.deepEqual(availability(without('plan.arbitrate'), DAY_NEEDS.view), { real: false, missing: ['plan.arbitrate'] })
  assert.deepEqual(availability(without('plan.arbitrate.apply'), DAY_NEEDS.apply), { real: false, missing: ['plan.arbitrate.apply'] })
  assert.deepEqual(availability(without('arbitre.item.answer'), DAY_NEEDS.answer), { real: false, missing: ['arbitre.item.answer'] })
  assert.deepEqual(availability(without('arbitre.item.answer'), DAY_NEEDS.apply), { real: true })
  assert.deepEqual(availability(without('plan.arbitrate.apply'), DAY_NEEDS.view), { real: true })
})

test('the catalogue also names the inputs of an action, so a missing input greys its control', () => {
  const c = catalogueOf({ actions: [{ name: 'plan.add', inputs: ['title', 'project'] }, { name: 'plan.edit', inputs: ['id'] }] })
  assert.equal(availability(c, ['plan.add.project']).real, true)
  assert.deepEqual(availability(c, ['plan.edit.project']), { real: false, missing: ['plan.edit.project'] })
})
