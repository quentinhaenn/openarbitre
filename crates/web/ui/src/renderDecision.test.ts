import assert from 'node:assert/strict'
import { test } from 'node:test'
import { buildModel } from './renderDecision.ts'
import { comparison, report } from './reviewFixtures.test-util.ts'

const f476 = comparison('comparison-f476')

test('enriched #476: two decisions, headline from the after statement', () => {
  const m = buildModel(report('ex1-enriched-complete'), f476)
  assert.deepEqual(m.decisions!.map((d) => d.id), ['d-subsets', 'd-nextest'])
  assert.equal(m.decisions![0].headline, 'Check 5 runs each module alone (6 runs for 6 modules).')
  assert.equal(m.decisions![0].index, 1)
  assert.equal(m.decisions![0].of, 2)
  assert.equal(m.statusWords, 'All analyzers ran')
})

test('contradicting evidence comes first and is counted', () => {
  const d = buildModel(report('ex1-enriched-complete'), f476).decisions![0]
  assert.deepEqual(d.evidence.map((e) => e.role), ['contradicts', 'supports', 'supports', 'context'])
  assert.equal(d.evidence[0].path, '.ctdd/stories/ST-04/02_specs.md')
  assert.equal(d.counts.contradicts, 1)
  assert.equal(d.counts.excerpts, 4)
})

test('facts are told from interpretations', () => {
  const d = buildModel(report('ex1-enriched-complete'), f476).decisions![0]
  assert.equal(d.after!.register, 'fact')
  assert.equal(d.rationale!.register, 'intent')
  assert.equal(d.risks[0].register, 'reading')
  assert.equal(d.questions[0].register, 'unknown')
})

test('resolved-only excerpt carries no register; unknown rationale says so', () => {
  const m = buildModel(report('ex1-enriched-complete'), f476)
  assert.equal(m.decisions![0].evidence.find((e) => e.role === 'supports')!.mark, null)
  assert.equal(m.decisions![1].rationale!.register, 'unknown')
  assert.match(m.decisions![1].rationale!.text, /No rationale is known/)
  assert.equal(m.decisions![1].before, null)
})

test('guarantees say what was not run', () => {
  const g = buildModel(report('ex1-enriched-complete'), f476).decisions![0].guarantees[0]
  assert.equal(g.kind, 'T')
  assert.equal(g.result, 'not_run')
  assert.match(g.words, /subsets_are_each_module_alone: not run/)
  assert.match(g.words, /subset list only/)
})

test('unavailable is not zero decisions', () => {
  const m = buildModel(report('ex4-unavailable-too-large'))
  assert.equal(m.decisions, null)
  assert.equal(m.noDecisions, false)
  assert.equal(m.accounting, null)
  assert.equal(m.statusWords, 'Unavailable: 301 sections in the canonical diff, cap 300')
  assert.deepEqual(m.unexplained, [])
})

test('complete with zero decisions still lists blocks and residuals', () => {
  const m = buildModel({ ...report('ex2-deterministic-complete'), decisions: [] }, f476)
  assert.equal(m.noDecisions, true)
  assert.equal(m.decisions!.length, 0)
  assert.equal(m.unexplained.length, 7)
})

test('deterministic #476: seven unexplained blocks, one contradiction unaddressed', () => {
  const m = buildModel(report('ex2-deterministic-complete'), f476)
  assert.equal(m.decisions!.length, 1)
  assert.equal(m.unexplained.length, 7)
  assert.equal(m.accounting!.lines.total, 39)
  assert.equal(m.accounting!.lines.cited, 6)
  assert.equal(m.unaddressed.length, 3)
  assert.match(m.unaddressed[0].text, /RG-ST04-5\.2 (is )?removed/)
  assert.equal(m.unaddressed[0].evidence[0].role, 'contradicts')
})

test('unexplained blocks take path and lines from the comparison, never from an id', () => {
  const m = buildModel(report('ex2-deterministic-complete'), f476)
  assert.ok(m.unexplained.some((b) => b.path === 'Makefile' && b.lines.length >= 1))
  const bare = buildModel(report('ex2-deterministic-complete'))
  assert.equal(bare.unexplained.length, 7)
  assert.ok(bare.unexplained.every((b) => b.path === null && b.lines.length === 0))
})

test('partial lines are kept', () => {
  const m = buildModel(report('ex6-two-decisions-one-block'), comparison('comparison-ex6'))
  assert.equal(m.unexplained.length, 1)
  assert.equal(m.unexplained[0].state, 'partial')
  assert.equal(m.unexplained[0].lines.length, 2)
  assert.equal(m.accounting!.lines.uncited, 2)
})

test('partial offline report keeps its limits; the review marker is not a limit', () => {
  const m = buildModel(report('ex3-partial-offline'), f476)
  assert.equal(m.statusWords, 'Partial: interpret: failed (offline)')
  assert.deepEqual(m.limits.map((l) => l.code), ['interpret_failed'])
  assert.equal(m.reviewFieldsUnavailable, true)
  assert.equal(m.pr, 477)
})

test('the missing pull request body is not given as the reason of a partial report', () => {
  const r = report('ex3-partial-offline')
  r.limits.unshift({ code: 'pr_body_unavailable', text: 'the pull request body is not stored locally' })
  const m = buildModel(r, f476)
  assert.equal(m.statusWords, 'Partial: interpret: failed (offline)')
  assert.deepEqual(m.limits.map((l) => l.code), ['interpret_failed'])
})

test('stale is named and what changed is unavailable, not guessed', () => {
  const d = buildModel(report('ex5a-stale')).decisions![0]
  assert.equal(d.review, 'stale')
  assert.match(d.reviewWords, /stale/)
  assert.match(d.reviewWords, /unavailable/)
})

test('withdrawn decision: last state and the refusal still owed', () => {
  const m = buildModel(report('ex5b-withdrawn'))
  assert.equal(m.decisions!.length, 0)
  assert.equal(m.withdrawn[0].id, 'd-limit')
  assert.equal(m.withdrawn[0].lastState, 'stale')
  assert.equal(m.withdrawn[0].owed!.reason, 'loses boundary coverage')
  assert.equal(m.owed.length, 1)
})

test('no control is enabled: fixtures carry no allowed_actions', () => {
  const m = buildModel(report('ex1-enriched-complete'), f476)
  assert.deepEqual(m.verdicts.map((v) => v.id), ['accept', 'refuse', 'ask'])
  assert.ok(m.verdicts.every((v) => v.enabled === false))
  assert.equal(m.verdicts[0].reason, 'Sample data: a verdict cannot be recorded here.')
  assert.equal(buildModel(report('ex4-unavailable-too-large')).verdicts.length, 0)
})

test('ledger never invents checks or a merge verdict', () => {
  const m = buildModel(report('ex1-enriched-complete'), f476)
  assert.equal(m.ledger.find((r) => r.label === 'Checks')!.state, 'unknown')
  assert.equal(m.ledger.find((r) => r.label === 'Merge')!.state, 'unknown')
  assert.equal(m.ledger.find((r) => r.label === 'Review')!.text, '2 decisions to review: review state is not read yet')
})

test('the alert comes from a contradiction in the data, absent otherwise', () => {
  assert.match(buildModel(report('ex1-enriched-complete'), f476).alert!.text, /contradicts/)
  assert.equal(buildModel(report('ex5a-stale')).alert, null)
})

test('#33 (analyzers ran): no decision, one caller observation unaddressed, the block stays unexplained', () => {
  const m = buildModel(report('ex7-atlas33-deterministic'), comparison('comparison-atlas33'))
  assert.equal(m.pr, 33)
  assert.equal(m.noAnalyzers, false)
  assert.equal(m.noDecisions, true)
  assert.equal(m.unaddressed.length, 1)
  assert.match(m.unaddressed[0].text, /can_share/)
  assert.equal(m.unexplained[0].path, 'src/share.rs')
  assert.deepEqual(m.unexplained[0].lines.map((l) => `${l.side}${l.line}`), ['old42', 'old43', 'new42', 'new43'])
  assert.equal(buildModel(report('ex1-enriched-complete'), f476).noAnalyzers, false)
})

test('no analyzer has run (inline report): zero decisions say nothing was run, the block stays unexplained', () => {
  const r = { ...report('ex7-atlas33-deterministic'), analyzers: [], unaddressed: [] }
  const c = { ...comparison('comparison-atlas33'), analyzers: [], observations: [] }
  const m = buildModel(r, c)
  assert.equal(m.noAnalyzers, true)
  assert.equal(m.statusWords, 'No analyzer has run for this change yet')
  assert.equal(m.noDecisions, true)
  assert.equal(m.unaddressed.length, 0)
  assert.equal(m.unexplained[0].path, 'src/share.rs')
})

// ST-207 W2-E: model text and declared sources (02b_wave2.md E1 to E3, 02c_wave2b.md "Display")

const hostile = 'safe\u202Etxt\u200B ![x](http://h/?q=1)'
const shown = 'safe[U+202E]txt[U+200B] ![x](http://h/?q=1)'

test('only an analyzer raises the contradiction alert, never a claim of the model', () => {
  const r = report('ex1-enriched-complete')
  const d = r.decisions!.find((x) => x.id === 'd-subsets')!
  const real = d.evidence.find((e) => e.role === 'contradicts')!
  real.support = [{ kind: 'observed', scope: 'analyzer rules' }]
  d.evidence.unshift({ ...real, claim: 'the model says it breaks', support: [{ kind: 'resolved', scope: 'excerpt' }, { kind: 'inferred', scope: 'model' }] })
  assert.equal(buildModel(r, f476).alert!.evidence.claim, real.claim)
  d.evidence = d.evidence.filter((e) => e !== real)
  assert.equal(buildModel(r, f476).alert, null)
})

test('a statement carries the whole quote of its source, unless it is the quote', () => {
  const r = report('ex1-enriched-complete')
  const d = r.decisions!.find((x) => x.id === 'd-subsets')!
  const source = { type: 'git_blob', id: 's.md', revision: 'a'.repeat(40), quote: 'Only admins may share.\nGuests never do.' }
  d.before = { text: 'Only admins may share.', basis: 'inferred', source }
  d.after = { text: 'Only admins may share. Guests never do.', basis: 'declared', source }
  const v = buildModel(r, f476).decisions!.find((x) => x.id === 'd-subsets')!
  assert.deepEqual(v.before!.quote, { text: 'Only admins may share.\nGuests never do.', from: 's.md' })
  assert.equal(v.after!.quote, undefined)
  assert.equal(v.after!.by, 's.md', 'a quote that is the text still says where it comes from')
  assert.equal(v.before!.by, undefined)
  assert.equal(v.risks[0].quote, undefined)
})

test('characters that hide or reorder text are shown, markdown stays literal', () => {
  const r = report('ex1-enriched-complete')
  const d = r.decisions!.find((x) => x.id === 'd-subsets')!
  const source = { type: 'git_blob', id: 's.md', revision: 'a'.repeat(40), quote: hostile }
  d.after = { text: hostile, basis: 'inferred' }
  d.before = { text: 'x', basis: 'inferred', source }
  d.questions = [hostile]
  d.evidence[0].claim = hostile
  const v = buildModel(r, f476).decisions!.find((x) => x.id === 'd-subsets')!
  assert.equal(v.headline, shown)
  assert.equal(v.after!.text, shown)
  assert.equal(v.before!.quote!.text, shown)
  assert.equal(v.questions[0].text, shown)
  assert.ok(v.evidence.some((e) => e.claim === shown))
})

test('declared passages are readable without a model, by role, with their source', () => {
  const r = report('ex2-deterministic-complete')
  const sha = 'b'.repeat(40)
  r.limits.push({ code: 'pr_body_unavailable', text: 'the pull request body is not stored locally' })
  r.declared = [
    { id: 's-commit-1', role: 'unsorted', source: 'commit', ref: { type: 'git_commit', id: sha, revision: sha }, text: hostile },
    { id: 's-doc-9', role: 'target', source: 'cycle_doc', ref: { type: 'git_blob', id: 'a/01_story.md', revision: sha }, section: 'After', path: 'a/01_story.md', range: { start: 9, end: 10 }, text: 'Only admins may share.' },
    { id: 's-doc-5', role: 'prior', source: 'cycle_doc', ref: { type: 'git_blob', id: 'a/01_story.md', revision: sha }, section: 'Before', path: 'a/01_story.md', range: { start: 5, end: 5 }, text: 'Everyone may share.' },
  ]
  const m = buildModel(r, f476)
  assert.deepEqual(m.declared, [
    { role: 'prior', title: 'State before', items: [{ id: 's-doc-5', text: 'Everyone may share.', from: 'a/01_story.md l.5 · Before' }] },
    { role: 'target', title: 'Target', items: [{ id: 's-doc-9', text: 'Only admins may share.', from: 'a/01_story.md l.9–10 · After' }] },
    { role: 'unsorted', title: 'No stated role', items: [{ id: 's-commit-1', text: shown, from: 'commit bbbbbbbbbbbb' }] },
  ])
  assert.equal(m.bodyUnread, true)
  const none = buildModel(report('ex2-deterministic-complete'), f476)
  assert.deepEqual([none.declared, none.bodyUnread], [[], false])
})

test('every bidirectional and zero-width character is shown, ordinary text is not touched', () => {
  const hidden = [0xad, 0x034f, 0x180e, 0x2061, 0x2062, 0x2063, 0x2064, 0xe0001, 0xe0041, 0xe007f, 0x061c, 0x200b, 0x200c, 0x200d, 0x200e, 0x200f, 0x202a, 0x202b, 0x202c, 0x202d, 0x202e, 0x2060, 0x2066, 0x2067, 0x2068, 0x2069, 0xfeff]
  const r = report('ex1-enriched-complete')
  const d = r.decisions!.find((x) => x.id === 'd-subsets')!
  d.questions = [hidden.map((c) => String.fromCodePoint(c)).join('|'), 'é – “q” 漢字 😀\ttab']
  const v = buildModel(r, f476).decisions!.find((x) => x.id === 'd-subsets')!
  assert.equal(v.questions[0].text, hidden.map((c) => `[U+${c.toString(16).toUpperCase().padStart(4, '0')}]`).join('|'))
  assert.equal(v.questions[1].text, 'é – “q” 漢字 😀\ttab')
})
