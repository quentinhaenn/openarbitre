import assert from 'node:assert/strict'
import { test } from 'node:test'
import { parse } from './api.ts'
import { noTasksLine, progressInput, storiesNotRead, twoCopiesLine, abandonLine, ABANDON_WARNING, absolute, staleLine, alertsOf, alertWord, canReview, warningsOf, warningWord, withAlerts, cells, decideInput, noteLine, noteTarget, NOTE_MAX, groups, kindWord, sinceWords, needsEntries, ofProject, OPTION, stateOf, stateWord, summary, taskCounts, titleOf, toStories, toDocs, toVerdicts, verdictInput, verdictLine, waitingPhase, waitingForPlan, windowMessage, type Story, cellWords, finished, CELL_MARK, openTasks, openTasksLine, notDone } from './progress.ts'

const step = (name: string, state: string, reason = '') => ({ name, state, reason })
const story = (o: Partial<Story> & { story: string }): Story => ({ title: '', kind: '', repo: '', source: 'repo', current: '', waiting: '', end: '', steps: [], tasks: [], plan: { effort: '', delivery: '', watch: '' }, decision: '', alert: '', unreadable: false, ...o })
const task = (id: string, pr = 0, status = 'todo') => ({ id, status, note: '', at: '', pr })
const states = (s: Story) => cells(s).map((c) => c.state)

test('the eight columns follow the step names of a repo story', () => {
  const s = story({ story: 'ST-1', steps: [step('story', 'done'), step('specs', 'in_progress'), step('archi', 'closed'), step('plan', 'to_validate'), step('da', 'skipped', 'skipped by hand'), step('skeleton', 'closed'), step('implementation', 'closed'), step('review_done', 'done')] })
  assert.deepEqual(states(s), ['done', 'progress', 'todo', 'waiting', 'skipped', 'todo', 'todo', 'done'])
})

test('a skipped step "not required" and every absent step read as not required', () => {
  const s = story({ story: 'ST-1', steps: [step('story', 'done'), step('da', 'skipped', 'Not required for Gen'), step('plan', 'done')] })
  assert.deepEqual(states(s), ['done', 'na', 'na', 'done', 'na', 'na', 'na', 'na'])
})

test('the store step "code" fills scaffold and build, an unreadable story has no dashed cells', () => {
  const s = story({ story: 'st-1', source: 'store', steps: [step('story', 'done'), step('specs', 'done'), step('plan', 'done'), step('da', 'done'), step('code', 'in_progress'), step('review', 'closed')] })
  assert.deepEqual(states(s), ['done', 'done', 'na', 'done', 'done', 'progress', 'progress', 'todo'])
  assert.deepEqual(states(story({ story: 'x', unreadable: true })), Array(8).fill('todo'))
})

test('the kind of code is said in plain words', () => {
  assert.deepEqual(['full', 'std', 'gen', '', 'other'].map(kindWord), ['Critical', 'Normal', 'Generic', '', ''])
})

test('the title loses the story id the file puts in front of it', () => {
  assert.equal(titleOf(story({ story: 'ST-52', title: 'ST-52 — C-TDD progress' })), 'C-TDD progress')
  assert.equal(titleOf(story({ story: 'st-52', title: 'ST-52: C-TDD progress' })), 'C-TDD progress')
  assert.equal(titleOf(story({ story: 'ST-5', title: 'ST-52 — other' })), 'ST-52 — other')
  assert.equal(titleOf(story({ story: 'ST-5', title: 'Plain' })), 'Plain')
})

test('state: waiting beats progress, a finished cycle is done, an end is its own word', () => {
  const done = [step('story', 'validated'), step('da', 'skipped')]
  assert.equal(stateOf(story({ story: 'a', steps: done })), 'done')
  assert.equal(stateOf(story({ story: 'a', steps: [step('story', 'validated'), step('plan', 'to_validate')], current: 'plan', waiting: 'plan' })), 'waiting')
  assert.equal(stateOf(story({ story: 'a', steps: [step('story', 'validated'), step('specs', 'closed')], current: 'specs' })), 'progress')
  assert.equal(stateOf(story({ story: 'a', steps: [step('story', 'closed')], current: 'story' })), 'todo')
  assert.equal(stateOf(story({ story: 'a', steps: [], unreadable: true })), 'unreadable')
  assert.equal(stateWord(story({ story: 'a', end: 'abandoned', steps: done })), 'Abandoned')
})

test('the summary counts finished, waiting and running stories', () => {
  const a = story({ story: 'a', steps: [step('story', 'validated')] })
  const b = story({ story: 'b', steps: [step('story', 'validated'), step('plan', 'to_validate')], current: 'plan', waiting: 'plan' })
  const c = story({ story: 'c', steps: [step('story', 'in_progress')], current: 'story' })
  const d = story({ story: 'd', end: 'ended' })
  assert.deepEqual(summary([a, b, c, d]), { total: 4, done: 2, waiting: 1, running: 1 })
})

test('tasks group by planned PR with the literal header, no pr goes to PR 1', () => {
  const g = groups([task('T-1'), task('T-2', 1), task('T-3', 2), task('T-4', 2), task('T-5', 2)])
  assert.deepEqual(g.map((x) => x.header), ['Planned PR 1 of 2: T-1 to T-2', 'Planned PR 2 of 2: T-3 to T-5'])
  assert.deepEqual(g[1].tasks.map((t) => t.id), ['T-3', 'T-4', 'T-5'])
  assert.deepEqual(groups([task('T-7')]).map((x) => x.header), ['Planned PR 1 of 1: T-7'])
  assert.deepEqual(groups([task('T-1', 1), task('T-2', 3)]).map((x) => x.header), ['Planned PR 1 of 2: T-1', 'Planned PR 2 of 2: T-2'])
  assert.deepEqual(groups([]), [])
})

test('task counts per status', () => {
  const t = [task('T-1', 0, 'done'), task('T-2', 0, 'blocked'), task('T-3'), task('T-4', 0, 'in_progress'), task('T-5', 0, 'done')]
  assert.deepEqual(taskCounts(t), { all: 5, todo: 1, in_progress: 1, blocked: 1, done: 2 })
})

test('the waiting strip lists the stories whose plan waits, nothing else', () => {
  const plan = story({ story: 'a', waiting: 'plan', title: 'ST-9 — x' })
  const other = story({ story: 'b', steps: [step('review', 'to_validate')] })
  assert.deepEqual(waitingForPlan([other, plan]).map((s) => s.story), ['a'])
})

test('Needs you gets one plan review entry per waiting story', () => {
  const plan = story({ story: 'ST-9', waiting: 'plan', title: 'ST-9 — Synonyms' })
  assert.deepEqual(needsEntries([story({ story: 'b' }), plan]), [{ id: 'plan:ST-9', story: 'ST-9', title: 'Review the plan: Synonyms' }])
  assert.deepEqual(needsEntries([story({ story: 'c', waiting: 'plan' })]).map((e) => e.title), ['Review the plan: c'])
})

test('the buttons exist for a store story with an open decision only, and need the window', () => {
  const ok = story({ story: 'a', source: 'store', waiting: 'plan', decision: 'ph-1' })
  assert.equal(canReview(ok), true)
  assert.equal(canReview({ ...ok, source: 'repo' }), false)
  assert.equal(canReview({ ...ok, decision: '' }), false)
  assert.equal(canReview({ ...ok, waiting: '' }), false)
  assert.equal(canReview({ ...ok, end: 'abandoned' }), false)
  assert.equal(windowMessage(true), null)
  assert.match(windowMessage(false)!, /Touch ID window/)
  assert.match(windowMessage(undefined)!, /Touch ID window/)
})

test('approve sends validate and request changes sends resume', () => {
  assert.deepEqual({ ...OPTION }, { approve: 'validate', changes: 'resume' })
})

test('allowing one more round sends resume with extend_cap, on a resume only', () => {
  assert.deepEqual(decideInput('c', OPTION.changes, '', '', true),  { chantier: 'c', cites: [], option: 'resume', extend_cap: 'true' })
  assert.deepEqual(decideInput('c', OPTION.approve, '', '', true),  { chantier: 'c', cites: [], option: 'validate' })
  assert.deepEqual(decideInput('c', OPTION.changes),  { chantier: 'c', cites: [], option: 'resume' })
})

test('only changes requested carry a note and its project, trimmed, and a blank one is not sent (case 44)', () => {
  assert.deepEqual(decideInput('c', OPTION.changes, '  tighten T-2 \n', 'p1'),  { chantier: 'c', cites: [], option: 'resume', note: 'tighten T-2', project: 'p1' })
  assert.deepEqual(decideInput('c', OPTION.changes, 'x'),  { chantier: 'c', cites: [], option: 'resume', note: 'x' })
  assert.deepEqual(decideInput('c', OPTION.changes, ' \n ', 'p1'),  { chantier: 'c', cites: [], option: 'resume' })
  assert.deepEqual(decideInput('c', OPTION.changes),  { chantier: 'c', cites: [], option: 'resume' })
  assert.deepEqual(decideInput('c', OPTION.approve, 'left over text', 'p1'),  { chantier: 'c', cites: [], option: 'validate' })
  assert.equal(NOTE_MAX, 500)
})

test('the panel says where the note goes before it is sent (case 45)', () => {
  assert.equal(noteTarget('p1', true), 'Your note goes to the orchestrator of p1.')
  assert.equal(noteTarget('p1', false), 'p1 has no orchestrator: your note goes to the session that wrote the plan.')
  assert.match(noteTarget('', true), /No project holds this repository/)
})

test('the line after an answer says who got the note (case 44)', () => {
  assert.equal(noteLine('', { sent_to: 'orchestrator' }), null)
  assert.equal(noteLine('  ', {}), null)
  assert.equal(noteLine('fix', { sent_to: 'orchestrator' }), "Plan sent back. Your note went to the project's orchestrator.")
  assert.equal(noteLine('fix', { sent_to: 'submitter' }), 'Plan sent back. Your note went to the session that wrote the plan, because the project has no orchestrator.')
  assert.match(noteLine('fix', { sent_to: '' })!, /kept in the history; no session could receive it/)
  assert.match(noteLine('fix', {})!, /no session could receive it/)
})

// CTDD: RG-197-30
test('a project shows the hand-run and the store stories of its repositories only', () => {
  const a = story({ story: 'a', repo: '/p' })
  const e = story({ story: 'e', repo: '/other' })
  const f = story({ story: 'f' })
  const b = story({ story: 'b', source: 'store', repo: '/p' })
  const c = story({ story: 'c', source: 'store', repo: '/other' })
  const d = story({ story: 'd', source: 'store' })
  assert.deepEqual(ofProject([a, b, c, d, e, f], ['/p']).map((s) => s.story), ['a', 'b'])
})

test('rows are read from the action output, repos are filtered to absolute paths', () => {
  const rows = toStories({ stories: [{ story: 'ST-1', title: 't', kind: 'std', source: 'repo', steps: [{ name: 'story', state: 'validated', reason: '' }], tasks: [{ id: 'T-1', status: 'done', pr: 2 }, { bad: 1 }], plan: { effort: '5 h', delivery: 'd', watch: 'w' }, unreadable: false }, { nope: 1 }] })
  assert.equal(rows.length, 1)
  assert.deepEqual([rows[0].kind, rows[0].plan.effort, rows[0].tasks.length, rows[0].tasks[0].pr], ['std', '5 h', 1, 2])
  assert.deepEqual(absolute(['/a', 'owner/name', '/a', '/b']), ['/a', '/b'])
  assert.equal(absolute(Array.from({ length: 30 }, (_, i) => `/r${i}`)).length, 20)
})

test('the work item alerts reach the story by its lowercase name and say what the machine did', () => {
  const d = { chantiers: [{ chantier: 'st-76', alert: 'cap_reached' }, { chantier: 'st-9', alert: '' }, { chantier: 'st-8', alert: 'cycle_lightened' }] }
  assert.deepEqual(alertsOf(d), { 'st-76': 'cap_reached', 'st-8': 'cycle_lightened' })
  const all = withAlerts([story({ story: 'ST-76' }), story({ story: 'ST-9' }), story({ story: 'ST-8' }), story({ story: 'ST-1' })], d)
  assert.deepEqual(all.map((s) => s.alert), ['cap_reached', '', 'cycle_lightened', ''])
  assert.equal(alertWord('cap_reached'), 'Launch cap reached: the machine started no session for this story. Allow one more round, or abandon the story.')
  assert.equal(alertWord('cycle_lightened'), 'You chose the light cycle against the proposal: Full-zone files only warn at submit.')
  assert.equal(alertWord('cycle_bypassed'), '')
  assert.equal(alertWord(''), '')
})

test('submit warnings are read from show and said per file', () => {
  assert.deepEqual(warningsOf({ warnings: ['full_zone_in_light crates/a/src/x.rs:0', 7] }), ['full_zone_in_light crates/a/src/x.rs:0'])
  assert.deepEqual(warningsOf({}), [])
  assert.equal(warningWord('full_zone_in_light crates/a/src/x.rs:0'), 'Critical-zone file in a light cycle: crates/a/src/x.rs')
  assert.equal(warningWord('other crates/b.rs:12'), 'other: crates/b.rs:12')
})

test('a task update shows as a short age, and what is not a date stays as it came', () => {
  const now = Date.parse('2026-12-07T12:00:00Z')
  assert.equal(sinceWords('2026-12-07T11:59:30Z', now), 'just now')
  assert.equal(sinceWords('2026-12-07T11:55:00Z', now), '5 min ago')
  assert.equal(sinceWords('2026-12-07T09:00:00Z', now), '3 h ago')
  assert.equal(sinceWords('2026-12-04T12:00:00Z', now), '3 d ago')
  assert.equal(sinceWords('2026-12-07T12:05:00Z', now), 'just now')
  assert.equal(sinceWords('yesterday', now), 'yesterday')
})

test('the documents are read as plain text with the phase waiting and the warnings', () => {
  const d = toDocs({ found: true, source: '/r', digest: 'd1', disagree: ['/w'], docs: [{ name: '02_specs.md', text: '<b>x</b>' }, 7], phases: [{ name: 'story', state: 'validated', moved_without_verdict: true }, { name: 'specs', state: 'to_validate' }] })
  assert.deepEqual(d.docs, [{ name: '02_specs.md', text: '<b>x</b>' }])
  assert.deepEqual(d.phases, [{ name: 'story', state: 'validated', moved: true }, { name: 'specs', state: 'to_validate', moved: false }])
  assert.equal(waitingPhase(d), 'specs')
  assert.deepEqual(d.disagree, ['/w'])
  assert.equal(waitingPhase(toDocs({})), '')
})

test('two different copies are said before the verdict, one copy says nothing (ST-233)', () => {
  const d = (progress_source?: string) => toDocs({ found: true, source: '/r', digest: 'd1', progress_source })
  assert.equal(twoCopiesLine(d('/r/.claude/worktrees/a')), 'The progress shown above comes from another copy of this story: /r/.claude/worktrees/a. The documents below, and any verdict you give here, are about /r.')
  assert.equal(twoCopiesLine(d('')), '')
  assert.equal(twoCopiesLine(d()), '')
})

test('a verdict carries the digest and the source that were read, a note only trimmed', () => {
  const d = toDocs({ found: true, source: '/r', digest: 'd1', phases: [{ name: 'specs', state: 'to_validate' }] })
  assert.deepEqual(verdictInput('ST-88', ['/r'], d, 'approve'), { story: 'ST-88', repo: ['/r'], phase: 'specs', verdict: 'approve', note: '', digest: 'd1', source: '/r' })
  assert.equal(verdictInput('ST-88', ['/r'], d, 'changes', '  fix  ').note, 'fix')
})

test('verdicts are listed per story and said as sent or out of date', () => {
  const d = { verdicts: [{ story: 'st-88', phase: 'specs', verdict: 'approve', state: 'pending' }, { story: 'st-9', phase: 'plan', verdict: 'changes', state: 'stale' }] }
  assert.deepEqual(toVerdicts(d, 'ST-88'), [['specs', 'approve', 'pending']])
  assert.equal(verdictLine('specs', 'approve', 'pending'), 'Sent: approved on specs. Waiting for the orchestrator to apply it.')
  assert.match(verdictLine('plan', 'changes', 'stale'), /out of date/)
})

// ST-208 T-8 (RG-208-6, 7): a stale validate is refused; the page says which state it is in now.
test('stale_validate_is_refused_and_current_state_shown', () => {
  const body = JSON.stringify({ ok: false, error: { id: 'rev_stale', message: 'moved', data: { rev: 7, state: { current: 'code' } } } })
  const r = parse(body)
  assert.equal(r.ok, false)
  if (r.ok) return
  assert.equal(r.id, 'rev_stale')
  assert.deepEqual(r.data, { rev: 7, state: { current: 'code' } })
  const line = staleLine(r.data ?? {})
  assert.match(line, /revision 7/)
  assert.match(line, /code/)
  assert.match(line, /read it again/i)
  assert.deepEqual(decideInput('c', OPTION.approve, '', '', false, 6, 'd1'),  { chantier: 'c', cites: [], option: 'validate', rev: 6, digest: 'd1' })
})

test('the abandon line lists released and kept, and never promises a remote deletion', () => {
  assert.equal(abandonLine({ ok: true, data: { end: 'abandoned', released: 2, kept: ['copy /w/a: not_proven'], unavailable: [] } }), 'Ended as abandoned: 2 resources released, kept: copy /w/a: not_proven.')
  assert.equal(abandonLine({ ok: true, data: { end: 'abandoned', released: 1, kept: [], unavailable: ['compose'] } }), 'Ended as abandoned: 1 resource released, nothing kept. Not readable: compose.')
  assert.match(ABANDON_WARNING, /never deletes the remote branch/)
  assert.match(ABANDON_WARNING, /never closes or touches a pull request/)
})

test('abandon refusals: a stale revision is said with where the work item is; others keep the server wording', () => {
  assert.match(abandonLine({ ok: false, id: 'rev_stale', message: 'x', data: { rev: 7, state: { current: 'build' } } }), /revision 7, phase build/)
  assert.equal(abandonLine({ ok: false, id: 'not_pilot_action', message: 'only the pilot takes this action' }), 'only the pilot takes this action')
  assert.equal(abandonLine(null), 'Nothing was sent: the Touch ID window is closed or another action is running.')
})

// CTDD: RG-197-30
test('the progress list is asked for with no repository', () => {
  assert.deepEqual(progressInput(), {})
})

// CTDD: RG-197-8
test('the sheet step fills the four sheet columns', () => {
  const s = story({ story: 'st-1', source: 'store', steps: [step('sheet', 'to_validate'), step('da', 'closed'), step('code', 'closed')] })
  assert.deepEqual(states(s), ['waiting', 'waiting', 'waiting', 'waiting', 'todo', 'todo', 'todo', 'na'])
  assert.deepEqual(states(story({ story: 'st-2', source: 'store', steps: [step('sheet', 'validated'), step('code', 'in_progress'), step('review', 'closed')] })), ['validated', 'validated', 'validated', 'validated', 'na', 'progress', 'progress', 'todo'])
})

// CTDD: RG-197-8
test('a story with no task says who writes them', () => {
  assert.equal(noTasksLine(story({ story: 'a', source: 'store' })), 'The planner has not set the tasks of this story yet.')
  assert.equal(noTasksLine(story({ story: 'a' })), "The agent writes them in the story's state.json.")
})

test('each way a step ends is said in its own words, and only a named validation is one (ST-233)', () => {
  const s = story({ story: 'ST-1', steps: [
    step('story', 'validated'), step('specs', 'done'), step('archi', 'admin_closed', 'merged in #478'), step('plan', 'abandoned', 'cut'),
    step('da', 'unknown', 'done_pr1'), step('skeleton', 'skipped', 'by hand'), step('impl', 'closed'), step('review', 'deferred', 'until CI resumes')] })
  assert.deepEqual(states(s), ['validated', 'done', 'admin', 'abandoned', 'unknown', 'skipped', 'todo', 'deferred'])
  assert.deepEqual(cells(s).map(cellWords), ['validated by the pilot', 'finished, no validation recorded', 'closed administratively, not validated: merged in #478', 'abandoned: cut', 'unknown status: done_pr1', 'skipped: by hand', 'not started', 'deferred: until CI resumes'])
  assert.equal(cellWords(cells(story({ story: 'a', steps: [step('review', 'deferred')] }))[7]), 'deferred')
})

test('a story with nothing left but deferred steps is "Deferred": neither done, nor in progress, nor waiting (ST-233)', () => {
  const s = story({ story: 'ST-1', steps: [step('story', 'done'), step('review', 'deferred')] })
  assert.deepEqual([stateOf(s), stateWord(s), finished(s)], ['deferred', 'Deferred', false])
  assert.deepEqual(summary([s]), { total: 1, done: 0, waiting: 0, running: 0 })
  assert.equal(stateOf(story({ story: 'ST-2', current: 'plan', steps: [step('story', 'deferred'), step('plan', 'to_validate')] })), 'waiting')
  assert.equal(stateOf(story({ story: 'ST-3', current: 'plan', steps: [step('story', 'done'), step('specs', 'deferred'), step('plan', 'closed')] })), 'progress')
  assert.equal(stateOf(story({ story: 'ST-4', steps: [step('story', 'done'), step('plan', 'admin_closed'), step('da', 'abandoned')] })), 'done')
})

test('skipped, closed administratively, deferred and abandoned differ without colour: one mark each (ST-233)', () => {
  assert.deepEqual([CELL_MARK.skipped, CELL_MARK.admin, CELL_MARK.deferred, CELL_MARK.abandoned], ['skip', 'lock', 'pause', 'ban'])
})

test('a story where nothing was finished says so: "Abandoned" or "Closed", and it still counts as finished (ST-233)', () => {
  const of = (...states: string[]) => story({ story: 'ST-1', steps: states.map((x, i) => step(['story', 'specs', 'plan'][i], x)) })
  for (const [s, state, word] of [
    [of('abandoned', 'abandoned'), 'abandoned', 'Abandoned'],
    [of('skipped', 'abandoned'), 'abandoned', 'Abandoned'],
    [of('admin_closed', 'abandoned'), 'closed', 'Closed'],
    [of('skipped', 'skipped'), 'inapplicable', 'No applicable step'],
    [of('admin_closed', 'admin_closed'), 'closed', 'Closed'],
    [of('admin_closed', 'skipped'), 'closed', 'Closed'],
    [of('done', 'abandoned'), 'done', 'Done'],
    [of('validated', 'skipped'), 'done', 'Done'],
  ] as const) assert.deepEqual([stateOf(s), stateWord(s), finished(s)], [state, word, true])
})

test('what the list could not read is named with its reason; nothing is said before an answer (ST-233, ST-197)', () => {
  const unread = (...repos: string[]) => ({ ok: true as const, data: { stories: [], unread: repos.map((repo) => ({ repo, reason: 'the folder does not exist' })) } })
  assert.deepEqual(storiesNotRead(null), [])
  assert.deepEqual(storiesNotRead(unread()), [])
  assert.deepEqual(storiesNotRead(unread('/a', '/b')), ['/a: the folder does not exist', '/b: the folder does not exist'])
  assert.deepEqual(storiesNotRead(unread('/a', '/b'), ['/b', '/c']), ['/b: the folder does not exist']) // the page of one project
  assert.deepEqual(storiesNotRead({ ok: false, id: 'store_busy', message: 'no' }, ['/b']), ['the store: no'])
  assert.deepEqual(storiesNotRead({ ok: false, id: 'store_busy', message: '' }), ['the store: store_busy'])
})

test('a story whose steps are all over with tasks still open says so and is not hidden with the finished ones (ST-233)', () => {
  const task = (status: string) => ({ id: status, status, note: '', at: '', pr: 0 })
  const of = (states: string[], ...tasks: string[]) => story({ story: 'ST-1', steps: states.map((x) => step('plan', x)), tasks: tasks.map(task) })
  const over = ['done', 'validated', 'admin_closed', 'abandoned', 'skipped']
  assert.equal(openTasks(of(over, 'todo', 'in_progress', 'blocked', 'done', 'abandoned')), 3)
  assert.equal(openTasksLine(3), '3 tasks still open')
  assert.equal(openTasksLine(1), '1 task still open')
  assert.equal(openTasksLine(0), '')
  for (const state of ['deferred', 'unknown', 'closed', 'in_progress', 'to_validate']) assert.equal(openTasks(of(['done', state], 'todo')), 0, state)
  assert.equal(openTasks(of([], 'todo')), 0)
  assert.deepEqual([notDone(of(['done'], 'blocked')), finished(of(['done'], 'blocked')), notDone(of(['done'], 'done')), notDone({ ...of(['closed'], 'done'), current: 'plan' })], [true, true, false, true])
})
