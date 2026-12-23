// The API client mapping: show data to card, card to pilot call, refusal sentences. Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { parse, UNEXPECTED, UNKNOWN_OUTCOME, type Obj, type Result } from './api.ts'
import { canReread, clearIf, lineMs, closeAsk, closeLabel, isPinned, subsCount, subsOpen, byDeferral, deferChoices, deferredLine, isDeferred, DISMISS_NOTE, liveCheck, folder, goPlan, levelOf, outcomeLine, pilotCall as pilotCallOrNull, noVersionSentence, prOf, rowVerb, sentence, toCard, withExtras } from './card.ts'

const pilotCall = (...a: Parameters<typeof pilotCallOrNull>) => pilotCallOrNull(...a)!

const show = (extra: Obj = {}): Obj => ({
  id: 'g1', title: 'Deploy it', form: 'authorize', state: 'waiting', playable: true, verified: true, critical: false,
  fingerprint: 'fp1', modified_at: 100, command: 'deploy.sh', scope: 'merge', target: 'prod-eu', blockers: [], target_branch: 'main', head: 'abc1234def',
  objects: [{ kind: 'code_review', locator: 'o/r#7', seen_version: '7' }], options: [], steps: [], ...extra,
})

test('a deferral is read from show and sent as a pilot call with the usual seen', () => {
  assert.equal(toCard(show())!.deferredUntil, undefined)
  const c = toCard(show({ deferred_until: 5000 }))!
  assert.equal(c.deferredUntil, 5000)
  assert.deepEqual(pilotCall(c, { t: 'defer', minutes: 60 }), { name: 'agents.gesture.defer', body: { input: { id: 'g1', minutes: 60 }, seen: { fingerprint: 'fp1', version: '7' } } })
  assert.deepEqual(c.actions.map((a) => a.t), ['go', 'sendBack', 'done'], 'the state and its actions are unchanged')
})

test('deferred means still ahead: equal is not deferred, and a passed time is not', () => {
  const at = (n?: number) => ({ deferredUntil: n })
  assert.equal(isDeferred(at(1001), 1000), true)
  assert.equal(isDeferred(at(1000), 1000), false)
  assert.equal(isDeferred(at(999), 1000), false)
  assert.equal(isDeferred(at(), 1000), false)
})

test('deferred cards go below the others, each group keeping its order, and come back when the time passes', () => {
  const l = [{ id: 'a', deferredUntil: 2000 }, { id: 'b' }, { id: 'c', deferredUntil: 500 }, { id: 'd', deferredUntil: 3000 }, { id: 'e' }]
  assert.deepEqual(byDeferral(l, 1000).map((c) => c.id), ['b', 'c', 'e', 'a', 'd'])
  assert.deepEqual(byDeferral(l, 2500).map((c) => c.id), ['a', 'b', 'c', 'e', 'd'])
  assert.deepEqual(byDeferral(l, 5000).map((c) => c.id), ['a', 'b', 'c', 'd', 'e'])
})

test('the line says when the request comes back', () => {
  assert.equal(deferredLine({ deferredUntil: 14 * 3600000 + 2 * 60000 }), 'Reminds you at 14:02 UTC')
})

test('the choices: an hour, this afternoon only before noon, tomorrow at 9', () => {
  assert.deepEqual(deferChoices(new Date(2026, 11, 7, 10, 30)), [
    { label: 'in 1 hour', minutes: 60 },
    { label: 'this afternoon', minutes: 210 },
    { label: 'tomorrow', minutes: 1350 },
  ])
  assert.deepEqual(deferChoices(new Date(2026, 11, 7, 12, 0)), [
    { label: 'in 1 hour', minutes: 60 },
    { label: 'tomorrow', minutes: 1260 },
  ])
  assert.deepEqual(deferChoices(new Date(2026, 11, 7, 11, 59, 30)).map((d) => d.label), ['in 1 hour', 'this afternoon', 'tomorrow'])
  assert.equal(deferChoices(new Date(2026, 11, 7, 23, 0)).at(-1)!.minutes, 600)
})

test('a waiting authorize card offers go, send back and done', () => {
  const c = toCard(show())!
  assert.deepEqual(c.actions.map((a) => a.t), ['go', 'sendBack', 'done'])
  assert.equal(c.mainVersion, '7')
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

test('ST-37 a request whose work item or project changed says so, not that its source moved', () => {
  const c = toCard(show({ state: 'stale', stale_reason: 'origin_changed', stale_instruction: 'deposit it again' }))!
  assert.equal(c.status, 'Its work item or project changed: deposit it again')
  assert.equal(sentence('gesture_revision_stale', 'why'), 'Refused: the working copy, the work item, the project or the pull request of this request changed. why')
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
    body: { input: { id: 'g1', fingerprint: 'fp1', target_branch: 'main', head: 'abc1234def' }, seen: { fingerprint: 'fp1', version: '7' } },
  })
  assert.deepEqual(pilotCall(c, { t: 'sendBack' }, 'not now').body.input, { id: 'g1', note: 'not now' })
  assert.deepEqual(pilotCall(c, { t: 'sendBack' }).body.input, { id: 'g1' })
  assert.deepEqual(pilotCall(c, { t: 'choose', key: 'b', label: 'x' }), { name: 'anvil.item.choose', body: { input: { id: 'g1', option: 'b' }, seen: { fingerprint: 'fp1', version: '7' } } })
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
  assert.equal(sentence('presence_secret', ''), 'Refused: this page has no Touch ID session (it was reloaded, or the window was reopened elsewhere); open the window again with Touch ID.')
  assert.equal(sentence('production_too_recent', '12 s left'), 'Refused: this production change is too recent; wait. 12 s left')
  assert.equal(sentence('gesture_changed', 'it is at bbb'), 'Refused: this request or its pull request changed since you saw it; read it again. it is at bbb')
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
const T = 62_640_000
const out = (o: Obj) => ({ outcome: { result: 'failure', at: T, copy_changed: false, ...o } })
const ran = (extra: Obj) => toCard(show(extra))!

test('a run in progress says running; a lost one is unknown with no go', () => {
  const r = ran({ state: 'executing', executing_since: T })
  assert.deepEqual([r.run, r.status], ['running', 'Running since 17:24 UTC'])
  const l = ran({ state: 'executing', executing_since: T, run_lost: true })
  assert.equal(l.run, 'unknown')
  assert.match(l.status!, /^Outcome unknown since 17:24 UTC: the executor lost contact\./)
  assert.equal(l.unknownLine, 'Outcome unknown, do not retry · the executor lost contact · since 17:24 UTC')
  assert.equal(rowVerb(l), 'Check live state')
})

test('a failed run keeps the go and says so; a critical one says it was used up', () => {
  const kept = ran({ state: 'authorized', authorized_at: T - 1, ...out({ code: 2, cause: 'exited' }) })
  assert.equal(kept.run, 'failed')
  assert.equal(kept.status, 'Run failed (exit 2) at 17:24 UTC. The go still stands; withdraw it to stop a retry.')
  assert.deepEqual(kept.actions.map((a) => a.t), ['withdraw', 'sendBack'])
  const used = ran({ state: 'waiting', ...out({ code: 3 }) })
  assert.equal(used.status, 'Run failed (exit 3) at 17:24 UTC. The go was used up.')
  assert.deepEqual(used.actions.map((a) => a.t), ['go', 'sendBack', 'done'])
  assert.equal(ran({ state: 'authorized', authorized_at: T - 1, ...out({}) }).status!.startsWith('Run failed (ended by a signal) at 17:24 UTC.'), true)
})

test('a newer go hides the older outcome, and the boundary shows it', () => {
  const newer = ran({ state: 'authorized', authorized_at: T + 1, ...out({ code: 2 }) })
  assert.deepEqual([newer.run, newer.status], [undefined, 'Authorized at 17:24 UTC'])
  assert.equal(ran({ state: 'authorized', authorized_at: T, ...out({ code: 2 }) }).run, 'failed')
})

test('success reads as ran; an old failure on a done request is not shown; never run shows none', () => {
  assert.equal(ran({ state: 'done', ...out({ result: 'success' }) }).status, 'Ran successfully at 17:24 UTC.')
  assert.deepEqual([ran({ state: 'done', ...out({ code: 1 }) }).run, ran({ state: 'done' }).status], [undefined, 'Done'])
  assert.equal(ran({}).run, undefined)
})

test('unknown outcome: no done; Authorize only once the go is withdrawn (waiting), never while it stands', () => {
  const t = ran({ state: 'waiting', ...out({ result: 'unknown', cause: 'timeout' }) })
  assert.equal(t.run, 'unknown')
  assert.deepEqual(t.actions.map((a) => a.t), ['go', 'sendBack'])
  assert.match(t.unknownLine!, /the run passed its time limit · since 17:24 UTC$/)
  assert.match(t.status!, /running it again could repeat it/)
  const a = ran({ state: 'authorized', authorized_at: T - 1, ...out({ result: 'unknown', cause: 'interrupted' }) })
  assert.deepEqual(a.actions.map((x) => x.t), ['withdraw', 'sendBack'])
  assert.match(a.unknownLine!, /you stopped it/)
  assert.match(a.status!, /The server refuses a re-run while this go stands/)
  assert.match(ran({ state: 'authorized', authorized_at: T - 1, ...out({ result: 'unknown' }) }).unknownLine!, /the executor could not tell/)
})

test('a stale request after a run keeps the stale rendering and offers no go', () => {
  const c = ran({ state: 'stale', stale_reason: 'merged', stale_instruction: 're-check', ...out({ code: 2 }) })
  assert.deepEqual([c.run, c.status], [undefined, 'Source changed (merged): re-check'])
  assert.deepEqual(c.actions.map((a) => a.t), ['sendBack'])
})

test('an unreadable or odd outcome shows nothing', () => {
  assert.equal(ran({ state: 'authorized', outcome: { result: 'maybe', at: T } }).run, undefined)
  assert.equal(ran({ state: 'authorized', outcome: { at: T } }).run, undefined)
})
test('check live state settles runs, re-reads sources when offered, and nothing else', async () => {
  const ok: Result = { ok: true, data: {} }
  const calls: string[] = []
  const call = async (a: string) => (calls.push(a), ok)
  await liveCheck(call, () => true)
  assert.deepEqual(calls, ['agents.exec.recover', 'anvil.source.refresh'])
  calls.length = 0
  await liveCheck(call, () => false)
  assert.deepEqual(calls, ['agents.exec.recover'])
  calls.length = 0
  const refused: Result = { ok: false, id: 'storage_unavailable', message: 'x' }
  assert.equal(await liveCheck(async (a) => (calls.push(a), refused), () => true), refused)
  assert.deepEqual(calls, ['agents.exec.recover'])
})
test('a lost run with no recorded start drops the "since" part, nowhere an empty time', () => {
  const c = ran({ state: 'executing', run_lost: true })
  assert.equal(c.run, 'unknown')
  assert.equal(c.unknownLine, 'Outcome unknown, do not retry · the executor lost contact')
  assert.match(c.status!, /^Outcome unknown: the executor lost contact\./)
})

test('Dismiss on a stale request is a send-back carrying a one-line note the server accepts', () => {
  assert.ok(DISMISS_NOTE.length <= 200 && !/[\r\n]/.test(DISMISS_NOTE))
  const c = ran({ state: 'stale', stale_reason: 'merged', stale_instruction: 're-check' })
  assert.deepEqual(pilotCall(c, { t: 'sendBack' }, DISMISS_NOTE).body.input, { id: 'g1', note: 'Dismissed by the pilot: it is out of date.' })
})

test('the session id of the request is carried for Ask the session to check', () => {
  assert.equal(ran({ session: 's1' }).session, 's1')
  assert.equal(ran({}).session, '')
})

test('why and sub-steps are read from show; a card without them has none', () => {
  const none = toCard(show())!
  assert.equal(none.why, undefined)
  assert.deepEqual(none.subs, [])
  const c = toCard(show({ why: '<b>x</b> needs main', subs: [{ text: 'a', done: true }, { text: 'b', done: false }, { done: true }] }))!
  assert.equal(c.why, '<b>x</b> needs main')
  assert.deepEqual(c.subs, [{ text: 'a', done: true }, { text: 'b', done: false }])
  assert.equal(toCard(show({ why: '' }))!.why, undefined)
})

test('tick and add are pilot calls with the usual seen', () => {
  const c = toCard(show())!
  assert.deepEqual(pilotCall(c, { t: 'tick', index: 2, on: false }), { name: 'agents.gesture.tick', body: { input: { id: 'g1', index: 2, untick: true }, seen: { fingerprint: 'fp1', version: '7' } } })
  assert.deepEqual(pilotCall(c, { t: 'subAdd', text: 'more' }).body.input, { id: 'g1', text: 'more' })
  assert.equal(pilotCall(c, { t: 'subAdd', text: 'more' }).name, 'agents.gesture.sub-add')
})

test('pinned while sub-steps are open and the request is open; progress counts the ticks', () => {
  const subs = (...d: boolean[]) => d.map((done, i) => ({ text: `s${i}`, done }))
  assert.deepEqual(subsCount({ subs: subs(true, false, true) }), { done: 2, total: 3 })
  assert.equal(isPinned({ state: 'waiting', subs: subs(true, false) }), true)
  assert.equal(isPinned({ state: 'waiting', subs: subs(true, true) }), false, 'all ticked')
  assert.equal(isPinned({ state: 'waiting', subs: [] }), false, 'no sub-step')
  assert.equal(isPinned({ state: 'done', subs: subs(false) }), false, 'closed')
  assert.equal(subsOpen({ state: 'authorized' }), true)
  assert.equal(subsOpen({ state: 'sent_back' }), false)
})

test('closing asks while sub-steps are open; the last tick only renames the button', () => {
  const subs = (...d: boolean[]) => d.map((done, i) => ({ text: `s${i}`, done }))
  assert.equal(closeAsk({ subs: subs(true, false, false, true) }), '2 sub-steps not ticked. Close anyway?')
  assert.equal(closeAsk({ subs: subs(false) }), '1 sub-step not ticked. Close anyway?')
  assert.equal(closeAsk({ subs: subs(true, true) }), null)
  assert.equal(closeAsk({ subs: [] }), null)
  assert.equal(closeLabel({ subs: subs(true, false) }), 'Close')
  assert.equal(closeLabel({ subs: subs(true, true) }), 'Complete and close')
  assert.equal(closeLabel({ subs: [] }), 'Close')
})

test('a missing gh tells the pilot what to do', () => {
  assert.match(sentence('login_gh_missing', 'gh cannot be run'), /brew install gh.*anvil serve install/)
})

const withVersion = (v: string) => toCard(show({ objects: [{ kind: 'pr', locator: 'l', seen_version: v }] }))!

test('a_huge_version_is_kept_exactly', () => {
  const c = withVersion('18446744073709551615')
  assert.equal(pilotCall(c, { t: 'done' }).body.seen.version, '18446744073709551615')
})

test('a_small_version_stays_a_string', () => {
  assert.equal(pilotCall(withVersion('7'), { t: 'done' }).body.seen.version, '7')
})

test('a_non_numeric_version_is_dropped', () => {
  assert.deepEqual(pilotCall(withVersion('abc'), { t: 'done' }).body.seen, { fingerprint: 'fp1' })
})

test('no_number_applied_to_versions', () => {
  assert.equal(typeof withVersion('18446744073709551615').mainVersion, 'string')
})

test('a_card_without_fingerprint_sends_nothing', () => {
  const c = toCard(show({ fingerprint: '' }))!
  for (const a of [{ t: 'done' }, { t: 'go' }, { t: 'choose', key: 'a', label: 'A' }] as const) assert.equal(pilotCallOrNull(c, a), null)
  assert.equal(pilotCallOrNull(toCard(show({ fingerprint: undefined }))!, { t: 'done' }), null)
})

test('refusal_sentence_is_stable', () => {
  assert.equal(noVersionSentence, 'This request has no version to confirm: reload.')
})

test('ST-214 RG-04 an unknown outcome is said alone, never as a refusal', () => {
  for (const s of [sentence('unreachable', 'x'), outcomeLine({ ok: false, id: 'unreachable', message: 'x' }).text]) assert.equal(s, UNKNOWN_OUTCOME)
  assert.equal(sentence('pr_merge_unconfirmed', 'x'), 'The merge may or may not have happened: refresh the list before trying again.')
  for (const s of [UNKNOWN_OUTCOME, sentence('pr_merge_unconfirmed', '')]) assert.doesNotMatch(s, /nothing was sent|refused|failed|not applied/i)
})
test('ST-214 RG-04 what the page itself says is not a refusal of the server', () => {
  assert.equal(sentence('touch_id', 'Touch ID did not complete: NotAllowedError'), 'Touch ID did not complete: NotAllowedError')
  assert.equal(sentence('enrol', 'Enrolment did not complete: x'), 'Enrolment did not complete: x')
  assert.equal(sentence('unexpected', 'The server answered something'), 'The server answered something')
  assert.equal(sentence('rev_stale_or_other', 'moved'), 'Refused: moved')
})
test('ST-214 RG-08 a line that says unknown stays longer', () => {
  assert.equal(lineMs(UNKNOWN_OUTCOME), 20_000)
  assert.equal(lineMs(`k1: ${UNKNOWN_OUTCOME}`), 20_000)
  for (const doubt of ['The merge may or may not have happened: refresh the list before trying again.', 'Refused: x; the session may be running', 'A session started, but marking the item is not confirmed.']) assert.equal(lineMs(doubt), 20_000)
  assert.equal(lineMs('Done.'), 6_000)
  assert.equal(lineMs('Refused: this request moved since you read it.'), 6_000)
})
test('ST-214 RG-12 a field is emptied only when it still holds what was sent', () => {
  assert.equal(clearIf('sent')('sent'), '')
  assert.equal(clearIf('sent')('typed meanwhile'), 'typed meanwhile')
})
test('ST-214 RG-20 a live check whose second answer is not good says so', async () => {
  const lost: Result = { ok: false, id: 'unreachable', message: UNKNOWN_OUTCOME }
  assert.equal(await liveCheck(async (a) => (a === 'anvil.source.refresh' ? lost : { ok: true, data: {} }), () => true), lost)
})

// ---- the merge of a pull request (ST-208 N-a, T-d, T-f) ----

test('a merge go sends back the branch and the head displayed; another go sends neither', () => {
  const sent = (o: Obj) => pilotCall(toCard(show(o))!, { t: 'go' }).body.input
  assert.deepEqual(sent({}), { id: 'g1', fingerprint: 'fp1', target_branch: 'main', head: 'abc1234def' })
  assert.deepEqual(sent({ target_branch: 'release', head: 'ffff' }), { id: 'g1', fingerprint: 'fp1', target_branch: 'release', head: 'ffff' })
  assert.deepEqual(sent({ scope: 'production' }), { id: 'g1', fingerprint: 'fp1' })
})

test('a merge whose branch or head is unknown cannot be authorized, and says why', () => {
  const why = 'This pull request is not in the last refresh, so its commit and its target branch are unknown. Refresh the pull requests, then authorize. If it is still missing, it is closed or not in your lists: send the request back.'
  for (const o of [{ target_branch: undefined }, { head: undefined }, { head: '' }]) {
    const c = toCard(show(o))!
    assert.equal(c.goLocked, why)
    assert.deepEqual(c.actions.map((a) => a.t), ['sendBack', 'done'])
    assert.equal(pilotCallOrNull(c, { t: 'go' }), null)
    assert.notEqual(pilotCallOrNull(c, { t: 'sendBack' }), null)
  }
  assert.equal(toCard(show())!.goLocked, undefined)
  assert.equal(toCard(show({ scope: 'production', head: undefined }))!.goLocked, undefined)
})

test('a merge that waits for a go can be read again from GitHub before it', () => {
  assert.equal(canReread(toCard(show())!), true)
  assert.equal(canReread(toCard(show({ head: undefined }))!), true)
  assert.equal(canReread(toCard(show({ state: 'stale', stale_reason: 'pr_head_moved' }))!), true)
  assert.equal(canReread(toCard(show({ state: 'authorized' }))!), false)
  assert.equal(canReread(toCard(show({ scope: 'production' }))!), false)
})

test('a go cleared because the pull request moved can be given again from the card', () => {
  for (const stale_reason of ['target_moved', 'pr_head_moved']) {
    const o = { state: 'stale', stale_reason, stale_instruction: 'wait for the pilot' }
    const c = toCard(show(o))!
    assert.deepEqual(c.actions.map((a) => a.t), ['go', 'sendBack'])
    assert.equal(c.status, 'The pull request moved after your go, so nothing was merged. Read what it is now, then authorize it again.')
    assert.equal(rowVerb(c), 'Review')
    assert.deepEqual(toCard(show({ ...o, head: undefined }))!.actions.map((a) => a.t), ['sendBack'])
  }
  const other = toCard(show({ state: 'stale', stale_reason: 'head_moved', stale_instruction: 'deposit again' }))!
  assert.deepEqual(other.actions.map((a) => a.t), ['sendBack'], 'the working copy moved: only a new deposit helps')
  assert.equal(rowVerb(other), 'Re-check')
})

test('the refusal of a merge that carries a command says what to do', () => {
  assert.equal(sentence('merge_not_pinned', 'x'), 'Refused: this merge carries its own command, which Anvil no longer runs. Send it back: its agent asks again with the pull request only.')
})
