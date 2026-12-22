import assert from 'node:assert/strict'
import { test } from 'node:test'
import { outcomeLine, toCard } from './card.ts'
import { toSession } from './model.ts'
import {
  agentRequest, checksWords, blockerWords, confirmText, defaultTitle, githubUrl, holder, locatorText, mergeAnywayOffered, mergedText, mergeInput, mergeOff, PR_SENTENCE, prsOfProject, projectOf, roleWords, toAccounts, usableLogins, toConnect, toDecisions, decisionsNote, toPrList,
} from './prs.ts'

const pr = { locator: 'acme/app#7', headRef: 'an/login/s-aaaaaaaaaaaa', crossRepo: false }
const session = (o: object) => toSession({ id: 's1', role: 'Login hotfix', state: 'active', branch: 'an/login/s-aaaaaaaaaaaa', chantier: 'login', ...o })!
const request = (o: object) =>
  toCard({ id: 'cf9c1111', form: 'authorize', state: 'waiting', playable: true, modified_at: 1, scope: 'merge', objects: [{ kind: 'code_review', locator: 'acme/app#7' }], ...o })!

test('the list is decoded as text, with roles, checks and the blocker', () => {
  const l = toPrList({
    environment: 'employer',
    viewer: 'pilot',
    truncated: true,
    prs: [
      { locator: 'acme/app#7', head: 'a'.repeat(40), title: 'Fix <img onerror=x>', checks: 'success', roles: ['assignee', 'review_requested'], additions: 18, deletions: 4, items: [{ name: 'ci', state: 'success' }], blocker: 'pr_behind', blocker_message: 'x' },
      { title: 'no locator' },
    ],
  })!
  assert.equal(l.prs.length, 1)
  assert.equal(l.prs[0].title, 'Fix <img onerror=x>')
  assert.equal(roleWords(l.prs[0].roles), 'Assigned · Review requested')
  assert.equal(roleWords(['authored']), 'Yours')
  assert.equal(blockerWords(l.prs[0]), 'The branch is behind its base.')
  assert.equal(l.truncated, true)
  assert.equal(toPrList({ viewer: 'x' }), null)
})

test('connect status: the state, the code, the login; a foreign URL is dropped', () => {
  assert.deepEqual(toConnect({ state: 'running', environment: 'employer', code: 'AB12-CD34', url: 'https://github.com/login/device' }), { state: 'running', environment: 'employer', code: 'AB12-CD34', url: 'https://github.com/login/device', login: undefined, reason: undefined })
  assert.equal(toConnect({ state: 'running', environment: 'employer', url: 'https://evil.example/x' })?.url, undefined)
  assert.equal(toConnect({ state: 'done', environment: 'personal', login: 'me' })?.login, 'me')
  assert.equal(toConnect({ state: 'failed', environment: 'personal', refusal: 'login_timeout', reason: 'too long' })?.reason, 'too long')
  assert.equal(toConnect({ state: 'weird', environment: 'personal' }), null)
  assert.equal(toConnect({ state: 'done' }), null)
})

test('accounts: only the set environments', () => {
  assert.deepEqual(toAccounts({ accounts: [{ environment: 'employer', login: 'emp' }, { environment: 'personal' }] }), { employer: 'emp' })
})

test('logins offered: those gh knows that no environment holds yet', () => {
  const d = { logins: [{ login: 'Emp', active: true }, { login: 'perso', active: false }, { login: 'free', active: false }] }
  assert.deepEqual(usableLogins(d, { employer: 'emp', personal: 'PERSO' }), ['free'])
  assert.deepEqual(usableLogins(d, {}), ['Emp', 'perso', 'free'])
  assert.deepEqual(usableLogins({}, {}), [])
})

test('the holder is the session on the head branch, never for a fork, the last listed wins', () => {
  assert.equal(holder(pr, [session({ id: 'a' }), session({ id: 'b' })])?.id, 'b')
  assert.equal(holder(pr, [session({ branch: 'other' })]), null)
  assert.equal(holder({ ...pr, crossRepo: true }, [session({})]), null)
  assert.equal(holder(pr, null), null)
  assert.equal(holder({ ...pr, headRef: '' }, [session({ branch: '' })]), null)
})

test('the project comes from the holder, else the request, else none', () => {
  const at = { session: (id: string) => `P-${id}`, request: (id: string) => ({ project: `Q-${id}` }) }
  assert.equal(projectOf(session({}), request({}), at, 'No project'), 'P-s1')
  assert.equal(projectOf(null, request({}), at, 'No project'), 'Q-cf9c1111')
  assert.equal(projectOf(null, null, at, 'No project'), 'No project')
})

test('an agent request is an active merge request citing this PR, nothing else', () => {
  assert.equal(agentRequest(pr, [request({})])?.id, 'cf9c1111')
  assert.equal(agentRequest({ ...pr, locator: 'Acme/App#7' }, [request({})])?.id, 'cf9c1111', 'GitHub ignores the case')
  assert.equal(agentRequest(pr, [request({ scope: 'production' })]), null)
  assert.equal(agentRequest(pr, [request({ objects: [{ kind: 'code_review', locator: 'acme/app#8' }] })]), null)
  assert.equal(agentRequest(pr, [request({ objects: [{ kind: 'ci_run', locator: 'acme/app#7' }] })]), null)
})

test('a merge asks once, naming the session and the unvalidated step', () => {
  assert.equal(confirmText(session({}), 'Plan', 'release'), 'The session Login hotfix is still working on this branch. The step “Plan” of its story is not validated yet. Merge into release anyway?')
  assert.equal(confirmText(session({ state: 'waiting_permission' }), '', 'release'), 'The session Login hotfix is still waiting for your permission on this branch. Merge into release anyway?')
  assert.equal(confirmText(session({ state: 'stopped' }), 'Plan', 'release'), 'The step “Plan” of its story is not validated yet. Merge into release anyway?')
  assert.equal(confirmText(session({ state: 'stopped' }), '', 'release'), null)
  assert.equal(confirmText(null, 'Plan', 'main'), null)
})

test('a refused merge into another branch says to read it again', () => {
  assert.deepEqual(PR_SENTENCE.pr_target_moved, ['the pull request now merges into another branch than the one you saw: read it again before merging.', true])
})

test('the merge input carries the reason only when there is one, never a decision', () => {
  const p = { locator: 'acme/app#7', head: 'a'.repeat(40), base: 'release' }
  assert.deepEqual(mergeInput('employer', p, 't', '', '  '), { environment: 'employer', locator: 'acme/app#7', head: 'a'.repeat(40), base: 'release', title: 't', message: '' })
  const o = mergeInput('personal', p, 't', 'm', ' hotfix ')
  assert.equal(o.override_reason, 'hotfix')
  assert.equal('decision_state' in o, false)
})

test('Merge anyway is offered for a failed or unreadable summary only', () => {
  assert.equal(mergeAnywayOffered('pr_decision_failed'), true)
  assert.equal(mergeAnywayOffered('pr_decision_unreadable'), true)
  for (const id of ['pr_draft', 'pr_checks_failed', 'pr_head_moved', 'pr_override_reason_invalid']) assert.equal(mergeAnywayOffered(id), false, id)
})

test('every refusal id of the server has a plain sentence', () => {
  const ids = ['pr_input_invalid', 'pr_not_found', 'pr_not_open', 'pr_head_moved', 'pr_draft', 'pr_conflict', 'pr_mergeability_unknown', 'pr_checks_failed', 'pr_checks_pending', 'pr_checks_missing', 'pr_blocked', 'pr_behind', 'pr_merge_refused', 'pr_forbidden', 'pr_merge_unconfirmed', 'pr_account_unset', 'pr_account_unavailable', 'pr_decision_failed', 'pr_decision_unreadable', 'pr_override_reason_invalid', 'forge_unreachable', 'forge_failed']
  for (const id of ids) assert.doesNotMatch(outcomeLine({ ok: false, id, message: '' }).text, /^Refused: $/, id)
  assert.equal(outcomeLine({ ok: false, id: 'pr_draft', message: '' }).text, 'Refused: It is a draft.')
  assert.match(outcomeLine({ ok: false, id: 'pr_decision_failed', message: 'the decision summary fails: a, b' }).text, /a, b/)
})

test('after a merge the line says what the decision check did', () => {
  assert.equal(mergedText('acme/app#7', 'not_available'), 'Merged acme/app #7. Decision check not available yet.')
  assert.equal(mergedText('acme/app#7', 'checked'), 'Merged acme/app #7. The decision check found no violated rule and no refused decision.')
  assert.match(mergedText('acme/app#7', 'overridden'), /Merged anyway/)
})

test('link and title are built from the locator, text only', () => {
  assert.equal(githubUrl('acme/app#7'), 'https://github.com/acme/app/pull/7')
  assert.equal(githubUrl('../x#1'), null)
  assert.equal(locatorText('acme/app#7'), 'acme/app #7')
  assert.equal(defaultTitle({ locator: 'a/b#1', title: 'x\ny' }), 'Merge a/b#1: x y')
  assert.equal(defaultTitle({ locator: 'a/b#1', title: 'z'.repeat(400) }).length, 256)
})

test('Merge now is off for an old list, a draft or a blocker, on otherwise', () => {
  const ok = { draft: false }
  assert.equal(mergeOff(ok, false), null)
  assert.equal(mergeOff(ok, true), 'The list is old: read it again before merging.')
  assert.equal(mergeOff({ draft: true }, false), 'It is a draft.')
  assert.equal(mergeOff({ draft: false, blocker: 'pr_checks_failed' }, false), 'Checks are failing.')
})

const dec = (risk: string, coverage = 'respects') => ({ id: 'd1', category: 'api', summary: 'New endpoint', files: ['a.rs', 'b.rs'], locations: [], risk, coverage })
const first = (d: unknown) => (d as { items: { risk: string; coverage: string }[] }).items[0]
test('decisions keep the four risks and the three coverages', () => {
  for (const r of ['high', 'medium', 'low', 'unrated']) assert.equal(first(toDecisions({ decisions: [dec(r)] })).risk, r)
  for (const c of ['respects', 'violates', 'uncovered']) assert.equal(first(toDecisions({ decisions: [dec('low', c)] })).coverage, c)
  assert.deepEqual(toDecisions({ decisions: [dec('high', 'violates')] }), { kind: 'list', items: [{ id: 'd1', category: 'api', summary: 'New endpoint', files: ['a.rs', 'b.rs'], risk: 'high', coverage: 'violates' }] })
})
test('decisions absent, too large, empty and unknown values', () => {
  assert.deepEqual(toDecisions({ verdict: 'pass' }), { kind: 'absent' })
  assert.equal(decisionsNote(toDecisions({})), 'Decisions: not computed yet.')
  assert.deepEqual(toDecisions({ decisions_error: 'change_too_large' }), { kind: 'too_large' })
  assert.equal(decisionsNote({ kind: 'too_large' }), 'Change too large to list its decisions.')
  assert.equal(decisionsNote(toDecisions({ decisions: [] })), 'No decision in this change.')
  const u = toDecisions({ decisions: [dec('critical', 'maybe'), { id: '', summary: 'x' }] })
  assert.equal((u as { items: unknown[] }).items.length, 1)
  assert.deepEqual([first(u).risk, first(u).coverage], ['unknown', 'unknown'])
})

test('a project holds the PRs whose repo name is the last segment of one of its repo paths', () => {
  const p = (locator: string) => ({ locator }) as never
  const prs = [p('acme/app#1'), p('acme/other#2'), p('acme/App#3'), p('bad')]
  assert.deepEqual(prsOfProject(prs, ['/w/app/', '/w/lib']).map((x: { locator: string }) => x.locator), ['acme/app#1', 'acme/App#3'])
  assert.deepEqual(prsOfProject(prs, []), [])
})

test('the checks in words: what succeeded, was skipped or is neutral is counted apart', () => {
  const words = (checks: string, ...states: string[]) => checksWords({ checks: checks as never, items: states.map((state) => ({ name: 'x', state })) })
  assert.equal(words('success', 'success', 'success', 'skipped'), 'No check failing: 2 succeeded, 1 skipped')
  assert.equal(words('success', 'neutral', 'skipped'), 'None of the checks listed succeeded: 1 skipped, 1 neutral')
  assert.equal(words('success', 'success', 'failure'), 'GitHub says success, but 1 of the 2 checks listed does not')
  assert.equal(words('success', 'pending', 'failure'), 'GitHub says success, but 2 of the 2 checks listed do not')
  assert.equal(words('success'), 'No check listed')
  assert.deepEqual([words('failure', 'failure'), words('pending', 'pending'), words('none')], ['Checks fail', 'Checks running', 'No checks'])
})
