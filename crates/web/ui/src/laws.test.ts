import assert from 'node:assert/strict'
import { test } from 'node:test'
import { linesOf, rulesOf } from './lawMode.ts'
import { bindResults, compileInput, dayOf, findingsLine, findingsOf, lockLine, pickOf, placeOf, resolutionTable, resultOf, statusInput, toDomains, verdictBadge, verifyInput, verifyLines, verifyReduce, type Diag, type Verdict } from './laws.ts'

const raw = {
  domains: [{
    domain: 'auth',
    law: 'law auth\nrule A-1 x\nrule A-2 y',
    spec: 'spec',
    diagnostics: [
      { line: 2, col: 6, code: 'unknown_name', kind: 'resolve', message: 'x is unknown' },
      { line: 3, col: 1, code: 'unsat', kind: 'model_check', message: 'A-2 fails' },
      { line: 9, col: 1, code: 'syntax', kind: 'syntax', message: 'past the end' },
    ],
    skeleton_lock: 'locked',
    locked_by: ['ST-12', 'ST-13'],
    verdicts: [{ id: 'A-1', verdict: 'PASS', detail: '3 hits', at: 1700000000, head: 'abc123' }],
  }, { domain: 'free', law: '', spec: '', diagnostics: [], skeleton_lock: 'free', locked_by: [], verdicts: [] }],
}
const [auth, free] = toDomains(raw)

test('a domain is read with its lock and verdicts', () => {
  assert.equal(auth.domain, 'auth')
  assert.equal(auth.locked, true)
  assert.deepEqual(auth.lockedBy, ['ST-12', 'ST-13'])
  assert.deepEqual(auth.verdicts[0], { id: 'A-1', verdict: 'PASS', detail: '3 hits', at: 1700000000, head: 'abc123' })
  assert.equal(free.locked, false)
})

const diag = (line: number, col: number, code = 'c'): Diag => ({ file: 'laws/a.law', line, col, code, kind: 'resolve', message: 'm' })
const verdict = (o: Partial<Verdict> = {}): Verdict => ({ id: 'REF-01', verdict: 'PASS', detail: '3 tests', at: 1700000000, head: 'abcdef0123', ...o })

test('LW-101 a finding stays on its line, columns count characters', () => {
  assert.deepEqual(placeOf(diag(2, 6), ['a', 'b 😀 cde']), { line: 2 })
  assert.deepEqual(placeOf(diag(1, 1), ['']), { line: 1 })
  assert.deepEqual(placeOf(diag(1, 4), ['abc']), { line: 1 }, 'just after the last character')
  assert.ok('outside' in placeOf(diag(1, 5), ['a😀c']), 'five UTF-16 units are not five characters')
})

test('LW-101 what is outside the text is said, never moved', () => {
  for (const [l, c] of [[0, 0], [0, 1], [-1, 1], [3, 1], [1.5, 1], [NaN, 1], [1, 0], [1, 9]]) assert.ok('outside' in placeOf(diag(l, c), ['ab', 'cd']), `${l}:${c}`)
  assert.deepEqual(placeOf(diag(0, 0), ['ab']), { outside: 'about the whole file' })
  assert.deepEqual(placeOf(diag(3, 1), ['ab', 'cd']), { outside: 'line 3 is not in this text' })
  assert.deepEqual(placeOf(diag(1, 9), ['ab', 'cd']), { outside: 'column 9 is not in line 1' })
  assert.ok('outside' in placeOf(diag(1, 1), []))
})

test('LW-101, LW-114 findings by line; an old spec is not one of them', () => {
  const f = findingsOf({ ...auth, diagnostics: [...auth.diagnostics, diag(1, 1, 'spec_drift')] }, linesOf(auth.law))
  assert.deepEqual([...f.on].map(([n, ds]) => [n, ds.map((d) => d.code)]), [[2, ['unknown_name']], [3, ['unsat']]])
  assert.deepEqual(f.outside.map((x) => [x.d.code, x.why]), [['syntax', 'line 9 is not in this text']])
  assert.deepEqual(f.all.map((d) => d.code), ['unknown_name', 'unsat', 'syntax'], 'the findings of the model check stay in the list')
  assert.equal(f.oldSpec, true)
  assert.equal(findingsOf(auth, linesOf(auth.law)).oldSpec, false)
})

test('no finding is neither a test result nor a proof', () => {
  assert.equal(findingsLine([]), 'No finding when this law was read. This is not a test result and not a proof.')
  assert.equal(findingsLine([diag(1, 1)]), '1 finding when this law was read.')
  assert.equal(findingsLine([diag(1, 1), diag(1, 1)]), '2 findings when this law was read.')
  assert.equal(findingsLine([{ ...diag(1, 1), kind: 'syntax' }]), '1 finding when this law was read. The later checks did not run.')
})

test('LW-114 only a name is a name: what else is served as "resolve" stays with the findings', () => {
  const codes = ['missing', 'spec_drift', 'no_check', 'ambiguous', 'duplicate_id', 'unknown_rule', 'rule_not_planned']
  const d = { ...auth, diagnostics: codes.map((c) => diag(1, 1, c)) }
  assert.deepEqual(resolutionTable(d).map((x) => x.code), ['missing', 'ambiguous'])
  assert.equal(findingsOf(d, ['x']).all.length, 6)
})

test('LW-109 a result is a success only when the engine says it is current', () => {
  const unknown = resultOf(verdict())
  assert.deepEqual([unknown.mark.shape, unknown.mark.struck], ['unstruck', false])
  assert.equal(unknown.words, 'pass at abcdef0, 2023-11-14. Whether it still holds is not known.')
  const old = resultOf(verdict({ stale: true }))
  assert.deepEqual([old.mark.shape, old.mark.struck, old.words], ['tarnished', false, 'pass at abcdef0, 2023-11-14. Stale: something changed since.'])
  const now = resultOf(verdict({ stale: false }))
  assert.deepEqual([now.mark.shape, now.mark.struck, now.words], ['struck', true, 'pass at abcdef0, 2023-11-14.'])
})

test('LW-40 only a pass can be a success, and age never softens a failure', () => {
  for (const v of ['FAIL', 'VACUOUS', 'MISSING', 'DRIFT', 'constructor', '', 'PASSED?']) assert.equal(resultOf(verdict({ verdict: v, stale: false })).mark.struck, false, v)
  assert.equal(resultOf(verdict({ verdict: 'FAIL' })).mark.shape, 'broken')
  assert.equal(resultOf(verdict({ verdict: 'FAIL', stale: true })).mark.shape, 'broken')
  assert.match(resultOf(verdict({ verdict: 'odd' })).words, /^odd at /, 'the served word is kept')
  assert.equal(resultOf(verdict({ head: '', stale: false })).words, 'pass, 2023-11-14.')
})

test('a result without a usable date says so', () => {
  for (const at of [0, -5, 1e18]) assert.equal(resultOf(verdict({ at, stale: false })).words, 'pass at abcdef0, date not recorded.')
})

test('LW-41 a rule without a result does not look like one that holds', () => {
  const none = resultOf(null)
  assert.deepEqual([none.mark.shape, none.words], ['unstruck', 'No result recorded. This does not mean it holds.'])
})

test('LW-41 results attach by id, never by position', () => {
  const rules = rulesOf(['\\refusal REF-01 "a"', '\\refusal REF-02 "b"', '\\refusal REF-03 "c"', '\\refusal REF-03 "d"'])
  const b = bindResults(rules, [verdict({ id: 'REF-04' }), verdict({ id: 'REF-02' }), verdict({ id: 'REF-03' })])
  assert.deepEqual(['REF-01', 'REF-02', 'REF-03', 'REF-04'].map((id) => b.of(id)?.id ?? null), [null, 'REF-02', null, null])
  assert.deepEqual(b.loose.map((v) => v.id), ['REF-04', 'REF-03'], 'a result attached to no rule is still shown')
  assert.deepEqual(['REF-01', 'REF-02', 'REF-03'].map(b.why), ['', '', 'id used twice'])
})

test('LW-41 two results for one id: neither is chosen', () => {
  const b = bindResults(rulesOf(['\\refusal REF-01 "a"']), [verdict(), verdict({ verdict: 'FAIL' })])
  assert.equal(b.of('REF-01'), null)
  assert.equal(b.why('REF-01'), 'several results')
  assert.deepEqual(b.loose.map((v) => v.verdict), ['PASS', 'FAIL'])
})

test('LW-04 the short words of an answer are safe to show', () => {
  const x = 'a\u202eb'
  const y = 'a⟨U+202E⟩b'
  const [d] = toDomains({ domains: [{ domain: x, locked_by: [x], skeleton_lock: 'locked', diagnostics: [{ code: x, message: x }], verdicts: [{ id: x, verdict: x, detail: x, head: x }] }] })
  assert.deepEqual([d.lockedBy, d.diagnostics[0].code, d.diagnostics[0].message, d.verdicts[0].id, d.verdicts[0].verdict, d.verdicts[0].detail, d.verdicts[0].head], [[y], y, y, y, y, y, y])
  assert.equal(d.domain, x, 'the address needs the name as it is')
})

test('many findings on one line are read in bounded time', () => {
  const d = { ...auth, diagnostics: Array.from({ length: 20_000 }, () => diag(1, 1)) }
  const t0 = performance.now()
  assert.equal(findingsOf(d, ['x']).on.get(1)?.length, 20_000)
  assert.ok(performance.now() - t0 < 200)
})

test('a day is never invented', () => assert.deepEqual([1700000000, 0, 1e18].map(dayOf), ['2023-11-14', 'date not recorded', 'date not recorded']))

test('LW-109 the badge of the rules card follows the same rule', () => {
  assert.deepEqual(verdictBadge(verdict()), { label: 'PASS · may be old', tone: 'warn' })
  assert.deepEqual(verdictBadge(verdict({ stale: true })), { label: 'PASS · stale', tone: 'warn' })
  assert.deepEqual(verdictBadge(verdict({ stale: false })), { label: 'PASS', tone: 'ok' })
  assert.deepEqual(verdictBadge(verdict({ verdict: 'pass', stale: false })), { label: 'pass', tone: 'ok' })
  assert.deepEqual(verdictBadge(verdict({ verdict: 'FAIL', stale: true })), { label: 'FAIL · stale', tone: 'bad' })
  assert.equal(verdictBadge(verdict({ verdict: 'DRIFT', stale: false })).tone, 'bad')
  assert.equal(verdictBadge(verdict({ verdict: 'VACUOUS', stale: false })).tone, 'warn')
  assert.equal(verdictBadge(verdict({ verdict: '???', stale: false })).tone, 'warn')
})

test('LW-109 the engine\'s word on staleness is read as served, absent stays absent', () => {
  const [d] = toDomains({ domains: [{ domain: 'x', verdicts: [{ id: 'A' }, { id: 'B', stale: true }, { id: 'C', stale: false }, { id: 'D', stale: 'no' }] }] })
  assert.deepEqual(d.verdicts.map((v) => v.stale), [undefined, true, false, undefined])
})

test('LW-111 the address names a rule, a file, or says why not', () => {
  const law = '\\refusal REF-01 "a"\n\\refusal REF-02 "b"\n'
  const reads = [{ repo: '/a', domains: [{ ...auth, law, domain: 'one' }, { ...auth, law: '\\refusal REF-01 "a"', domain: 'two' }] }, { repo: '/b', domains: [{ ...auth, law, domain: 'one' }] }]
  assert.equal(pickOf(undefined, undefined, reads), null)
  assert.deepEqual(pickOf('/c', 'one/REF-01', reads, ['/c']), { say: '/c could not be read, so one/REF-01 cannot be looked up.' })
  assert.deepEqual(pickOf(undefined, 'REF-02', [reads[0]], ['/b', '/c']), { say: '/b, /c could not be read, so REF-02 cannot be looked up.' }, 'one answer is not known to be the only one')
  assert.deepEqual(pickOf('/a', 'one/REF-02', reads, ['/c']), { repo: '/a', domain: 'one', id: 'REF-02' }, 'another repository does not matter')
  assert.equal(pickOf('/a', undefined, reads), null)
  assert.deepEqual(pickOf('/b', 'one/REF-02', reads), { repo: '/b', domain: 'one', id: 'REF-02' })
  assert.deepEqual(pickOf('/a', 'two/', reads), { repo: '/a', domain: 'two', id: '' })
  assert.deepEqual(pickOf(undefined, 'two/REF-01', reads), { repo: '/a', domain: 'two', id: 'REF-01' }, 'one repository only has it')
  assert.deepEqual(pickOf('/c', 'one/REF-01', reads), { say: 'one/REF-01 is not in the laws of this scope.' })
  assert.deepEqual(pickOf('/a', 'one/REF-09', reads), { say: 'one/REF-09 is not in the laws of this scope.' })
  assert.deepEqual(pickOf(undefined, 'REF-01', reads), { say: 'REF-01 names 3 rules: one in /a, two in /a, one in /b. Choose one in the list.' })
  assert.deepEqual(pickOf('/a', 'REF-02', reads), { repo: '/a', domain: 'one', id: 'REF-02' })
  const twice = [{ repo: '/a', domains: [{ ...auth, domain: 'one', law: law + law }] }]
  assert.deepEqual(pickOf('/a', 'one/REF-01', twice), { repo: '/a', domain: 'one', id: 'REF-01' }, 'an id used twice in one law still opens')
})

test('LW-32 no sentence of the page claims that a law is right', () => {
  const all = [findingsLine([]), findingsLine([diag(1, 1)]), ...[undefined, true, false].flatMap((stale) => ['PASS', 'FAIL', 'MISSING'].map((v) => resultOf(verdict({ verdict: v, stale })).words)), resultOf(null).words]
  for (const s of all) assert.doesNotMatch(s, /\b(safe|valid|correct|verified|proven|ok)\b/i)
})

test('lock words', () => {
  assert.equal(lockLine(auth), 'Skeleton locked by ST-12, ST-13')
  assert.equal(lockLine(free), 'Skeleton free')
})

test('inputs: compile checks only, verify and status carry the repo', () => {
  assert.deepEqual(compileInput('/r'), { check: true, repo: '/r' })
  assert.deepEqual(verifyInput('/r'), { repo: '/r' })
  assert.deepEqual(statusInput('/r'), { repo: '/r' })
})

test('verify runs as a background task: one at a time', () => {
  const run = verifyReduce({ s: 'idle' }, { t: 'start' })
  assert.deepEqual(run, { s: 'running' })
  assert.deepEqual(verifyReduce(run, { t: 'start' }), { s: 'running' })
  assert.deepEqual(verifyReduce(run, { t: 'finish', ok: true, lines: ['A-1 PASS'] }), { s: 'done', lines: ['A-1 PASS'] })
  assert.deepEqual(verifyReduce(run, { t: 'finish', ok: false, lines: ['A-2 FAIL'] }), { s: 'failed', lines: ['A-2 FAIL'] })
  assert.deepEqual(verifyReduce({ s: 'done', lines: [] }, { t: 'reset' }), { s: 'idle' })
  assert.deepEqual(verifyReduce({ s: 'idle' }, { t: 'finish', ok: true, lines: [] }), { s: 'idle' })
})

test('a finding of the .spec is not placed on the law, nor in its name table', () => {
  const [d] = toDomains({ domains: [{ domain: 'a', law: 'one\ntwo', spec: 's', diagnostics: [{ file: 'laws/a.spec', line: 2, col: 1, code: 'missing', kind: 'resolve', message: 'm' }] }] })
  const f = findingsOf(d, linesOf(d.law))
  assert.equal(f.on.size, 0)
  assert.deepEqual(f.outside.map((x) => [x.d.code, x.why]), [['missing', 'line 2 of laws/a.spec']])
  assert.deepEqual(resolutionTable(d), [])
})

test('a verify answer says when nothing was recorded, and when the tree was not committed', () => {
  const ok = (revisions: { clean: boolean }[]) => verifyLines({ ok: true, data: { verdicts: ['A-1 PASS 10 distinct cases'], revisions } })
  const stale = 'Stale: the working copy had uncommitted changes.'
  assert.deepEqual(ok([{ clean: true }]), ['A-1 PASS 10 distinct cases'])
  assert.deepEqual(ok([{ clean: true }, { clean: false }]), ['A-1 PASS 10 distinct cases', stale])
  assert.deepEqual(ok([]), ['A-1 PASS 10 distinct cases', 'No revision was recorded.'], 'no revision is not a clean one')
  assert.deepEqual(verifyLines({ ok: false, id: 'verdict_not_recorded', message: 'A-1 PASS 10 distinct cases' }), ['No verdict was recorded.', 'A-1 PASS 10 distinct cases'])
  assert.deepEqual(verifyLines({ ok: false, id: 'repo_not_declared', message: 'm' }), ['No verdict was recorded.', 'm'])
  assert.deepEqual(verifyLines({ ok: false, id: 'law_verify_running', message: 'm' }), ['m'], 'the run in progress may still record one')
  assert.deepEqual(verifyLines({ ok: false, id: 'unreachable', message: 'm' }), ['m'], 'a lost answer may have been recorded')
  assert.deepEqual(verifyLines({ ok: false, id: 'law_verify_failed', message: 'A-1 PASS 1\nA-2 VACUOUS 0 of 10' }), ['Recorded, but the state of the working copy is not in this answer.', 'A-1 PASS 1', 'A-2 VACUOUS 0 of 10'])
})
