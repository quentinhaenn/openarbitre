import assert from 'node:assert/strict'
import { test } from 'node:test'
import { askCheck } from './askCheck.ts'
import { toSession } from './model.ts'

const ses = (id: string, state: string) => toSession({ id, state })!
const card = { id: 'g1', title: 'Deploy it', session: 's1', verified: true }

test('the depositing session gets the fixed text', () => {
  assert.deepEqual(askCheck(card, [ses('s0', 'active'), ses('s1', 'active')]), {
    t: 'send',
    session: 's1',
    text: 'Your last run of Deploy it (g1) ended with an unknown outcome; check its live state and report.',
  })
  assert.equal(askCheck(card, [ses('s1', 'inactive')]).t, 'send')
})

test('a gone, ended, unverified or unnamed session greys the button with a reason', () => {
  assert.deepEqual(askCheck(card, [ses('s0', 'active')]), { t: 'grey', why: 'The session that ran it is gone.' })
  assert.deepEqual(askCheck(card, []), { t: 'grey', why: 'The session that ran it is gone.' })
  assert.deepEqual(askCheck(card, [ses('s1', 'stopped')]), { t: 'grey', why: 'The session that ran it has ended.' })
  assert.deepEqual(askCheck(card, [ses('s1', 'not_found')]), { t: 'grey', why: 'The session that ran it has ended.' })
  assert.deepEqual(askCheck({ ...card, verified: false }, [ses('s1', 'active')]), { t: 'grey', why: 'No session is known to have run it.' })
  assert.deepEqual(askCheck({ ...card, session: '' }, [ses('s1', 'active')]), { t: 'grey', why: 'No session is known to have run it.' })
})
