import assert from 'node:assert/strict'
import { test } from 'node:test'
import type { Obj } from './api.ts'
import { acceptWaits, checksRow, freshWords, gateOf, linkDecisions, mergeHereOff, mergeRow, recordedWords, rulesOf, rulesRow, unjudgedWords, unlinkedLock, unsettledLine, verdictOff, verdictsRow, type GateRead, type Listed } from './gateReads.ts'
import { mergeBlockedLines } from './review.ts'
import { report } from './reviewFixtures.test-util.ts'

const H = 'a'.repeat(40)
const OTHER = 'b'.repeat(40)
const BASE = '87f4fefef4d40fc95d3ce39610c9751837784e3d'
const TEXT = 'adds configuration .config/nextest.toml'
const D = (o: Obj = {}): Obj => ({ id: 'config:.config/nextest.toml', category: 'config', summary: TEXT, files: ['.config/nextest.toml'], risk: 'high', coverage: 'uncovered', digest: '0123456789abcdef', review: 'to_review', ...o })
const read = (o: Obj = {}): GateRead => gateOf({ ok: true, data: { base: BASE, head: H, verdict: 'pass', rules: [], decisions: [D()], base_refused: false, freshness: 'current', ...o } })
const rule = (name: string, state: string) => ({ name, state, violations: state === 'violated' ? 2 : 0 })
const listed = (o: Partial<NonNullable<Listed>['pr']> = {}, old = false): Listed => ({ pr: { head: H, state: 'open', checks: 'success', items: [{ name: 'ci', state: 'success' }, { name: 'lint', state: 'success' }], draft: false, ...o }, old })

test('a summary answer: base, rules, decisions; a refusal keeps its own words', () => {
  const g = read({ rules: [rule('layers', 'ok')] })
  assert.ok(g.kind === 'read')
  assert.equal(g.base, BASE)
  assert.deepEqual(g.rules, [{ name: 'layers', state: 'ok' }])
  assert.equal(g.review.items.length, 1)
  assert.deepEqual(gateOf({ ok: false, id: 'odd_id', message: 'some words' }), { kind: 'refused', id: 'odd_id', text: 'odd_id: some words' })
  assert.match((gateOf({ ok: false, id: 'pr_not_local', message: 'x' }) as { text: string }).text, /anvil diff summarize/)
})

test('one unreadable rule makes the rules unknown, never fewer rules', () => {
  assert.equal(rulesOf({ rules: [rule('a', 'ok'), rule('b', 'odd')] }), null)
  assert.equal(rulesOf({ rules: [{ state: 'ok' }] }), null)
  assert.equal(rulesOf({}), null)
  assert.deepEqual(rulesOf({ rules: [] }), [])
})

test('no declared rule is not a pass, even when the engine verdict says pass', () => {
  assert.deepEqual(rulesRow(read()), { label: 'Rules', state: 'unknown', text: 'This repository declares no rule: nothing was evaluated.' })
})

test('rules: held, weakened, violated, unreadable, not read', () => {
  assert.deepEqual(rulesRow(read({ rules: [rule('a', 'ok'), rule('b', 'ok')] })), { label: 'Rules', state: 'info', word: 'none violated', text: '2 declared rules, none violated at this head. The summary does not say whether each one reached code.' })
  assert.deepEqual(rulesRow(read({ rules: [rule('a', 'ok')] })).text, '1 declared rule, none violated at this head. The summary does not say whether each one reached code.')
  assert.deepEqual(rulesRow(read({ rules: [rule('a', 'ok'), rule('b', 'weakened')] })), { label: 'Rules', state: 'need', word: 'weakened', text: 'This change weakens 1 of 2 declared rules: b.' })
  assert.deepEqual(rulesRow(read({ rules: [rule('a', 'violated'), rule('b', 'weakened')] })), { label: 'Rules', state: 'need', word: 'violated', text: '1 of 2 declared rules violated: a.' })
  assert.equal(rulesRow(read({ rules: 'x' })).state, 'unknown')
})

test('rules: a summary is clean only when it says the base rules were applied (ST-225)', () => {
  const rules = [rule('a', 'ok')]
  const old = rulesRow(read({ rules, base_refused: undefined }))
  assert.deepEqual([old.state, old.word], ['unknown', undefined])
  assert.match(old.text, /^Base evaluation unknown: /)
  assert.equal(rulesRow(read({ rules, base_refused: 'no' })).state, 'unknown', 'anything else is not a yes')
  const refused = rulesRow(read({ rules, base_refused: true }))
  assert.deepEqual([refused.state, refused.word], ['need', 'base refused'])
  assert.match(refused.text, /only the rules of this head were applied/)
  const both = rulesRow(read({ rules: [rule('a', 'violated')], base_refused: true }))
  assert.equal(both.word, 'violated')
  assert.match(both.text, /^1 of 1 declared rule violated: a\. .*only the rules of this head were applied/)
  assert.match(rulesRow(read({ rules: [rule('a', 'weakened')], base_refused: undefined })).text, /Base evaluation unknown/)
  assert.match(rulesRow(read({ rules: [], base_refused: undefined })).text, /Base evaluation unknown/, 'no rule may be a refused base')
  for (const g of [{ kind: 'loading' }, { kind: 'down' }, { kind: 'off' }, { kind: 'refused', id: 'x', text: 'x: y' }] as GateRead[]) assert.equal(rulesRow(g).state, 'unknown', g.kind)
})

test('freshness: only a summary served as current is current (ST-225)', () => {
  const of = (o: Obj) => { const g = read(o); assert.ok(g.kind === 'read'); return [g.freshness, g.staleBecause] }
  assert.deepEqual(of({}), ['current', []])
  assert.deepEqual(of({ freshness: 'stale', stale_because: ['base', 'analysis'] }), ['stale', ['base', 'analysis']])
  assert.deepEqual(of({ freshness: 'unknown' }), ['unknown', []])
  assert.deepEqual(of({ freshness: undefined }), ['unknown', []])
  assert.deepEqual(of({ freshness: 'odd' }), ['unknown', []])
})

test('freshness in words: nothing when current, the cause when out of date', () => {
  assert.equal(freshWords('current', []), '')
  assert.equal(freshWords('stale', ['base']), 'This summary is out of date: the commit this head is compared with changed since. Compute it again.')
  assert.equal(freshWords('stale', ['analysis']), 'This summary is out of date: Anvil reads code differently since. Compute it again.')
  assert.equal(freshWords('stale', ['base', 'analysis']), 'This summary is out of date: the commit this head is compared with changed since, and Anvil reads code differently since. Compute it again.')
  assert.equal(freshWords('stale', []), 'This summary is out of date. Compute it again.')
  assert.equal(freshWords('unknown', []), 'Anvil cannot tell whether this summary is still current. Compute it again to know.')
})

test('freshness: an old summary clears nothing, and what it holds against the change stays said', () => {
  const old = { freshness: 'stale', stale_because: ['base'] }
  const words = freshWords('stale', ['base'])
  assert.deepEqual(rulesRow(read({ rules: [rule('a', 'ok')], ...old })), { label: 'Rules', state: 'unknown', text: `1 declared rule, none violated at this head. The summary does not say whether each one reached code. ${words}` })
  assert.deepEqual(rulesRow(read({ rules: [rule('a', 'violated')], ...old })), { label: 'Rules', state: 'need', word: 'violated', text: `1 of 1 declared rule violated: a. ${words}` })
  const given = verdictsRow(read({ decisions: [D({ review: 'accepted' })], ...old }), H)
  assert.deepEqual([given.state, given.word], ['unknown', undefined])
  assert.ok(given.text.endsWith(words))
  const refused = verdictsRow(read({ decisions: [D({ review: 'rejected' })], ...old }), H)
  assert.deepEqual([refused.state, refused.word], ['need', 'refused'])
  assert.ok(refused.text.endsWith(words))
  assert.equal(rulesRow(read({ rules: [rule('a', 'ok')], freshness: 'unknown' })).state, 'unknown')
  assert.equal(verdictsRow(read({ decisions: [D({ review: 'accepted' })] }), H).state, 'info', 'a current one still counts')
})

const held = (o: Obj = {}): Obj => ({ decision: 'd1', state: 'rejected', digest: '0123456789abcdef', head: OTHER, summary: 'old words', reason: 'too wide', blocks: true, ...o })

test('an earlier refusal that still blocks is said, whatever the new analysis lists (ST-225)', () => {
  const said = '1 earlier refusal still blocks the merge.'
  const v = verdictsRow(read({ decisions: [D({ review: 'accepted' })], stale_reviews: [held()] }), H)
  assert.deepEqual([v.state, v.word], ['need', 'refused'])
  assert.ok(v.text.endsWith(said), v.text)
  assert.deepEqual(verdictsRow(read({ decisions: [], stale_reviews: [held()] }), H), { label: 'Verdicts', state: 'need', word: 'refused', text: `The decision summary lists no decision: there is nothing to judge. ${said}` })
  const large = verdictsRow(read({ decisions: undefined, decisions_error: 'change_too_large', stale_reviews: [held(), held({ decision: 'd2' })] }), H)
  assert.deepEqual([large.state, large.text], ['need', 'The change is too large to list its decisions. 2 earlier refusals still block the merge.'])
  const bad = verdictsRow(read({ decisions: [], stale_reviews: [{ decision: 'd1', state: 'unreadable', digest: 'abcdabcdabcdabcd', blocks: true }] }), H)
  assert.deepEqual([bad.state, bad.word], ['need', 'refused'])
  assert.equal(verdictsRow(read({ decisions: [D({ review: 'accepted' })], stale_reviews: [held({ blocks: undefined })] }), H).word, 'given')
})

test('merge: an earlier refusal blocks it, in the words of the gate', () => {
  const m = mergeRow(listed(), H, read({ decisions: [], stale_reviews: [held()] }))
  assert.deepEqual(m, { label: 'Merge', state: 'need', word: 'blocked', text: 'Decision d1, refused before this analysis: too wide.' })
  const u = unsettledLine(read({ decisions: [], stale_reviews: [held()] }))
  assert.equal(u, '1 earlier refusal still blocks the merge. Take it back, or judge the decision that now has its name.')
})

test('checks: a success says what succeeded, was skipped or is neutral', () => {
  assert.deepEqual(checksRow(listed(), H), { label: 'Checks', state: 'info', word: 'none failing', text: '2 checks on this head: 2 succeeded.' })
  const three = [{ name: 'ci', state: 'success' }, { name: 'deploy', state: 'skipped' }, { name: 'lint', state: 'neutral' }]
  assert.deepEqual(checksRow(listed({ items: three }), H), { label: 'Checks', state: 'info', word: 'none failing', text: '3 checks on this head: 1 succeeded, 1 skipped, 1 neutral.' })
  assert.deepEqual(checksRow(listed({ items: three.slice(1) }), H), { label: 'Checks', state: 'unknown', text: 'None of the checks listed on this head succeeded: 1 skipped, 1 neutral.' })
  assert.deepEqual(checksRow(listed({ items: [{ name: 'ci', state: 'success' }, { name: 'lint', state: 'failure' }] }), H), { label: 'Checks', state: 'unknown', text: 'GitHub sums the checks up as a success, but 1 of 2 checks does not say so: lint.' })
})

test('checks: a success rollup that lists no check proves nothing', () => {
  assert.deepEqual(checksRow(listed({ items: [] }), H), { label: 'Checks', state: 'unknown', text: 'GitHub reports a success but lists no check on this head.' })
})

test('checks: failing and running ones are named', () => {
  assert.deepEqual(checksRow(listed({ checks: 'failure', items: [{ name: 'ci', state: 'failure' }, { name: 'lint', state: 'success' }] }), H), { label: 'Checks', state: 'need', word: 'failing', text: '1 of 2 checks failing: ci.' })
  assert.deepEqual(checksRow(listed({ checks: 'pending', items: [{ name: 'ci', state: 'pending' }, { name: 'lint', state: 'success' }] }), H), { label: 'Checks', state: 'unknown', text: '1 of 2 checks still running: ci.' })
  assert.deepEqual(checksRow(listed({ checks: 'none', items: [] }), H), { label: 'Checks', state: 'unknown', text: 'GitHub reports no check on this head.' })
})

test('checks and merge of another head, of an old list or of an unlisted pull request are unknown', () => {
  for (const l of [listed({ head: OTHER }), listed({}, true), null]) {
    assert.equal(checksRow(l, H).state, 'unknown')
    assert.equal(mergeRow(l, H, read()).state, 'unknown')
  }
  assert.match(checksRow(listed({ head: OTHER }), H).text, /bbbbbbbb/)
  assert.match(checksRow(listed({}, true), H).text, /last read of GitHub failed/)
})

test('merge: no known blocker is never a pass', () => {
  const m = mergeRow(listed(), H, read({ rules: [rule('a', 'ok')], decisions: [D({ review: 'accepted' })] }))
  assert.deepEqual(m, { label: 'Merge', state: 'unknown', text: 'GitHub reports no blocker. The decision check runs when you merge: no merge verdict exists before that.' })
})

test('merge: what refuses it is said, the recorded refusal first', () => {
  const g = read({ rules: [rule('layers', 'violated')], decisions: [D({ review: 'rejected', reason: 'too wide' })] })
  assert.deepEqual(mergeRow(listed({ blocker: 'pr_conflict' }), H, g), { label: 'Merge', state: 'need', word: 'blocked', text: 'You refused decision config:.config/nextest.toml: too wide. Rule violated: layers. It has a merge conflict.' })
  assert.equal(mergeRow(listed({ draft: true }), H, read()).text, 'It is a draft.')
  assert.equal(mergeRow(listed({}, true), H, g).state, 'need', 'a recorded refusal blocks whatever the list says')
})

test('merge: facts read at another head never block or clear the head listed', () => {
  const g = read({ rules: [rule('layers', 'violated')], decisions: [D({ review: 'rejected' })] })
  const m = mergeRow(listed({ head: OTHER, blocker: 'pr_conflict' }), H, g)
  assert.equal(m.state, 'unknown')
  assert.doesNotMatch(m.text, /refused|violated|conflict/)
})

test('merge: a pull request that left the list is unknown, whatever its summary holds', () => {
  assert.deepEqual(mergeRow(null, H, read({ decisions: [D({ review: 'rejected' })] })), { label: 'Merge', state: 'unknown', text: 'The pull request is not in the current list or scope.' })
})

test('merge: a merged or closed pull request has nothing left to merge', () => {
  assert.deepEqual(mergeRow(listed({ state: 'merged' }), H, read()), { label: 'Merge', state: 'info', word: 'merged', text: 'GitHub reports this pull request as merged.' })
  assert.equal(mergeRow(listed({ state: 'closed' }), H, read()).word, 'closed')
})

test('a verdict given at another head is said as such', () => {
  const g = read({ decisions: [D({ review: 'accepted', reviewed_head: OTHER }), D({ id: 'x', review: 'accepted', reviewed_head: H })] })
  assert.deepEqual(verdictsRow(g, H), { label: 'Verdicts', state: 'info', word: 'given', text: '2 decisions in the summary: 2 accepted, 0 refused, 0 without a verdict. 1 given at another head: the files may have changed since.' })
  const item = (o: Obj) => (read({ decisions: [D(o)] }) as Extract<GateRead, { kind: 'read' }>).review.items[0]
  assert.equal(recordedWords(item({ review: 'accepted', reviewed_head: H }), H), 'You accepted this decision at this head.')
  assert.equal(recordedWords(item({ review: 'accepted', reviewed_head: OTHER }), H), 'You accepted this decision at another head (bbbbbbbb): the files may have changed since.')
  assert.equal(recordedWords(item({ review: 'rejected', reason: 'too wide', reviewed_head: H }), H), 'You refused this decision at this head: too wide')
  assert.equal(recordedWords(item({ review: 'rejected', reason: 'too wide.', reviewed_head: OTHER }), H), 'You refused this decision at another head (bbbbbbbb): too wide. The files may have changed since.')
  assert.equal(recordedWords(item({ review: 'accepted' }), H), 'You accepted this decision at an unknown head: the files may have changed since.')
  assert.equal(recordedWords(item({}), H), null)
})

test('decisions that could not be extracted are not an empty list', () => {
  assert.equal(verdictsRow(read({ decisions: undefined, decisions_error: 'decisions_unreadable' }), H).text, 'The decisions could not be extracted: review the full diff.')
})

test('verdicts: counted, never read as more than what was judged', () => {
  assert.deepEqual(verdictsRow(read({ decisions: [D(), D({ id: 'x', review: 'accepted' })] }), H), { label: 'Verdicts', state: 'need', word: 'to give', text: '2 decisions in the summary: 1 accepted, 0 refused, 1 without a verdict.' })
  assert.deepEqual(verdictsRow(read({ decisions: [D({ review: 'accepted' })] }), H), { label: 'Verdicts', state: 'info', word: 'given', text: '1 decision in the summary: 1 accepted, 0 refused, 0 without a verdict.' })
  assert.equal(verdictsRow(read({ decisions: [D({ review: 'rejected' })] }), H).word, 'refused')
  assert.deepEqual(verdictsRow(read({ decisions: [] }), H), { label: 'Verdicts', state: 'unknown', text: 'The decision summary lists no decision: there is nothing to judge.' })
  assert.equal(verdictsRow(read({ decisions: undefined }), H).state, 'unknown')
  assert.match(verdictsRow(read({ decisions: undefined, decisions_error: 'change_too_large' }), H).text, /too large/)
  assert.equal(verdictsRow({ kind: 'loading' }, H).state, 'unknown')
})

const rep = report('ex2-deterministic-complete')
test('a report decision takes the summary decision that says the same on the same file and base', () => {
  const { byId, rest } = linkDecisions(rep, read({ decisions: [D(), D({ id: 'config:other', summary: 'adds configuration other' })] }))
  assert.equal(byId.get('d-o-config-.config/nextest.toml')?.id, 'config:.config/nextest.toml')
  assert.deepEqual(rest.map((d) => d.id), ['config:other'])
})

test('no link on another base, another file, another text or an ambiguous text', () => {
  for (const o of [{ base: OTHER }, { decisions: [D({ files: ['x'] })] }, { decisions: [D({ summary: 'else' })] }, { decisions: [D(), D({ id: 'twin' })] }]) {
    const { byId, rest } = linkDecisions(rep, read(o))
    assert.equal(byId.size, 0, JSON.stringify(o))
    assert.ok(rest.length > 0)
  }
  const twice = { ...rep, decisions: [rep.decisions![0], { ...rep.decisions![0], id: 'd-twin' }] }
  assert.equal(linkDecisions(twice, read()).byId.size, 0, 'two report decisions, one summary decision')
  const bare = { ...rep, decisions: [{ ...rep.decisions![0], evidence: [] }] }
  assert.equal(linkDecisions(bare, read()).byId.size, 1, 'no source: the text, unique both ways, is enough')
  assert.equal(linkDecisions(bare, read({ decisions: [D(), D({ id: 'twin' })] })).byId.size, 0)
  assert.deepEqual(linkDecisions(rep, { kind: 'loading' }), { byId: new Map(), rest: [] })
})

test('a verdict needs an open pull request at the head that was read, and nothing about the sources (ST-235 R-4)', () => {
  const on = { offered: true, listed: { head: H, state: 'open' as const }, head: H }
  assert.equal(verdictOff(on), null)
  assert.match(verdictOff({ ...on, listed: { head: OTHER, state: 'open' } })!, /head moved/)
  assert.match(verdictOff({ ...on, listed: null })!, /not in the current list/)
  assert.equal(verdictOff({ ...on, listed: { head: H, state: 'merged' } }), 'This pull request is merged: no verdict can change it.')
  assert.match(verdictOff({ ...on, offered: false })!, /does not record verdicts/)
})

test('Accept waits for every source really shown; a source that could not be read never unlocks it (ST-235 R-2, R-3)', () => {
  assert.equal(acceptWaits(2, 2, 0), null)
  assert.equal(acceptWaits(0, 0, 0), 'Accept is locked: the report gives no source for this decision. You can refuse it.')
  assert.equal(acceptWaits(1, 2, 0), 'Open every source to accept: 1 of 2 opened.')
  assert.equal(acceptWaits(1, 2, 1), 'Accept is locked: 1 source could not be read. Retry it, or refuse.')
  assert.equal(acceptWaits(0, 2, 2), 'Accept is locked: 2 sources could not be read. Retry them, or refuse.')
  assert.equal(acceptWaits(1, 3, 1), 'Open every source to accept: 1 of 3 opened, 1 could not be read.')
})

test('a refusal blocks the merge whatever the importance of its decision (ST-235 R-8)', () => {
  for (const risk of ['low', 'normal', 'high']) {
    const g = read({ decisions: [D({ risk, review: 'rejected', reason: 'no' })] })
    assert.ok(g.kind === 'read' && g.review.kind === 'list')
    assert.deepEqual(mergeBlockedLines(g.review.items), ['decision config:.config/nextest.toml: no'], risk)
  }
})

test('why a report decision has no verdict: only a read list says that nothing matches', () => {
  assert.match(unjudgedWords(read({ decisions: [] }), BASE), /no single decision of the summary the merge gate reads states the same change/)
  assert.match(unjudgedWords(read({ base: OTHER }), BASE), /another base \(bbbbbbbb\)/)
  for (const g of [{ kind: 'down' }, { kind: 'off' }, { kind: 'refused', id: 'x', text: 'x: y' }, read({ decisions: undefined })] as GateRead[]) assert.equal(unjudgedWords(g, BASE), 'No verdict can be recorded on this decision: the list of decisions the merge gate reads is not available.', g.kind)
  assert.equal(unjudgedWords({ kind: 'loading' }, BASE), 'Reading the decision summary…')
})

test('merge from the page: only the head that was read, open, and what the old list already asks', () => {
  assert.equal(mergeHereOff(listed(), H), null)
  assert.equal(mergeHereOff(null, H), 'This pull request is not in the current list or scope: it cannot be merged from here.')
  assert.equal(mergeHereOff(listed({ state: 'merged' }), H), 'This pull request is merged.')
  assert.equal(mergeHereOff(listed({ state: 'closed' }), H), 'This pull request is closed.')
  assert.equal(mergeHereOff(listed({ head: OTHER }), H), 'The head moved since this report was read: read it again before merging.')
  assert.equal(mergeHereOff(listed({}, true), H), 'The list is old: read it again before merging.')
  assert.equal(mergeHereOff(listed({ draft: true }), H), 'It is a draft.')
  assert.equal(mergeHereOff(listed({ blocker: 'pr_conflict' }), H), 'It has a merge conflict.')
})

test('merge from the page: what the merge does not wait for is said before it', () => {
  assert.equal(unsettledLine(read({ decisions: [D(), D({ id: 'x' }), D({ id: 'y', review: 'accepted' })] })), '2 decisions have no verdict. The merge does not wait for them.')
  assert.equal(unsettledLine(read()), '1 decision has no verdict. The merge does not wait for it.')
  assert.equal(unsettledLine(read({ decisions: [D({ review: 'accepted' })] })), null)
  assert.equal(unsettledLine(read({ decisions: [] })), 'No decision to judge is listed here. The merge does not wait for one.')
  assert.equal(unsettledLine({ kind: 'off' }), 'No decision check is offered here: the merge runs without one.')
  assert.equal(unsettledLine(read({ rules: [rule('layers', 'violated')], decisions: [D({ review: 'accepted' })] })), 'Rule violated: layers. The merge is refused, then asks for a written reason.')
  assert.equal(unsettledLine(read({ rules: [rule('a', 'violated'), rule('b', 'violated')] })), 'Rules violated: a, b. The merge is refused, then asks for a written reason. 1 decision has no verdict. The merge does not wait for it.')
  for (const g of [{ kind: 'down' }, { kind: 'loading' }, { kind: 'refused', id: 'x', text: 'x: y' }, read({ decisions: undefined })] as GateRead[]) assert.equal(unsettledLine(g), 'The decisions are not read here. The server reads the summary itself when you merge.', g.kind)
})

test('a decision left apart from the report never opens Accept: its sources are not on the page (ST-235 R-3)', () => {
  const lock = "Accept is locked: this decision could not be matched to the report's sources."
  assert.equal(unlinkedLock(read(), BASE), lock)
  assert.equal(unlinkedLock(read({ base: OTHER }), BASE), `${lock} Compute the decision summary again.`)
})
