import assert from 'node:assert/strict'
import { test } from 'node:test'
import { compileInput, lawLines, lockLine, modelCheck, parseVerdictLine, resolutionTable, statusInput, toDomains, verdictBadge, verifyInput, verifyLines, verifyReduce } from './laws.ts'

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
    verdicts: [{ id: 'A-1', verdict: 'PASS', detail: '3 hits', at: 1700000000, head: 'abc123', stale: true, stale_reasons: ['head'] }],
  }, { domain: 'free', law: '', spec: '', diagnostics: [], skeleton_lock: 'free', locked_by: [], verdicts: [] }],
}
const [auth, free] = toDomains(raw)

test('a domain is read with its lock and verdicts', () => {
  assert.equal(auth.domain, 'auth')
  assert.equal(auth.locked, true)
  assert.deepEqual(auth.lockedBy, ['ST-12', 'ST-13'])
  assert.deepEqual(auth.verdicts[0], { id: 'A-1', verdict: 'PASS', detail: '3 hits', at: 1700000000, head: 'abc123', stale: true })
  assert.equal(free.locked, false)
})

test('a diagnostic sits on its 1-based line, one past the text is unplaced', () => {
  const { lines, unplaced } = lawLines(auth)
  assert.equal(lines.length, 3)
  assert.deepEqual(lines.map((l) => l.diags.map((d) => d.code)), [[], ['unknown_name'], ['unsat']])
  assert.equal(lines[1].text, 'rule A-1 x')
  assert.deepEqual(unplaced.map((d) => d.code), ['syntax'])
})

test('resolve diagnostics are the name table, model_check the model result', () => {
  assert.deepEqual(resolutionTable(auth).map((d) => d.code), ['unknown_name'])
  assert.equal(modelCheck(auth).state, 'failed')
  assert.deepEqual(modelCheck(auth).diags.map((d) => d.message), ['A-2 fails'])
  assert.equal(modelCheck({ ...auth, diagnostics: [] }).state, 'passed')
  assert.equal(modelCheck(free).state, 'not compiled')
})

test('verdict badges', () => {
  assert.deepEqual(verdictBadge('PASS'), { label: 'PASS', tone: 'ok' })
  assert.equal(verdictBadge('FAIL').tone, 'bad')
  assert.equal(verdictBadge('DRIFT').tone, 'bad')
  assert.equal(verdictBadge('VACUOUS').tone, 'warn')
  assert.equal(verdictBadge('MISSING').tone, 'warn')
  assert.equal(verdictBadge('pass').tone, 'ok')
  assert.equal(verdictBadge('???').tone, 'warn')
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

test('a verdict line is split into id, verdict and detail', () => {
  assert.deepEqual(parseVerdictLine('A-2 FAIL 0 hits in 2 tests'), { id: 'A-2', verdict: 'FAIL', detail: '0 hits in 2 tests' })
  assert.deepEqual(parseVerdictLine('A-3 PASS'), { id: 'A-3', verdict: 'PASS', detail: '' })
})

test('a verdict is fresh only when the server says so', () => {
  assert.equal(auth.verdicts[0].stale, true)
  const [fresh] = toDomains({ domains: [{ domain: 'x', verdicts: [{ id: 'A-1', verdict: 'PASS' }, { id: 'A-2', verdict: 'PASS', stale: false }] }] })
  assert.deepEqual(fresh.verdicts.map((v) => v.stale), [true, false])
})

test('a stale PASS is never green: it reads "PASS · stale" in the warn tone', () => {
  assert.deepEqual(verdictBadge('PASS', true), { label: 'PASS · stale', tone: 'warn' })
  assert.deepEqual(verdictBadge('PASS', false), { label: 'PASS', tone: 'ok' })
  assert.deepEqual(verdictBadge('PASS'), { label: 'PASS', tone: 'ok' })
})

test('staleness never hides a bad verdict: a stale FAIL stays bad', () => {
  assert.deepEqual(verdictBadge('FAIL', true), { label: 'FAIL · stale', tone: 'bad' })
  assert.equal(verdictBadge('VACUOUS', true).tone, 'warn')
})

test('a verify answer shows a badge only for a verdict that was recorded, and stale on a dirty tree', () => {
  const ok = (clean: boolean) => verifyLines({ ok: true, data: { verdicts: ['A-1 PASS 10 distinct cases'], revisions: [{ domain: 'a', clean }] } })
  assert.deepEqual(ok(true), { badges: [{ id: 'A-1', verdict: 'PASS', detail: '10 distinct cases', stale: false }], lines: [] })
  assert.equal(ok(false).badges[0].stale, true)
  const failed = verifyLines({ ok: false, id: 'law_verify_failed', message: 'A-1 PASS 10 distinct cases\nA-2 VACUOUS 0 of 10\ntarget/law-hits/hits.tsv:1:1 record_malformed not a hit record' })
  assert.deepEqual(failed.badges.map((b) => [b.id, b.verdict]), [['A-2', 'VACUOUS']])
  assert.deepEqual(failed.lines, ['A-1 PASS 10 distinct cases', 'target/law-hits/hits.tsv:1:1 record_malformed not a hit record'])
  assert.deepEqual(verifyLines({ ok: false, id: 'verdict_not_recorded', message: 'A-1 PASS 10 distinct cases' }), { badges: [], lines: ['No verdict was recorded.', 'A-1 PASS 10 distinct cases'] })
  assert.deepEqual(verifyLines({ ok: false, id: 'revision_moved', message: 'the law, the spec or the tree changed' }), { badges: [], lines: ['the law, the spec or the tree changed'] })
})

test('a finding of the .spec is not placed on the law, nor in its name table', () => {
  const [d] = toDomains({ domains: [{ domain: 'a', law: 'one\ntwo', spec: 's', diagnostics: [{ file: 'laws/a.spec', line: 2, col: 1, code: 'spec_syntax', kind: 'resolve', message: 'm' }], verdicts: [] }] })
  const { lines, unplaced } = lawLines(d)
  assert.deepEqual(lines.map((l) => l.diags.length), [0, 0])
  assert.deepEqual(unplaced.map((x) => [x.file, x.code]), [['laws/a.spec', 'spec_syntax']])
  assert.deepEqual(resolutionTable(d), [])
})

test('a verify answer with no revision is not shown as fresh', () => {
  assert.equal(verifyLines({ ok: true, data: { verdicts: ['A-1 PASS'] } }).badges[0].stale, true)
})
