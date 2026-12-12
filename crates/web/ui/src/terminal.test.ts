import assert from 'node:assert/strict'
import { test } from 'node:test'
import { colsFor, rowsFor, decode, dirsOf, endSentence, refusalSentence } from './terminal.ts'

test('a shell opens in a repository of a project or a copy of a session, once each', () => {
  const projects = { projects: [{ name: 'api', repos: ['/w/api', '/w/shared'] }, { name: 'web', repos: ['/w/shared'] }] }
  const sessions = { sessions: [{ id: 's1', copy: '/c/s1' }, { id: 's2', copy: '' }, { id: 's3' }] }
  assert.deepEqual(dirsOf(projects, sessions), [
    { path: '/w/api', label: 'api · api' },
    { path: '/w/shared', label: 'api · shared' },
    { path: '/c/s1', label: 'session s1 · s1' },
  ])
  assert.deepEqual(dirsOf({}, {}), [])
})

test('each refusal id and end reason has its sentence', () => {
  assert.equal(refusalSentence('presence_required', 'x'), 'Open the Touch ID window to use a terminal.')
  assert.equal(refusalSentence('terminal_dir_invalid', 'x'), 'A shell opens only in a project repository or a session copy.')
  assert.equal(refusalSentence('terminal_unknown', 'x'), 'This terminal has ended.')
  assert.equal(refusalSentence('other', 'the server said'), 'the server said')
  assert.equal(endSentence('exited'), 'The shell ended.')
  assert.equal(endSentence('window'), 'The Touch ID window closed: the shell was closed.')
  assert.equal(endSentence('idle'), 'The shell was closed after 2 minutes without a page.')
  assert.equal(endSentence('closed'), '')
})

test('columns follow the width within the server bounds', () => {
  assert.equal(colsFor(800, 8), 100)
  assert.equal(colsFor(100, 8), 20)
  assert.equal(colsFor(9000, 8), 400)
  assert.equal(colsFor(800, 0), 400)
})

test('an out reply decodes from base64url without padding', () => {
  assert.deepEqual([...decode('aGk')], [104, 105])
  assert.deepEqual([...decode('_-8')], [255, 239])
  assert.deepEqual([...decode('')], [])
})

test('a lost secret reads like a closed window', () => {
  assert.equal(refusalSentence('presence_secret', 'x'), 'Open the Touch ID window to use a terminal.')
})

test('rows follow the height, within 5 to 200', () => {
  assert.equal(rowsFor(320, 16), 20)
  assert.equal(rowsFor(10, 16), 5)
  assert.equal(rowsFor(99999, 16), 200)
})

import { nextPause, OUT_WAIT_MS, outBody } from './terminal.ts'

test('out_asks_for_the_long_poll', () => {
  assert.deepEqual(outBody(7), { from: 7, wait: 25000 })
  assert.equal(OUT_WAIT_MS, 25000)
})

test('no_pause_between_long_polls', () => {
  assert.equal(nextPause(false), 0)
  assert.equal(nextPause(true), 1000)
})
