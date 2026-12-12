import assert from 'node:assert/strict'
import { test } from 'node:test'
import { addNodeInput, answerInput, byClass, classLabel, classPills, inScope, inspect, linkInput, mergePage, neighbours, readInput, scopeOf, searchInput, supersedeInput, toNode, toPage, toQuestions, toQuestionShow, traceInput, type KgNode, type NodeForm } from './kg.ts'

const n = (id: string, cls = 'Decision', extra: Partial<KgNode> = {}): KgNode => ({ id, cls, statement: `s ${id}`, withdrawn: false, ...extra })

test('a_node_row_is_read_and_one_without_id_or_statement_is_dropped', () => {
  assert.deepEqual(toNode({ id: 'D1', class: 'Finding', statement: 'x', polarity: 'negative', environment: 'employer', project: 'acme', by: 'pilot', withdrawn: true }), { id: 'D1', cls: 'Finding', statement: 'x', polarity: 'negative', environment: 'employer', project: 'acme', by: 'pilot', name: undefined, withdrawn: true, freshness: undefined })
  assert.equal(toNode({ class: 'Finding', statement: 'x' }), null)
  assert.equal(toNode({ id: 'a', class: 'Finding' }), null)
})

test('a_page_keeps_its_nodes_and_the_next_token', () => {
  const p = toPage({ results: [{ id: 'a', class: 'Decision', statement: 'x' }, { class: 'Decision' }, { id: 'b', class: 'Concept', statement: 'y' }], next: '00ff:b' })
  assert.deepEqual(p.nodes.map((x) => x.id), ['a', 'b'])
  assert.equal(p.next, '00ff:b')
  assert.equal(toPage({ results: [] }).next, undefined)
})

test('the_next_page_is_appended_without_a_repeat_and_ends_without_a_token', () => {
  const m = mergePage([n('a'), n('b')], { nodes: [n('b'), n('c')], next: undefined })
  assert.deepEqual(m.nodes.map((x) => x.id), ['a', 'b', 'c'])
  assert.equal(m.next, undefined)
  assert.equal(mergePage([n('a')], { nodes: [n('b')], next: 'tok' }).next, 'tok')
})

test('the_search_input_trims_words_and_sends_project_and_page_only_when_set', () => {
  assert.deepEqual(searchInput('  cache ', { mode: 'all' }), { words: 'cache' })
  assert.deepEqual(searchInput('cache', { mode: 'env' }), { words: 'cache' })
  assert.deepEqual(searchInput('cache', { mode: 'project', project: 'acme' }, 'tok'), { words: 'cache', project: 'acme', page: 'tok' })
})

test('the_scope_mode_follows_the_global_project', () => {
  assert.deepEqual(scopeOf({ env: 'employer', project: null }), { mode: 'all' })
  assert.deepEqual(scopeOf({ env: 'all', project: 'acme' }), { mode: 'project', project: 'acme' })
})

test('scope_modes_over_the_node_scope_fields', () => {
  const envNode = n('e', 'Convention', { environment: 'employer' })
  const inAcme = n('a', 'Finding', { environment: 'employer', project: 'acme' })
  const inOther = n('o', 'Finding', { environment: 'employer', project: 'other' })
  const pers = n('p', 'Concept', { environment: 'personal' })
  assert.deepEqual([envNode, inAcme, inOther, pers].map((x) => inScope({ mode: 'all' }, 'all', x)), [true, true, true, true])
  assert.deepEqual([envNode, inAcme, inOther, pers].map((x) => inScope({ mode: 'env' }, 'all', x)), [true, false, false, true])
  assert.deepEqual([envNode, inAcme, inOther, pers].map((x) => inScope({ mode: 'project', project: 'acme' }, 'all', x)), [true, true, false, true])
  assert.deepEqual([envNode, inAcme, inOther, pers].map((x) => inScope({ mode: 'all' }, 'personal', x)), [false, false, false, true])
})

test('a_node_whose_scope_is_not_read_yet_shows_in_every_mode', () => {
  assert.equal(inScope({ mode: 'env' }, 'personal', n('x')), true)
  assert.equal(inScope({ mode: 'project', project: 'acme' }, 'employer', n('x')), true)
})

test('class_pills_count_each_class_after_All', () => {
  const nodes = [n('a', 'Decision'), n('b', 'Decision'), n('c', 'Finding')]
  assert.deepEqual(classPills(nodes), [{ cls: 'All', count: 3 }, { cls: 'Decision', count: 2 }, { cls: 'Finding', count: 1 }, { cls: 'Hypothesis', count: 0 }, { cls: 'Convention', count: 0 }, { cls: 'Concept', count: 0 }, { cls: 'Question', count: 0 }])
  assert.deepEqual(byClass(nodes, 'Decision').map((x) => x.id), ['a', 'b'])
  assert.equal(byClass(nodes, 'All').length, 3)
})

test('the_polarity_shows_after_the_class', () => {
  assert.equal(classLabel(n('a', 'Finding', { polarity: 'negative' })), 'Finding (-)')
  assert.equal(classLabel(n('a', 'Finding', { polarity: 'positive' })), 'Finding (+)')
  assert.equal(classLabel(n('a', 'Decision')), 'Decision')
})

const read = {
  id: 'D1', class: 'Decision', statement: 'use sqlite', environment: 'employer', project: 'acme', by: 'agent:s7', withdrawn: false,
  neighbours: [
    { id: 'F2', class: 'Finding', statement: 'f2', reason: 'hop2' },
    { id: 'D1', class: 'Decision', statement: 'use sqlite', reason: 'hop1' },
    { id: 'C1', class: 'Concept', statement: 'c1', reason: 'hop1' },
    { id: 'F2', class: 'Finding', statement: 'f2', reason: 'hop1' },
    { id: 'A0', class: 'Finding', statement: 'a0', reason: 'hop1' },
  ],
}

test('neighbours_exclude_the_node_dedupe_by_nearest_hop_and_sort', () => {
  assert.deepEqual(neighbours(read).map((x) => [x.node.id, x.hop]), [['A0', 1], ['C1', 1], ['F2', 1]])
  assert.deepEqual(neighbours({ ...read, neighbours: [{ id: 'X', class: 'Concept', statement: 'x', reason: 'hop3' }, { id: 'Y', class: 'Concept', statement: 'y', reason: 'hop2' }] }).map((x) => [x.node.id, x.hop]), [['Y', 2], ['X', 3]])
  assert.deepEqual(neighbours({ id: 'D1', class: 'Decision', statement: 's' }), [])
})

test('the_inspector_says_who_wrote_it_where_it_lives_and_how_fresh_it_is', () => {
  const i = inspect(read)!
  assert.equal(i.provenance, 'agent s7')
  assert.equal(i.scope, 'employer / acme')
  assert.equal(i.freshness, 'fresh')
  assert.equal(i.mark, 'Decision')
  assert.equal(inspect({ id: 'E', class: 'Finding', statement: 's', environment: 'personal', by: 'pilot', polarity: 'negative' })!.scope, 'personal / environment')
  assert.equal(inspect({ id: 'E', class: 'Finding', statement: 's', environment: 'personal', by: 'pilot', polarity: 'negative' })!.provenance, 'you')
  assert.equal(inspect({ ...read, withdrawn: true })!.freshness, 'withdrawn')
  assert.equal(inspect({ ...read, freshness: 'to_recheck' })!.freshness, 'to_recheck')
  assert.equal(inspect({}), null)
})

test('the_read_input_asks_for_one_hop_unless_told', () => {
  assert.deepEqual(readInput('D1'), { id: 'D1', hops: 1 })
  assert.deepEqual(readInput('D1', 3), { id: 'D1', hops: 3 })
  assert.deepEqual(readInput('D1', 9), { id: 'D1', hops: 3 })
})

const form: NodeForm = { cls: 'Decision', statement: ' Use sqlite ', polarity: '', name: '', level: 'project', project: 'acme', environment: 'employer', concerns: [] }

test('add_node_input_per_class_and_level', () => {
  assert.deepEqual(addNodeInput(form), { class: 'Decision', statement: 'Use sqlite', project: 'acme' })
  assert.deepEqual(addNodeInput({ ...form, level: 'environment' }), { class: 'Decision', statement: 'Use sqlite', environment: 'employer' })
  assert.deepEqual(addNodeInput({ ...form, cls: 'Finding', polarity: 'negative', concerns: ['file:r:a.rs'] }), { class: 'Finding', statement: 'Use sqlite', polarity: 'negative', project: 'acme', links: ['concerns:file:r:a.rs'] })
  assert.deepEqual(addNodeInput({ ...form, cls: 'Concept', name: ' db ' }), { class: 'Concept', statement: 'Use sqlite', name: 'db', project: 'acme' })
})

test('add_node_input_is_null_where_the_engine_would_refuse', () => {
  assert.equal(addNodeInput({ ...form, statement: '   ' }), null)
  assert.equal(addNodeInput({ ...form, statement: 'x'.repeat(2001) }), null)
  assert.notEqual(addNodeInput({ ...form, statement: 'x'.repeat(2000) }), null)
  assert.equal(addNodeInput({ ...form, cls: 'Finding', polarity: 'positive', concerns: [] }), null)
  assert.equal(addNodeInput({ ...form, cls: 'Concept', name: ' ' }), null)
  assert.equal(addNodeInput({ ...form, project: '' }), null)
})

test('link_supersede_trace_and_answer_inputs', () => {
  assert.deepEqual(linkInput('D1', 'motivates', 'F2'), { s: 'D1', rel: 'motivates', o: 'F2' })
  assert.equal(linkInput('D1', ' ', 'F2'), null)
  assert.equal(linkInput('', 'concerns', 'F2'), null)
  assert.deepEqual(supersedeInput('D1', ' better '), { id: 'D1', statement: 'better' })
  assert.equal(supersedeInput('D1', ''), null)
  assert.deepEqual(traceInput('D1'), { id: 'D1' })
  assert.deepEqual(answerInput('Q1', ' keep both '), { id: 'Q1', statement: 'keep both' })
  assert.equal(answerInput('Q1', 'x'.repeat(2001)), null)
  assert.equal(answerInput('Q1', '  '), null)
})

test('questions_and_their_show', () => {
  const qs = toQuestions({ questions: [{ id: 'Q1', class: 'Question', statement: 'which db?', state: 'open' }, { class: 'Question' }] })
  assert.deepEqual(qs.map((q) => [q.id, q.state]), [['Q1', 'open']])
  assert.deepEqual(toQuestionShow({ raises: ['D1', 7, 'D2'], answers: ['D3'] }), { raises: ['D1', 'D2'], answers: ['D3'] })
})
