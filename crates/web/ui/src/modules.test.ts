// Rows of Settings › Modules and the greyed link (ST-65). Run: node --test src/
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { href, parseRoute } from './route.ts'
import { describe, label, note, offSentence, unofferedTail } from './modules.ts'

test('a turn-off says the data is kept, a turn-on lists the problems', () => {
  assert.deepEqual(note({ ok: true, data: { enabled: false, changed: true } }), ['Data is kept.'])
  assert.deepEqual(note({ ok: true, data: { enabled: true, problems: [{ problem: 'bad_field', message: 'x is wrong' }] } }), ['bad_field: x is wrong'])
  assert.deepEqual(note({ ok: true, data: { enabled: true, problems: [] } }), [])
})

test('a refusal shows the server text; nothing sent shows nothing', () => {
  assert.deepEqual(note({ ok: false, id: 'presence_required', message: 'open the presence window first' }), ['open the presence window first'])
  assert.deepEqual(note(null), [])
})

test('the module-off sentence names the module and the link opens Settings on it', () => {
  assert.equal(offSentence('agents'), 'This needs the Agents module, which is off.')
  assert.equal(href({ page: 'settings', m: 'agents' }), '#/settings?m=agents')
  assert.deepEqual(parseRoute('#/settings?m=agents'), { page: 'settings', project: undefined, g: undefined, m: 'agents', sel: undefined, layer: undefined, at: undefined })
  assert.equal(label('agents'), 'Agents')
  assert.equal(describe('zzz'), 'No description')
})

test('an unserved part claims nothing while the service is still answering', () => {
  assert.equal(unofferedTail('loading'), 'checking what the local service offers…')
  assert.equal(unofferedTail('live'), 'the local service does not offer this yet.')
  assert.equal(unofferedTail('down'), 'the local service is not answering.')
})
