import assert from 'node:assert/strict'
import { test } from 'node:test'
import { pending, rows, used, type Inputs } from './onboarding.ts'
import type { ProjectRow } from './projects.ts'
import type { SetupRepo } from './setup.ts'

const env = (environment: string, connected: boolean) => ({ environment, calendars: [], connected })
const proj = { name: 'p', environment: 'employer', repos: ['r'] } as ProjectRow
const repo = (state: string, trusted = true) => ({ repo: 'r', name: 'r', key: 'k', trusted, state, summary: '', items: [], dropped: [] }) as SetupRepo
const full: Inputs = { authenticators: 1, accounts: { employer: 'me' }, envs: [env('employer', true), env('personal', false)], capacity: [480, 0], projects: [proj], setup: { p: [repo('ended')] } }
const by = (i: Inputs, id: string) => rows(i).find((r) => r.id === id)!

test('everything set: all done, personal unused so it never blocks', () => {
  assert.deepEqual(rows(full).map((r) => r.state), ['done', 'done', 'done', 'done', 'done', 'done'])
  assert.equal(pending(rows(full)), false)
  assert.deepEqual(used(full), ['employer'])
})

test('a used environment missing a row is to do and named', () => {
  const i = { ...full, capacity: [480, 60] }
  assert.equal(by(i, 'github').state, 'todo')
  assert.equal(by(i, 'github').detail, 'To do for: personal.')
  assert.equal(by(i, 'google').detail, 'To do for: personal.')
  assert.equal(by(i, 'capacity').state, 'done')
})

test('no environment in use yet: the per-environment rows are to do', () => {
  const i = { ...full, accounts: {}, envs: [env('employer', false), env('personal', false)], capacity: [0, 0] }
  assert.deepEqual(rows(i).slice(1, 4).map((r) => r.state), ['todo', 'todo', 'todo'])
})

test('a read that failed is unknown, never done', () => {
  const none: Inputs = { authenticators: null, accounts: null, envs: null, capacity: null, projects: null, setup: null }
  assert.deepEqual(rows(none).map((r) => r.state), ['unknown', 'unknown', 'unknown', 'unknown', 'unknown', 'unknown'])
  assert.equal(pending(rows(none)), true)
})

test('no enrolled key, no repos, untrusted or running setup are to do', () => {
  assert.equal(by({ ...full, authenticators: 0 }, 'presence').state, 'todo')
  assert.equal(by({ ...full, projects: [{ ...proj, repos: [] }] }, 'project').state, 'todo')
  assert.equal(by({ ...full, setup: { p: [repo('ended', false)] } }, 'setup').state, 'todo')
  assert.equal(by({ ...full, setup: { p: [repo('running')] } }, 'setup').detail, 'To do: r.')
  assert.equal(by({ ...full, setup: null }, 'setup').state, 'unknown')
})

test('the Google row carries the client-file hint', () => {
  assert.match(by(full, 'google').fix, /google-client\.json.*FULL client_id/)
})

test('a read still pending (null) beside a used environment reads unknown and does not throw', () => {
  const i: Inputs = { ...full, capacity: null }
  assert.equal(by(i, 'capacity').state, 'unknown')
  const j: Inputs = { ...full, accounts: null, envs: [env('employer', true), env('personal', false)] }
  assert.equal(by(j, 'github').state, 'unknown')
  assert.equal(by({ ...full, envs: null }, 'google').state, 'unknown')
})
