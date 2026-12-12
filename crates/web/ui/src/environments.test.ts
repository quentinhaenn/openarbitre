import assert from 'node:assert/strict'
import { test } from 'node:test'
import { canConnect, hoursToMinutes, minutesToHours, shownCalendars, toEnvironments, toGoogle, totalText } from './environments.ts'

test('both environments are listed, an absent one not connected', () => {
  assert.deepEqual(toEnvironments({ environments: [{ environment: 'employer', account: 'a@example.com', calendars: ['primary'], connected: true, implicit: false }] }), [
    { environment: 'employer', account: 'a@example.com', calendars: ['primary'], connected: true },
    { environment: 'personal', calendars: [], connected: false },
  ])
  assert.equal(toEnvironments({}).length, 2)
  assert.equal(toEnvironments({ environments: [{ environment: 'employer', account: 'a@x.com', connected: true, implicit: true }] })[0].implicit, true)
})

test('hours become minutes in quarter hours, anything else is invalid', () => {
  assert.equal(hoursToMinutes('8', 'employer'), 480)
  assert.equal(hoursToMinutes('0.25', 'employer'), 15)
  assert.equal(hoursToMinutes('7,5', 'employer'), 450)
  assert.equal(hoursToMinutes('24', 'employer'), 1440)
  for (const bad of ['24.5', 'abc', '', '0.3', '-1', '1e1']) assert.equal(hoursToMinutes(bad, 'employer'), null, bad)
  assert.equal(hoursToMinutes('0', 'employer'), null)
  assert.equal(hoursToMinutes('0', 'personal'), 0)
})

test('minutes show as hours, the total as hours', () => {
  assert.equal(minutesToHours(240), '4')
  assert.equal(minutesToHours(90), '1.5')
  assert.equal(totalText(480, 240), '12 h')
})

test('Connect Google is off without the action and while a connect runs', () => {
  assert.equal(canConnect(false, null), false)
  assert.equal(canConnect(true, toGoogle({ state: 'running', environment: 'employer' })), false)
  assert.equal(canConnect(true, toGoogle({ state: 'failed', environment: 'employer', refusal: 'calendar_client_missing' })), true)
  assert.equal(canConnect(true, null), true)
})

test('the consent link is kept only on a Google page', () => {
  assert.equal(toGoogle({ state: 'running', environment: 'employer', url: 'https://accounts.google.com/o/oauth2/v2/auth?x=1' })!.url, 'https://accounts.google.com/o/oauth2/v2/auth?x=1')
  assert.equal(toGoogle({ state: 'running', environment: 'employer', url: 'https://evil.example/' })!.url, undefined)
  assert.equal(toGoogle({ state: 'failed', reason: 'No client.' })!.reason, 'No client.')
  assert.equal(toGoogle({ state: 'weird' }), null)
})

test('a bound account with no stored calendar reads primary', () => {
  assert.deepEqual(shownCalendars({ environment: 'employer', account: 'a@x.com', calendars: [], connected: true }), ['primary'])
  assert.deepEqual(shownCalendars({ environment: 'personal', calendars: [], connected: false }), [])
  assert.deepEqual(shownCalendars({ environment: 'employer', account: 'a@x.com', calendars: ['t@x.com'], connected: true }), ['t@x.com'])
})

import { resumeEnv, shouldReport } from './environments.ts'

test('a_running_connection_resumes_its_environment', () => {
  assert.equal(resumeEnv({ state: 'running', environment: 'employer' }), 'employer')
})

test('done_failed_and_none_do_not_resume', () => {
  assert.equal(resumeEnv({ state: 'done', environment: 'employer' }), null)
  assert.equal(resumeEnv({ state: 'failed', environment: 'employer' }), null)
  assert.equal(resumeEnv({ state: 'none' }), null)
  assert.equal(resumeEnv(null), null)
  assert.equal(resumeEnv({ state: 'running' }), null)
})

test('a_result_is_reported_once', () => {
  assert.equal(shouldReport({ state: 'done', at: 1796761335583 }, 1796000000000), true)
  assert.equal(shouldReport({ state: 'done', at: 1796761335583 }, 1796761335583), false)
  assert.equal(shouldReport({ state: 'running', at: 1796761335583 }, 1796000000000), false)
})

test('no_timestamp_is_reported_only_on_the_poll_path', () => {
  assert.equal(shouldReport({ state: 'done' }, undefined, false), false)
  assert.equal(shouldReport({ state: 'done' }, undefined, true), true)
})

test('toGoogle_keeps_the_timestamp', () => {
  assert.equal(toGoogle({ state: 'done', at: 5 })?.at, 5)
})
