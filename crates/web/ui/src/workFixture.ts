// Fixture: labelled sessions and stories for the four reception cases (`?m=fixture`). Never served by the engine.
import { toCard, type Card } from './card.ts'
import type { Awaited } from './results.ts'
import type { Session } from './model.ts'
import type { Story } from './progress.ts'
import type { View } from './view.ts'
import type { Verb } from './pilotWrites.ts'

const sess = (o: Partial<Session> & { id: string }): Session => ({ role: 'implementer', state: 'active', tool: 'claude', chantier: '', branch: '', copy: '', alert: '', watched: [], parent: '', orchestrates: '', shown: 'working', ...o })
const task = (id: string, status: string, note: string, at: number, pr = 0) => ({ id, status, note, at: new Date(at).toISOString(), pr })
const story = (name: string, title: string, o: Partial<Story>): Story => ({ story: name, title: `${name} — ${title}`, kind: 'gen', repo: '', source: 'repo', current: 'impl', waiting: '', end: '', steps: [], tasks: [], plan: { effort: '', delivery: '', watch: '' }, decision: '', alert: '', unreadable: false, rev: 1, ...o })

export function workFixture(now: number): { sessions: Session[]; stories: Story[]; views: View[]; cards: Card[]; results: Awaited[] } {
  const m = 60_000
  const verb = (action: string, label: string, name: string, input: Verb['input'], o: Partial<Verb> = {}): Verb => ({ action, label, name, input, enabled: true, reason: '', takesNote: false, confirm: false, ...o })
  const common = (chantier: string): Verb[] => [verb('abandon', 'Abandon', 'agents.chantier.abandon', { chantier, rev: 1 }, { confirm: true }), verb('reconcile_now', 'Reconcile now', 'agents.reconcile', { chantier })]
  const verbs: Record<string, Verb[]> = {
    'fx-2': [verb('validate', 'Validate', 'agents.chantier.decide', { chantier: 'fx-2', option: 'validate', rev: 1 }), verb('resume', 'Resume', 'agents.chantier.decide', { chantier: 'fx-2', option: 'resume', rev: 1 }, { takesNote: true }), ...common('fx-2')],
    'fx-3': [verb('declare_ended', 'Declare fx-stale ended', 'agents.session.declare-ended', { id: 'fx-stale', confirm: true }, { confirm: true }), verb('resume', 'Resume', 'agents.chantier.decide', { chantier: 'fx-3', option: 'resume', rev: 1 }, { takesNote: true, enabled: false, reason: 'session_lost' }), ...common('fx-3')],
    'fx-4': common('fx-4'),
    'fx-6': [verb('validate', 'Validate', 'agents.chantier.decide', { chantier: 'fx-6', option: 'validate', rev: 1 }), ...common('fx-6')],
    'fx-8': [verb('validate', 'Validate', 'agents.chantier.decide', { chantier: 'fx-8', option: 'validate', rev: 1 }), ...common('fx-8')],
  }
  const request = (o: Record<string, unknown>): Card => toCard({ state: 'waiting', playable: true, modified_at: now, objects: [], session: 'fx-test', ...o })!
  const view = (chantier: string, condition: string, owner: string, ago: number, o: Partial<View> = {}): View => ({ chantier, project: 'fixture', blocking: { condition, owner, since: now - ago * m, detail: [] }, verbs: verbs[chantier], ...o })
  const result = (key: string, what: string, o: Partial<Awaited>): Awaited => ({ project: 'fixture', key, what, chantier: '', state: 'ready', rev: 1, askedBy: 'pilot', askedAt: now - 180 * m, result: '', where: '', decision: '', readyAt: 0, readyBy: '', ...o })
  return {
    results: [
      result('share-links', 'The share links that expire', { chantier: 'fx-6', result: 'Links now stop working after one day.', where: 'review:fixture/app#613', decision: 'Keep the one-day grace period, or drop it?', readyAt: now - 12 * m, readyBy: 'session:fx-test' }),
      result('narration-bench', 'The local narration bench', { askedBy: 'pilot', result: 'Cold start: 12 s.\nWarm: 1.4 s per page.\nThe small model is enough.', where: 'file:/fixture/bench/narration-results.md', readyAt: now - 65 * m, readyBy: 'session:fx-test' }),
      result('import-notes', 'How long the import of the old notes takes', { state: 'awaited', rev: 0, askedBy: 'session:fx-orch' }),
    ],
    views: [view('fx-2', 'waiting_pilot', 'pilot', 5, { phase: 'specs' }), view('fx-3', 'session_lost', 'pilot', 47), view('fx-4', 'waiting_external', 'event', 110), view('fx-6', 'waiting_pilot', 'pilot', 12, { phase: 'sheet' }), view('fx-8', 'waiting_pilot', 'pilot', 30, { phase: 'review', pr: 613 })],
    sessions: [
      sess({ id: 'fx-orch', role: 'orchestrator', orchestrates: 'anvil', chantier: 'FX-1', shown: 'working', silentSecs: 20 }),
      sess({ id: 'fx-test', parent: 'fx-orch', chantier: 'FX-1', shown: 'working', silentSecs: 40, copy: '/fixture/fx-1' }),
      sess({ id: 'fx-perm', chantier: 'FX-2', state: 'waiting_permission', shown: 'waiting_permission', unconfirmedReplies: 1 }),
      sess({ id: 'fx-stale', chantier: 'FX-3', shown: 'silent', silentSecs: 47 * 60 }),
      sess({ id: 'fx-ask', role: 'planner', state: 'waiting_answer', shown: 'waiting_answer' }),
      sess({ id: 'fx-dead', chantier: 'FX-5', state: 'stopped', shown: 'finished', silentSecs: 3 * 3600 }),
    ],
    stories: [
      story('FX-1', 'Running the tests of the renamed-file reader', { tasks: [task('T-1', 'done', 'red tests', now - 90 * m), task('T-2', 'done', 'reader fixed', now - 30 * m), task('T-3', 'in_progress', 'running the test suite', now - 2 * m)], steps: [{ name: 'plan', state: 'validated', reason: '' }] }),
      story('FX-2', 'Permission to write the release notes', { tasks: [task('T-1', 'done', 'draft', now - 200 * m), task('T-2', 'in_progress', 'asks to write docs/', now - 5 * m)] }),
      story('FX-3', 'Stale observation', { tasks: [task('T-1', 'done', 'schema', now - 5 * 3600_000), task('T-2', 'in_progress', 'migrating', now - 50 * m)] }),
      story('FX-4', 'Waiting for its pull request to merge', { current: 'review', tasks: [task('T-1', 'done', 'code', now - 3 * 3600_000, 612), task('T-2', 'done', 'tests', now - 110 * m, 612)] }),
      story('FX-5', 'Session ended, no result', { tasks: [task('T-1', 'done', 'skeleton', now - 4 * 3600_000), task('T-2', 'in_progress', 'implementing', now - 3 * 3600_000)] }),
      story('FX-6', 'Share links that expire', { current: 'sheet', steps: [{ name: 'sheet', state: 'to_validate', reason: '' }] }),
      story('FX-7', 'Import of the old notes', { current: 'plan', waiting: 'plan', steps: [{ name: 'specs', state: 'validated', reason: '' }, { name: 'plan', state: 'to_validate', reason: '' }] }),
      story('FX-8', 'Reader of renamed files', { current: 'review', steps: [{ name: 'review', state: 'to_validate', reason: '' }] }),
      // records to tidy (ST-232)
      story('FX-9', 'Faster tests', { current: 'story', steps: [{ name: 'story', state: 'to_validate', reason: '' }, { name: 'implementation', state: 'validated', reason: '' }], tasks: [task('T-1', 'todo', 'jobs', now - 13 * 86400_000)] }),
      story('FX-10', 'Calendar reading', { current: '', steps: [{ name: 'review', state: 'validated', reason: '' }], tasks: [task('T-1', 'done', 'reader', now - 9 * 86400_000), task('T-8', 'blocked', 'blocked: needs the account of the pilot', now - 9 * 86400_000), task('T-9', 'blocked', 'blocked: waits for the same account', now - 9 * 86400_000)] }),
      story('FX-11', '', { title: '', unreadable: true, current: '' }),
      story('FX-12', '', { title: '', unreadable: true, current: '' }),
    ],
    cards: [
      request({ id: 'fx-g1', form: 'authorize', scope: 'preprod', command: 'make deploy-preprod', title: 'Deploy to the test environment', why: 'The branch is green and the test environment is two versions behind.' }),
      request({ id: 'fx-g2', form: 'authorize', scope: 'merge', critical: true, title: 'Merge the reader', target_branch: 'main', head: '4f9c2e1a7b30d5c86e14a92f0b3d7c5e8a1f6b42', objects: [{ kind: 'code_review', locator: 'fixture/app#612' }] }),
      request({ id: 'fx-g3', form: 'decision', title: 'Grace period', question: 'How long does a share link still open after it expires?', options: [{ key: 'none', label: 'Not at all' }, { key: 'day', label: 'One day' }] }),
      request({ id: 'fx-g4', form: 'by_hand', title: 'Create the mail account of the project' }),
    ],
  }
}
