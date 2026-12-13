import assert from 'node:assert/strict'
import { test } from 'node:test'
import { acceptInput, acceptTargets, allAccepted, cardless, cardsOf, CEILING, UNASSIGNED } from './cards.ts'

const card = (role: string, actions: string[], accepted: boolean) => ({ role, mode: 'auto', tools: '', actions, output: actions[0], question: actions[0], digest: 'd1', accepted })

test('cards come in the server order, with the digest and accepted flag', () => {
  const rows = cardsOf({ ok: true, data: { project: 'p', cards: [card('reviewer', ['agents.chantier.review'], true), card('codeur', ['agents.chantier.submit'], false)] } }, [])!
  assert.deepEqual(rows.map((r) => [r.role, r.accepted, r.digest]), [['reviewer', true, 'd1'], ['codeur', false, 'd1']])
  assert.deepEqual(rows[0].actions, [{ name: 'agents.chantier.review' }])
})

test('an action of a disabled module is marked with that module; an enabled or unknown one is not', () => {
  const rows = cardsOf({ ok: true, data: { cards: [card('r', ['kg.node.add', 'plan.week', 'agents.x'], true)] } }, [{ id: 'kg', enabled: false }, { id: 'plan', enabled: true }])!
  assert.deepEqual(rows[0].actions, [{ name: 'kg.node.add', offModule: 'kg' }, { name: 'plan.week' }, { name: 'agents.x' }])
})

test('a failed or missing read, or a card with no role, gives nothing', () => {
  assert.equal(cardsOf(null, []), null)
  assert.equal(cardsOf({ ok: false, id: 'x', message: 'm' }, []), null)
  assert.deepEqual(cardsOf({ ok: true, data: { cards: [{ actions: [] }] } }, []), [])
})

test('accepted means at least one card and all accepted; none is not accepted', () => {
  const row = (accepted: boolean) => cardsOf({ ok: true, data: { cards: [card('a', ['x.y'], accepted)] } }, [])![0]
  assert.equal(allAccepted([row(true), row(true)]), true)
  assert.equal(allAccepted([row(true), row(false)]), false)
  assert.equal(allAccepted([]), false)
})

test('one Accept row per project then the unassigned row, blanks and duplicates dropped', () => {
  assert.deepEqual(acceptTargets(['b', 'a', 'b', ' ']), [
    { project: 'b', label: 'b' },
    { project: 'a', label: 'a' },
    { project: 'unassigned', label: 'Without a project (my agent, setup)' },
  ])
  assert.deepEqual(acceptTargets([]), [{ project: UNASSIGNED, label: 'Without a project (my agent, setup)' }])
})

test('the Accept input carries the trimmed project; blank is refused', () => {
  assert.deepEqual(acceptInput(' p1 '), { project: 'p1' })
  assert.deepEqual(acceptInput('unassigned'), { project: 'unassigned' })
  assert.equal(acceptInput('  '), null)
})

test('declared roles without a card are listed in declaration order', () => {
  const rows = cardsOf({ ok: true, data: { cards: [card('reviewer', ['x.y'], true)] } }, [])!
  assert.deepEqual(cardless(['qa', 'reviewer', 'ops'], rows), ['qa', 'ops'])
  assert.deepEqual(cardless([], rows), [])
})

test('the ceiling sentence says Anvil, not the machine', () => {
  assert.match(CEILING, /not what it can do on the machine/)
  assert.match(CEILING, /Bash, files and network/)
})
