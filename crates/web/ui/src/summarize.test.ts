import assert from 'node:assert/strict'
import { test } from 'node:test'
import { summarizeInput } from './summarize.ts'

test('diff.summarize takes the locator and the head of the pull request', () => {
  assert.deepEqual(summarizeInput('acme/app#7', 'abc123'), { pr: 'acme/app#7', head: 'abc123' })
})
