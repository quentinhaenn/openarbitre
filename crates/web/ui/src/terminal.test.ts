import assert from 'node:assert/strict'
import { test } from 'node:test'
import { colsFor, decode, endSentence, refusalSentence, streamError } from './terminal.ts'

test('a stream event decodes from base64url without padding', () => {
  assert.deepEqual([...decode('aGk')], [104, 105])
  assert.deepEqual([...decode('MDEyMzQ1Njc4OQ')], [...new TextEncoder().encode('0123456789')])
  assert.deepEqual([...decode('_-8')], [255, 239])
  assert.deepEqual([...decode('')], [])
})

test('each refusal id and end reason has its sentence', () => {
  assert.equal(refusalSentence('presence_required', 'x'), 'Open the Touch ID window to use a terminal.')
  assert.equal(refusalSentence('terminal_session_invalid', 'x'), 'This session is not running.')
  assert.equal(refusalSentence('terminal_limit', 'x'), 'A terminal is open on this session already, or two are open: close one first.')
  assert.equal(refusalSentence('terminal_unknown', 'x'), 'This terminal has ended.')
  assert.equal(refusalSentence('terminal_input_invalid', 'x'), 'The terminal could not take that size.')
  assert.equal(refusalSentence('other', 'the server said'), 'the server said')
  assert.equal(endSentence('window'), 'The Touch ID window closed: the terminal was closed.')
  assert.equal(endSentence('exited'), 'The program in the terminal ended.')
  assert.equal(endSentence('idle'), 'The terminal was closed after 2 minutes without a page.')
  assert.equal(endSentence('replaced'), 'This terminal was opened in another panel.')
  assert.equal(endSentence('shutdown'), 'OpenArbitre stopped: the terminal was closed.')
  assert.equal(endSentence('failed'), 'The terminal could not start.')
  assert.equal(endSentence('closed'), '')
})

test('a stream error says reconnecting, the window, or lost', () => {
  assert.equal(streamError(true, false), 'Reconnecting…')
  assert.equal(streamError(false, false), 'Open the Touch ID window to use a terminal.')
  assert.equal(streamError(false, true), 'Connection lost.')
  assert.equal(streamError(false, null), 'Connection lost.')
})

test('columns follow the width within the server bounds', () => {
  assert.equal(colsFor(800, 8), 100)
  assert.equal(colsFor(100, 8), 20)
  assert.equal(colsFor(9000, 8), 400)
  assert.equal(colsFor(800, 0), 400)
})
