// The global environment and project filter. Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { followRoute, inScope, INITIAL, reduceScope } from './scope.ts'

test('the filter starts on All with no project', () => {
  assert.deepEqual(INITIAL, { env: 'all', project: null })
})

test('choosing an environment clears the project; choosing a project keeps the environment', () => {
  const s = reduceScope({ env: 'employer', project: 'p' }, { type: 'env', env: 'personal' })
  assert.deepEqual(s, { env: 'personal', project: null })
  assert.deepEqual(reduceScope(s, { type: 'project', project: 'q' }), { env: 'personal', project: 'q' })
  assert.deepEqual(reduceScope({ env: 'personal', project: 'q' }, { type: 'project', project: null }), { env: 'personal', project: null })
})

test('a project action carrying an environment sets the filter to it', () => {
  assert.deepEqual(reduceScope({ env: 'all', project: null }, { type: 'project', project: 'p', env: 'employer' }), { env: 'employer', project: 'p' })
  assert.deepEqual(reduceScope({ env: 'personal', project: null }, { type: 'project', project: null, env: 'employer' }), { env: 'employer', project: null })
})

test('an item is in scope by environment: All takes every one, an item without environment is never hidden', () => {
  assert.equal(inScope({ env: 'all', project: null }, { env: 'personal' }), true)
  assert.equal(inScope({ env: 'employer', project: null }, { env: 'personal' }), false)
  assert.equal(inScope({ env: 'employer', project: null }, { env: 'employer' }), true)
  assert.equal(inScope({ env: 'employer', project: null }, {}), true)
})

test('with a project selected, only that project is in scope', () => {
  const s = { env: 'all' as const, project: 'p' }
  assert.equal(inScope(s, { project: 'p' }), true)
  assert.equal(inScope(s, { project: 'q' }), false)
  assert.equal(inScope(s, {}), false)
})

test('opening a project page sets the project and its environment; leaving it clears the project', () => {
  const all = { env: 'all' as const, project: null }
  assert.deepEqual(followRoute(all, 'app', 'employer'), { type: 'project', project: 'app', env: 'employer' })
  assert.deepEqual(followRoute(all, 'app', 'other'), { type: 'project', project: 'app' })
  assert.equal(followRoute(all, 'app', undefined), null)
  assert.equal(followRoute({ env: 'employer', project: 'app' }, 'app', 'employer'), null)
  assert.deepEqual(followRoute({ env: 'employer', project: 'app' }, undefined, undefined), { type: 'project', project: null })
  assert.equal(followRoute(all, undefined, undefined), null)
})
