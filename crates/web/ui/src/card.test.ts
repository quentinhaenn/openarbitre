// The API client mapping: show data to card, card to pilot call, refusal sentences. Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { parse, UNEXPECTED, type Obj } from './api.ts'
import { folder, goPlan, levelOf, outcomeLine, pilotCall, prOf, rowVerb, sentence, toCard, withExtras } from './card.ts'

const show = (extra: Obj = {}): Obj => ({
  id: 'g1', title: 'Deploy it', form: 'authorize', state: 'waiting', playable: true, verified: true, critical: false,
  fingerprint: 'fp1', modified_at: 100, command: 'deploy.sh', scope: 'merge', target: 'prod-eu', blockers: [],
  objects: [{ kind: 'code_review', locator: 'o/r#7', seen_version: '7' }], options: [], steps: [], ...extra,
})

test('a waiting authorize card offers go, send back and done', () => {
  const c = toCard(show())!
  assert.deepEqual(c.actions.map((a) => a.t), ['go', 'sendBack', 'done'])
  assert.equal(c.mainVersion, 7)
  assert.equal(c.confirmText, 'prod-eu')
})

test('a waiting request that is not playable is blocked and offers nothing', () => {
  const c = toCard(show({ playable: false, blockers: ['g0', 'unknown'] }))!
  assert.equal(c.state, 'blocked')
  assert.deepEqual(c.actions, [])
  assert.equal(c.status, 'Blocked by: g0, unknown (source unreachable)')
})

test('a decision offers its options then send back; by hand offers done then send back', () => {
  const d = toCard(show({ form: 'decision', options: [{ key: 'a', label: '1 point' }, { key: 'b', label: '3 points' }] }))!
  assert.deepEqual(d.actions, [{ t: 'choose', key: 'a', label: '1 point' }, { t: 'choose', key: 'b', label: '3 points' }, { t: 'sendBack' }])
  assert.deepEqual(toCard(show({ form: 'by_hand' }))!.actions.map((a) => a.t), ['done', 'sendBack'])
})

test('a stale card can only be sent back and says why', () => {
  const c = toCard(show({ state: 'stale', stale_reason: 'merged', stale_instruction: 're-check' }))!
  assert.deepEqual(c.actions.map((a) => a.t), ['sendBack'])
  assert.equal(c.status, 'Source changed (merged): re-check')
})

test('data that is not a gesture card is refused, not guessed', () => {
  assert.equal(toCard({ id: 'x' }), null)
  assert.equal(toCard(show({ form: 'chat' })), null)
  assert.equal(toCard(show({ modified_at: undefined })), null)
})

test('the pilot call carries the fingerprint and the version as displayed', () => {
  const c = toCard(show())!
  assert.deepEqual(pilotCall(c, { t: 'go' }), {
    name: 'agents.gesture.grant',
    body: { input: { id: 'g1', fingerprint: 'fp1' }, seen: { fingerprint: 'fp1', version: 7 } },
  })
  assert.deepEqual(pilotCall(c, { t: 'sendBack' }, 'not now').body.input, { id: 'g1', note: 'not now' })
  assert.deepEqual(pilotCall(c, { t: 'sendBack' }).body.input, { id: 'g1' })
  assert.deepEqual(pilotCall(c, { t: 'choose', key: 'b', label: 'x' }), { name: 'arbitre.item.choose', body: { input: { id: 'g1', option: 'b' }, seen: { fingerprint: 'fp1', version: 7 } } })
})

test('a production go must be typed with the target, else the object, else it is refused', () => {
  assert.deepEqual(goPlan(toCard(show({ scope: 'production' }))!), { t: 'confirm', text: 'prod-eu' })
  assert.deepEqual(goPlan(toCard(show({ scope: 'production', target: '' }))!), { t: 'confirm', text: 'o/r#7' })
  assert.deepEqual(goPlan(toCard(show({ scope: 'production', target: '', objects: [] }))!), { t: 'unnameable' })
  assert.deepEqual(goPlan(toCard(show())!), { t: 'direct' })
})

test('extras are added only when present', () => {
  assert.deepEqual(withExtras({ a: 1 }), { a: 1 })
  assert.deepEqual(withExtras({ a: 1 }, 'prod', { s: 'x' }), { a: 1, confirm: 'prod', proof: { s: 'x' } })
})

test('the level badge says what kind of request it is; critical wins', () => {
  assert.equal(levelOf({ kind: 'authorize', scope: 'production', critical: true }).label, 'Critical · Touch ID')
  assert.equal(levelOf({ kind: 'authorize', scope: 'production', critical: false }).label, 'Live product')
  assert.equal(levelOf({ kind: 'by_hand', scope: undefined, critical: false }).label, 'By hand')
  assert.equal(levelOf({ kind: 'authorize', scope: 'preprod', critical: false }).label, 'Test environment')
})

test('refusals read as plain sentences; an unknown id prints the server message', () => {
  assert.equal(sentence('presence_required', ''), 'Refused: open the Touch ID window first.')
  assert.equal(sentence('production_too_recent', '12 s left'), 'Refused: this production change is too recent; wait. 12 s left')
  assert.equal(sentence('gesture_changed', 'ignored'), 'Refused: the agent changed this request; read it again.')
  assert.equal(sentence('weird_id', 'because'), 'Refused: because')
})

test('result documents: data, refusal, and anything else', () => {
  assert.deepEqual(parse('{"data":{"a":1},"format":1,"ok":true}'), { ok: true, data: { a: 1 } })
  assert.deepEqual(parse('{"error":{"id":"x","message":"m"},"ok":false}'), { ok: false, id: 'x', message: 'm' })
  assert.deepEqual(parse('<html>'), { ok: false, id: 'unexpected', message: UNEXPECTED })
  assert.deepEqual(outcomeLine(parse('{"data":{"changed":false},"ok":true}')), { ok: true, text: 'Already answered.' })
  assert.deepEqual(outcomeLine(parse('{"data":{},"ok":true}')), { ok: true, text: 'Done.' })
})

test('a row authorizes by itself only for a plain authorize; everything else opens the panel', () => {
  const v = (extra: Obj) => rowVerb(toCard(show(extra))!)
  assert.equal(v({ scope: 'preprod' }), 'Authorize')
  assert.equal(v({ scope: 'merge' }), 'Review')
  assert.equal(v({ scope: 'production' }), 'Review')
  assert.equal(v({ scope: 'preprod', critical: true }), 'Review')
  assert.equal(v({ scope: 'preprod', state: 'authorized' }), 'Review')
  assert.equal(v({ form: 'by_hand' }), 'Open')
  assert.equal(v({ state: 'stale' }), 'Re-check')
})

test('a pull request link is built only from a clean owner/repo#number', () => {
  const o = (locator: string) => prOf({ objects: [{ kind: 'code_review', locator }] })
  assert.deepEqual(o('acme/bulq-app#212'), { repo: 'acme/bulq-app', n: '212' })
  assert.equal(o('../evil/x#1'), null)
  assert.equal(o('a/b?x=1#2'), null)
  assert.equal(o('acme/bulq-app#12a'), null)
  assert.equal(prOf({ objects: [{ kind: 'ci_run', locator: 'a/b#1' }] }), null)
})

test('the working copy shows as its last folder', () => {
  assert.equal(folder('/x/demo/bulq-app/'), 'bulq-app')
  assert.equal(folder(undefined), undefined)
})
