// THROWAWAY prototype (ST-45). Gestures and own items are read from the real API; everything else is stub data.
import REAL_PROGRESS from './progress.json'

export type Risk = 'high' | 'medium' | 'low' | 'hands' | 'choice' | 'mine'
export type Gesture = {
  id: string; title: string; project: string | null; tool: string; form: string; scope: string
  command: string; object?: { kind: string; locator: string }; options: { key: string; label: string }[]
  steps: string[]; address?: string; mine: boolean; risk: Risk; score: number; minutes: number; orch?: string; planOf?: string; staleWhy?: string; handed?: number; checklist?: { id: string; text: string }[]
  due?: string; urgent?: boolean; stale: boolean; age: number
}
export type RunState = { state: 'running' | 'success' | 'failed' | 'unknown' | 'refused' | 'deferred' | 'answered' | 'dismissed'; text: string; at?: number }

const api = async (a: string, input: object = {}) => {
  const r = await fetch(`/api/${a}?input=${encodeURIComponent(JSON.stringify(input))}`)
  if (!r.ok) throw new Error(`${a}: ${r.status}`)
  return (await r.json()).data
}

const SCOPE: Record<string, [Risk, number]> = { production: ['high', 100], merge: ['medium', 70], preprod: ['low', 40], draft: ['low', 20] }
const PRIO: Record<string, number> = { high: 30, normal: 10, low: 0 }

export async function load(): Promise<Gesture[]> {
  const [gl, pl] = await Promise.all([api('agents.gesture.list'), api('plan.list')])
  const minutes: Record<string, number> = Object.fromEntries(pl.items.map((i: { id: string; duration?: number }) => [i.id, i.duration ?? 30]))
  const agents: Gesture[] = await Promise.all(
    (gl.gestures as { id: string; title: string; waiting: string; stale: string }[]).map(async (g, i) => {
      const s = await api('agents.gesture.show', { id: g.id })
      const [scopeRisk, sc] = SCOPE[s.scope] ?? ['low', 30]
      const risk: Risk = s.form === 'by_hand' ? 'hands' : s.form === 'decide' || s.form === 'decision' ? 'choice' : scopeRisk
      const score = Math.max(sc, risk === 'hands' ? 55 : risk === 'choice' ? 50 : 0)
      return {
        id: g.id, title: g.title, project: String(s.copy).split('/').pop()!, tool: g.waiting.split(' ')[0] || 'claude',
        form: s.form, scope: s.scope ?? '', command: s.command ?? s.question ?? '', object: s.objects?.[0],
        options: s.options ?? [], steps: s.steps ?? [], address: s.address, mine: false, risk, score,
        minutes: minutes[g.id] ?? 30, stale: s.stale !== 'no', age: 4 + i * 7,
      }
    }),
  )
  const mine: Gesture[] = (pl.items as { id: string; title: string; priority: string; urgent?: boolean; due?: string; duration?: number }[])
    .filter((i) => !i.id.startsWith('g-'))
    .map((i, n) => ({
      id: i.id, title: i.title, project: null, tool: 'me', form: 'mine', scope: '', command: '', options: [], steps: [],
      mine: true, risk: 'mine' as Risk, score: PRIO[i.priority] + (i.urgent ? 60 : 0) + (i.due ? 15 : 0),
      minutes: i.duration ?? 30, due: i.due, urgent: i.urgent, stale: false, age: 60 * (n + 2),
    }))
  return [...agents, ...mine].sort((a, b) => b.score - a.score)
}

// ---------- stub data ----------
export const PROJECTS = [
  { id: 'bulq-app', name: 'bulq-app', blurb: 'Customer web app', color: 'bg-indigo-500' },
  { id: 'search-api', name: 'search-api', blurb: 'Search and ranking service', color: 'bg-teal-500' },
  { id: 'docs-site', name: 'docs-site', blurb: 'Public documentation', color: 'bg-orange-500' },
  { id: 'openarbitre', name: 'openarbitre', blurb: 'This tool (real C-TDD state)', color: 'bg-zinc-800' },
]
export const projectColor = (p: string | null) => PROJECTS.find((x) => x.id === p)?.color ?? 'bg-zinc-400'

// Closed list of session states (AC-3.1)
export type SessionState = 'working' | 'permission' | 'waiting' | 'silent' | 'idle' | 'finished'
export const waits = (st: SessionState) => st === 'waiting' || st === 'permission'
export type Session = { id: string; project: string; name: string; state: SessionState; note: string; since: string; asks?: string; tool: string; log: string[]; orchestrator?: boolean; parent?: string; story?: string }
export const SESSIONS: Session[] = [
  { id: 'o1', orchestrator: true, story: 'BA-14', project: 'bulq-app', name: 'Orchestrator', state: 'working', tool: 'Claude', since: '3 h', note: 'BA-14 Payment setup: build, 2 of 4 tasks done',
    log: ['Launched the build of BA-14 (4 tasks)', 'BA-12 and BA-13 wait for your go', 'Asked you 3 questions on the BA-15 specs'] },
  { id: 'o2', orchestrator: true, story: 'SA-7', project: 'search-api', name: 'Orchestrator', state: 'waiting', tool: 'Claude', since: '5 h', note: 'SA-7 Ranking boosts: one decision waits for you',
    log: ['SA-7 build: T-1, T-2 done', 'Regression threshold not set in the specs', 'Asked you to choose it'] },
  { id: 'o4', orchestrator: true, story: 'ST-45', project: 'openarbitre', name: 'Orchestrator', state: 'waiting', tool: 'Claude', since: '9 h', note: 'ST-45: prototype v7, waiting for your test by hand',
    log: ['ST-41 merged (PR #115)', 'ST-45 prototype v2 accepted', 'Building prototype v3, then your feedback'] },
  { id: 's1', parent: 'o1', project: 'bulq-app', name: 'Supplier filters', state: 'permission', tool: 'Claude', since: '6 min', asks: 'PR #212', note: 'PR #212 ready, asks to merge',
    log: ['Wrote 14 tests for the filter query builder', 'All checks pass on PR #212', 'Asked you to merge PR #212 into main'] },
  { id: 's2', parent: 'o1', project: 'bulq-app', name: 'Login hotfix', state: 'permission', tool: 'Claude', since: '11 min', asks: 'login hotfix', note: 'Wants to deploy to production',
    log: ['Reproduced the login loop on Safari', 'Fix verified on preprod (12 logins, 0 failures)', 'Asked you to deploy to production'] },
  { id: 's3', parent: 'o1', project: 'bulq-app', name: 'Payment setup', state: 'waiting', tool: 'Claude', since: '25 min', asks: 'payment API key', note: 'Needs a key only you can create',
    log: ['Wired the payment client', 'Blocked: no API key in the vault', 'Asked you to create the key by hand'] },
  { id: 's4', parent: 'o1', project: 'bulq-app', name: 'Onboarding emails', state: 'silent', tool: 'Claude', since: '3 min', note: 'No sign of life for 40 min', log: ['Drafting templates'] },
  { id: 's5', parent: 'o2', project: 'search-api', name: 'Index migration', state: 'permission', tool: 'Claude', since: '18 min', asks: 'index migration', note: 'Wants to migrate preprod',
    log: ['Migration script written and dry-run locally', 'Asked you to run it on preprod'] },
  { id: 's6', parent: 'o2', project: 'search-api', name: 'Ranking change', state: 'permission', tool: 'Claude', since: '32 min', asks: 'ranking change', note: 'Wants to open its PR',
    log: ['Tuned boosts on the 50-query benchmark (+4% top-3 hits)', 'Asked to open PR #57'] },
  { id: 's7', parent: 'o2', project: 'search-api', name: 'Query cache', state: 'idle', tool: 'Claude', since: '2 h', note: 'Nothing to do since 2 h', log: ['Finished the cache spike'] },
  { id: 's8', project: 'docs-site', name: 'Release notes', state: 'permission', tool: 'Codex', since: '40 min', asks: 'release notes', note: 'Wants to publish a draft release',
    log: ['Read 38 merged PRs since v0.8', 'Drafted the notes', 'Asked to publish the draft release v0.9'] },
  { id: 's9', project: 'docs-site', name: 'Docs search study', state: 'waiting', tool: 'Claude', since: '1 h', asks: 'docs search engine', note: 'Asks you to choose an engine',
    log: ['Compared 2 engines on 20 queries', 'Asked you to choose'] },
  { id: 's11', parent: 'o4', project: 'openarbitre', name: 'ST-41 shared memory', state: 'finished', tool: 'Claude', since: '2 h', note: 'PR #115 merged',
    log: ['T-1..T-8 done in 3 commits', 'Review approved', 'Opened PR #115'] },
  { id: 's12', parent: 'o4', project: 'openarbitre', name: 'ST-45 interface prototype', state: 'working', tool: 'Claude', since: '1 min', note: 'Building prototype v3', log: ['v2 accepted by Quentin', 'Adding terminals and progress'] },
  { id: 's10', project: 'docs-site', name: 'Typo sweep', state: 'finished', tool: 'Claude', since: '3 h', note: 'Done, PR #88 merged', log: ['Fixed 41 typos', 'PR #88 merged'] },
]
export const sessionOf = (g: Gesture) => g.orch ? SESSIONS.find((s) => s.orchestrator && s.project === g.project) : SESSIONS.find((s) => s.project === g.project && s.asks && g.title.toLowerCase().includes(s.asks.toLowerCase()))

export const WHY: [string, string][] = [
  ['regression threshold', 'The SA-7 specs say “CI fails on a ranking regression” but not by how much. The benchmark moves by about 1 point between runs, so 1 point would fail on noise now and then. The orchestrator recommends 3.'],
  ['onboarding emails', 'The specs phase of BA-15 stopped on 3 questions only you can answer. The orchestrator keeps the recommended answer for each until you choose, so you can answer one now and the rest later.'],
  ['PR #212', 'The supplier filters feature is finished: 14 new tests, all checks green, reviewed by the review agent with no blocking remark. Merging puts it in main; it ships with the next release.'],
  ['login hotfix', 'Customers on Safari are stuck in a login loop since this morning (about 30 reports). The fix was checked on preprod: 12 logins, 0 failures. Deploying replaces the live login service; rollback takes about 2 minutes.'],
  ['index migration', 'The new index layout is needed for the ranking change. The migration was dry-run locally; on preprod it rebuilds the index (about 8 minutes, search is slower meanwhile). No customer data is touched.'],
  ['release notes', 'Version 0.9 notes are written from 38 merged pull requests. Publishing creates a draft release on GitHub: nothing is visible to the public until you publish it there.'],
  ['ranking change', 'Boost values were tuned on the 50-query benchmark (+4% top-3 hits). Opening the PR only makes it reviewable; nothing changes for users.'],
  ['payment API key', 'The payment client is wired but has no key. Keys are secrets: agents never create them. You create it in the provider console and paste it in the vault.'],
  ['docs search engine', 'Two candidates were tested on 20 real queries. Built-in: no new service, slower on long pages. Hosted: faster to set up, adds a monthly cost and an outside service.'],
]
export const whyOf = (g: Gesture) => WHY.find(([k]) => g.title.toLowerCase().includes(k.toLowerCase()))?.[1]

export type Note = { id: string; project: string | null; title: string; body: string; tags: string[]; updated: string; relevant?: string[]; kind?: string; attested?: string; fresh?: 'fresh' | 'aging' | 'stale' } // project null = global
export const NOTES: Note[] = [
  { id: 'n1', project: 'bulq-app', title: 'Release rules', body: 'Hotfixes go to production only after a preprod check. A deploy outside working hours needs a second look.', tags: ['hotfix', 'production', 'deploy'], updated: '3 d' },
  { id: 'n2', project: 'bulq-app', title: 'Supplier filters design', body: 'Filters are applied server side; the front only sends the query.', tags: ['supplier', 'pr #212'], updated: '1 d' },
  { id: 'n3', project: 'bulq-app', title: 'Secrets handling', body: 'Keys live in the vault; agents read them, never create them.', tags: ['key', 'payment', 'secret'], updated: '2 w' },
  { id: 'n4', project: 'bulq-app', title: 'Login flow', body: 'Session cookie is set by the auth service; Safari blocks third-party cookies.', tags: ['login', 'hotfix'], updated: '5 d' },
  { id: 'n5', project: 'search-api', title: 'Index layout', body: 'One index per tenant, rebuilt nightly.', tags: ['index', 'migration'], updated: '4 d' },
  { id: 'n6', project: 'search-api', title: 'Ranking benchmark', body: 'Boost values are tuned on the 50-query benchmark.', tags: ['ranking'], updated: '1 w' },
  { id: 'n7', project: 'docs-site', title: 'Search options', body: 'Two candidates: built-in or hosted. Cost ceiling: 20 per month.', tags: ['search engine'], updated: '6 d' },
  { id: 'n8', project: 'docs-site', title: 'Release checklist', body: 'Draft first, publish after a read by a human.', tags: ['release'], updated: '2 w' },
  { id: 'g1', project: null, title: 'Production deploys', body: 'Never deploy to production after 18:00 or on Friday afternoon. A rollback command is written in the request before any go.', tags: ['production', 'deploy', 'hotfix'], updated: '1 w', relevant: ['bulq-app', 'search-api'] },
  { id: 'g2', project: null, title: 'Secrets and keys', body: 'One key per project and per environment, named <project>-<env>. Keys go in the vault, never in a file or a chat.', tags: ['key', 'secret', 'vault'], updated: '3 w', relevant: ['bulq-app'] },
  { id: 'g3', project: null, title: 'Pull request etiquette', body: 'Squash on merge; the squash message is written by hand. A PR too big to review in 20 minutes is split.', tags: ['pr', 'merge', 'review'], updated: '2 w', relevant: ['bulq-app', 'search-api', 'docs-site', 'openarbitre'] },
  { id: 'g4', project: null, title: 'Choosing an outside service', body: 'Prefer what runs locally. An outside service needs a monthly cost ceiling and an exit plan written down.', tags: ['search engine', 'hosted', 'service'], updated: '1 m', relevant: ['docs-site', 'search-api'] },
  { id: 'g5', project: null, title: 'My working hours', body: 'Deep work 9:00 to 12:00, no meetings. Reviews and merges after lunch.', tags: ['planning'], updated: '2 m' },
]
const META: Record<string, Partial<Note>> = {
  n1: { kind: 'rule', attested: 'by the Login hotfix session, 2 d ago', fresh: 'fresh' }, n3: { kind: 'rule', attested: 'by you, 2 w ago', fresh: 'aging' },
  n4: { kind: 'fact', attested: 'by the Login hotfix session, 1 h ago', fresh: 'fresh' }, n5: { kind: 'fact', attested: 'by the Index migration session, 4 d ago', fresh: 'aging' },
  n7: { kind: 'decision', attested: 'by the Docs search study session, 1 h ago', fresh: 'fresh' }, g1: { kind: 'convention', attested: 'by you, 1 w ago', fresh: 'fresh' },
  g2: { kind: 'convention', attested: 'by you, 3 w ago', fresh: 'aging' }, g4: { kind: 'convention', attested: 'by you, 1 m ago', fresh: 'stale' },
}
NOTES.forEach((n) => Object.assign(n, { kind: 'fact', attested: `by a session, ${n.updated} ago`, fresh: 'fresh' }, META[n.id]))
export const globalFor = (p: string) => NOTES.filter((n) => !n.project && n.relevant?.includes(p))
export const notesOf = (g: Gesture) => NOTES.filter((n) => (n.project === g.project || (!n.project && n.relevant?.includes(g.project ?? ''))) && n.tags.some((t) => g.title.toLowerCase().includes(t)))

export type PR = { n: number; repo: string; project: string; title: string; session?: string; checks: 'passing' | 'failing' | 'running'; reason: string; updated: string; size: string }
export const PRS: PR[] = [
  { n: 212, repo: 'acme/bulq-app', project: 'bulq-app', title: 'Supplier filters on the catalogue page', session: 'Supplier filters', checks: 'passing', reason: 'Review requested', updated: '6 min', size: '+412 −38' },
  { n: 215, repo: 'acme/bulq-app', project: 'bulq-app', title: 'Fix login loop on Safari', session: 'Login hotfix', checks: 'passing', reason: 'Review requested', updated: '14 min', size: '+18 −4' },
  { n: 209, repo: 'acme/bulq-app', project: 'bulq-app', title: 'Bump the date library', checks: 'failing', reason: 'Assigned to you', updated: '2 d', size: '+3 −3' },
  { n: 57, repo: 'acme/search-api', project: 'search-api', title: 'Ranking boosts from the benchmark', session: 'Ranking change', checks: 'running', reason: 'Review requested', updated: '30 min', size: '+96 −51' },
  { n: 55, repo: 'acme/search-api', project: 'search-api', title: 'Index layout v2 migration script', session: 'Index migration', checks: 'passing', reason: 'Assigned to you', updated: '1 h', size: '+240 −12' },
  { n: 91, repo: 'acme/docs-site', project: 'docs-site', title: 'Release notes for v0.9', session: 'Release notes', checks: 'passing', reason: 'Review requested', updated: '40 min', size: '+180 −0' },
]

export type Notif = { id: string; kind: string; text: string; project: string; when: string; target: { type: 'gesture'; match: string } | { type: 'session'; id: string } | { type: 'prs' } }
// Closed list of what notifies (AC-8.1); documented in prototype/wireframe/notifications.md
export const NOTIF_KINDS: [string, string][] = [
  ['You are named reviewer', 'A pull request names you reviewer or assignee. Opens the PR panel.'],
  ['A session waits for you', 'A session waits for your permission or your answer. Opens its request.'],
  ['The orchestrator asks a decision', 'A decision or a plan review from a project orchestrator. Opens its request.'],
  ['A run failed or its outcome is unknown', 'After a go, the executor reports a failure or lost contact. Opens the request with its outcome.'],
  ['A request no longer matches its source', 'A PR got merged or a ticket closed elsewhere. Opens the request to re-check it.'],
  ['A session went silent', 'No sign of life for 30 min while it should be working. Opens the Sessions panel on it.'],
  ['A session went idle', 'Nothing left to do for 30 min; it can be cleaned up. Opens the Sessions panel on it.'],
]
export const NOTIFS: Notif[] = [
  { id: 'x1', kind: 'A session waits for you', text: 'Login hotfix asks to deploy to production', project: 'bulq-app', when: '11 min', target: { type: 'gesture', match: 'login hotfix' } },
  { id: 'x2', kind: 'You are named reviewer', text: 'Review requested on PR #215 Fix login loop on Safari', project: 'bulq-app', when: '14 min', target: { type: 'prs' } },
  { id: 'x3', kind: 'A run failed or its outcome is unknown', text: 'Nightly index rebuild failed at step 2 of 3', project: 'search-api', when: '1 h', target: { type: 'session', id: 's5' } },
  { id: 'x4', kind: 'A session waits for you', text: 'Docs search study asks you to choose an engine', project: 'docs-site', when: '1 h', target: { type: 'gesture', match: 'docs search engine' } },
  { id: 'x6', kind: 'The orchestrator asks a decision', text: 'search-api orchestrator asks you to review the SA-9 plan', project: 'search-api', when: '20 min', target: { type: 'gesture', match: 'sa-9' } },
  { id: 'x7', kind: 'A request no longer matches its source', text: 'PR #207 was merged by hand: its merge request is out of date', project: 'bulq-app', when: '20 min', target: { type: 'gesture', match: 'pr #207' } },
  { id: 'x8', kind: 'A session went silent', text: 'Onboarding emails: no sign of life for 40 min', project: 'bulq-app', when: '10 min', target: { type: 'session', id: 's4' } },
  { id: 'x5', kind: 'A session went idle', text: 'Query cache has had nothing to do for 2 h', project: 'search-api', when: '2 h', target: { type: 'session', id: 's7' } },
]

export const CAL_FIXED = [
  { id: 'm1', title: 'Team standup', start: 9.5, minutes: 15 },
  { id: 'm2', title: 'Lunch', start: 12.5, minutes: 60 },
  { id: 'm3', title: 'Weekly sync', start: 16, minutes: 45 },
]

export const FILES: Record<string, { text: string; what: string; affects: string }> = {
  'CLAUDE.md': { text: '@AGENTS.md\n', what: 'Read by every Claude session at start.', affects: '8 Claude sessions in 3 projects' },
  'AGENTS.md': { text: '# AGENTS.md\n\nRules for any agent working in this repository.\n\n- Read before you write.\n- Comments say what, in one line.\n- Push only a green state.\n', what: 'Rules for every agent, whatever the tool.', affects: '10 sessions in 3 projects' },
  'review-pr': { text: '---\nname: review-pr\ndescription: Review a pull request for correctness\n---\n\nRead the diff, run the tests, write the result as a PR comment.\n', what: 'A skill agents call to review a pull request.', affects: 'Used 12 times this week' },
  'deploy-check': { text: '---\nname: deploy-check\ndescription: Checks before any production deploy\n---\n\n1. Preprod green for 30 min.\n2. Rollback command written in the request.\n', what: 'A skill agents call before asking for a deploy.', affects: 'Used 3 times this week' },
}

// ---------- C-TDD progress: openarbitre is a real snapshot (prototype/ctdd_snapshot.py), the rest is stub ----------
export type Step = 'done' | 'progress' | 'waiting' | 'todo' | 'skipped' | 'notreq'
export type Zone = 'Full' | 'Std' | 'Gen'
export type Profile = { phases: boolean[]; da: 'always' | 'optional' | 'never' }
export const ZONE_LABEL: Record<Zone, string> = { Full: 'Critical', Std: 'Normal', Gen: 'Generic' }
export const ZONES: Record<Zone, string> = { Full: 'Critical code (core rules, security, money): the full cycle.', Std: 'Normal code: no separate architecture step.', Gen: 'Generic code (CRUD, forms, glue): a one-line story, a quick spec, the plan, build and review.' }
// index 4 (devil's advocate) is driven by `da`
export const DEFAULT_PROFILES: Record<Zone, Profile> = {
  Full: { phases: [true, true, true, true, true, true, true, true], da: 'always' },
  Std: { phases: [true, true, false, true, true, true, true, true], da: 'always' },
  Gen: { phases: [true, true, false, true, true, false, true, true], da: 'optional' }, // story = one line, the task's title
}
export const required = (p: Profile, i: number) => i === 4 ? p.da !== 'never' : p.phases[i]
export type TaskState = 'done' | 'progress' | 'blocked' | 'todo'
export type Story = { id: string; title: string; zone: Zone; planReview?: 'waiting' | 'approved' | 'changes'; steps: Step[]; wait: string | null; questions: number; pr: { n: number; state: string } | null; plan?: { tasks: number; effort: string; prs: string; risks: string }; tasks: { id: string; title: string; state: TaskState; agentNote?: string; pr?: number | null; session?: string; updated?: string; notes?: string[] }[]; note?: string }
export const PHASES = ['Story', 'Specs', 'Architecture', 'Plan', 'Challenge', 'Test scaffold', 'Build', 'Review']
const D = 'done' as Step, P = 'progress' as Step, W = 'waiting' as Step, T = 'todo' as Step, K = 'skipped' as Step
const ZONE_OF: Record<string, Zone> = { 'BA-14': 'Full', 'BA-15': 'Gen', 'BA-16': 'Gen', 'SA-6': 'Gen', 'SA-8': 'Full', 'DS-1': 'Gen', 'DS-2': 'Gen', 'DS-3': 'Gen' }
const st = (id: string, title: string, steps: Step[], wait: string | null = null, pr: Story['pr'] = null, tasks: Story['tasks'] = []): Story => ({ id, title, zone: ZONE_OF[id] ?? 'Std', steps, wait, questions: 0, pr, tasks })
const ALL_DONE = [D, D, D, D, D, D, D, D]
export const PROGRESS: Record<string, Story[]> = {
  openarbitre: REAL_PROGRESS as Story[],
  'bulq-app': [
    st('BA-10', 'Catalogue page', ALL_DONE, null, { n: 198, state: 'merged' }), st('BA-11', 'Supplier sheet', ALL_DONE, null, { n: 204, state: 'merged' }),
    st('BA-12', 'Supplier filters', [D, D, D, D, D, D, D, W], 'Merge PR #212', { n: 212, state: 'open' }),
    st('BA-13', 'Login loop on Safari (hotfix)', [D, D, K, D, D, K, D, W], 'Deploy the login hotfix', { n: 215, state: 'open' }),
    st('BA-14', 'Payment setup', [D, D, D, D, D, D, P, T], null, null, [
      { id: 'T-1', title: 'Payment client and its port', state: 'done' }, { id: 'T-2', title: 'Checkout wiring', state: 'done' },
      { id: 'T-3', title: 'Payment API key in the vault', state: 'blocked', notes: ['n3', 'g2'], agentNote: 'Agent: blocked, no key in the vault yet' }, { id: 'T-4', title: 'End-to-end test on the sandbox', state: 'todo' }]),
    st('BA-15', 'Onboarding emails', [D, W, T, T, T, T, T, T], '3 questions in the specs'), st('BA-16', 'Invoices export', [T, T, T, T, T, T, T, T]),
  ],
  'search-api': [
    st('SA-5', 'Tenant indexes', ALL_DONE, null, { n: 48, state: 'merged' }), st('SA-6', 'Query cache spike', ALL_DONE, null, { n: 51, state: 'merged' }),
    st('SA-7', 'Ranking boosts', [D, D, D, D, D, D, W, T], 'Choose the regression threshold', { n: 57, state: 'draft' }, [
      { id: 'T-1', title: 'Benchmark harness', state: 'done' }, { id: 'T-2', title: 'Boost tuning', state: 'done' }, { id: 'T-3', title: 'Regression guard in CI', state: 'progress', agentNote: 'Agent: guard written, waits for the threshold you choose' }]),
    st('SA-8', 'Index layout v2', [D, D, D, D, D, D, D, W], 'Run the migration on preprod', { n: 55, state: 'open' }), { ...st('SA-9', 'Synonyms', [D, D, T, W, T, T, T, T], 'Review the plan', null, [
      { id: 'T-1', title: 'Synonym table and its loader', state: 'todo' }, { id: 'T-2', title: 'Query expansion with a cap of 3 synonyms', state: 'todo' },
      { id: 'T-3', title: 'Benchmark guard: no top-3 drop above the threshold', state: 'todo' }, { id: 'T-4', title: 'Admin page to edit synonyms', state: 'todo' }]),
      plan: { tasks: 4, effort: 'about 5 h of agent work', prs: '2 PRs: T-1..T-2, then T-3..T-4', risks: 'T-2 changes ranking for every tenant' } },
  ],
  'docs-site': [
    st('DS-1', 'New theme', ALL_DONE, null, { n: 80, state: 'merged' }), st('DS-2', 'Typo sweep', [D, K, K, D, K, K, D, D], null, { n: 88, state: 'merged' }),
    st('DS-3', 'Release notes v0.9', [D, D, K, D, D, K, D, W], 'Publish the draft release', { n: 91, state: 'open' }),
    st('DS-4', 'Docs search', [D, W, T, T, T, T, T, T], 'Choose the docs search engine'),
  ],
}
for (const [p, list] of Object.entries(PROGRESS)) if (p !== 'openarbitre') for (const x of list) x.tasks.forEach((t) => Object.assign(t, {
  pr: x.pr?.n ?? null, session: SESSIONS.find((y) => y.project === p && !y.orchestrator && x.title.toLowerCase().includes(y.name.toLowerCase().split(' ')[0]))?.name ?? `${x.id} build`,
  updated: { done: 'yesterday', progress: '12 min ago', blocked: '25 min ago', todo: 'not started' }[t.state],
}))
// ST-45 has no plan yet (step 4); its prototype iterations stand in as tasks (stub)
const st45 = (REAL_PROGRESS as Story[]).find((x) => x.id === 'ST-45')
if (st45) st45.tasks = [
  { id: 'P-1', title: 'Prototype v1, first screens', state: 'done', pr: null, session: 'ST-45 interface prototype', updated: '2026-12-06' },
  { id: 'P-2', title: 'Prototype v2, redesign after feedback', state: 'done', pr: null, session: 'ST-45 interface prototype', updated: '2026-12-06' },
  { id: 'P-3', title: 'Prototype v3, terminals, progress, orchestrators, zones', state: 'done', pr: null, session: 'ST-45 interface prototype', updated: '2026-12-06' },
  { id: 'P-4', title: 'Prototype v4, story tasks, knowledge cards, back navigation', state: 'done', pr: null, session: 'ST-45 interface prototype', updated: '2026-12-06', notes: ['g3'] },
  { id: 'P-5', title: 'Prototype v5, friction inbox, PR decisions, plan review', state: 'progress', pr: null, session: 'ST-45 interface prototype', updated: '2 min ago', agentNote: 'Agent: PR panel done, now the plan review banner' },
  { id: 'P-6', title: 'Annotated wireframe, one screenshot per journey', state: 'todo', agentNote: 'Agent: waits for your go on the prototype' },
]
export const storyState = (x: Story): 'waiting' | 'progress' | 'todo' | 'done' =>
  x.steps.includes('waiting') ? 'waiting' : x.steps.includes('progress') ? 'progress' : x.steps.every((v) => v === 'todo' || v === 'notreq') ? 'todo' : x.steps.every((v) => v === 'done' || v === 'skipped' || v === 'notreq') ? 'done' : 'progress'
// phases the zone does not require and that never ran show as "not required"
export const effective = (x: Story, p: Profile): Story => ({ ...x, steps: x.steps.map((v, i) => v === 'todo' && !required(p, i) ? 'notreq' : v) })
export const guessZone = (t: string): Zone => /auth|pay|secur|merge|deploy|migrat|key|lease|sync/i.test(t) ? 'Full' : /crud|list|form|export|page|settings|copy|typo|email|filter/i.test(t) ? 'Gen' : 'Std'

export const ORCH_CHAT: Record<string, { me: boolean; t: string }[]> = {
  'bulq-app': [{ me: false, t: 'BA-14 build is on track: client and checkout wiring done. T-3 is blocked on the payment key; it is in your requests.' }],
  'search-api': [{ me: false, t: 'SA-7 needs one decision from you: how much may top-3 hits drop before CI fails? Everything else is moving.' }],
  openarbitre: [{ me: false, t: 'ST-41 is merged. ST-45: prototype v3 is up; I wait for your feedback before the specs. ST-07 still needs your acceptance test.' }],
}
// Arbitrations asked by orchestrators (stub requests)
// Requests holding a checklist of sub-steps the pilot ticks (stub, one per project)
const cl = (id: string, project: string, title: string, command: string, items: string[], age: number): Gesture => ({ id, title, project, tool: 'claude', form: 'checklist', scope: '', command,
  options: [], steps: [], mine: false, risk: 'hands', score: 57, minutes: 30, stale: false, age, checklist: items.map((text, i) => ({ id: `${id}-${i}`, text })) })
export const CHECKLIST_GESTURES: Gesture[] = [
  cl('c-oa', 'openarbitre', 'Test prototype v6 by hand', 'The ST-45 session asks you to try what screenshots cannot show.',
    ['The Touch ID prompt', 'The two merge paths', 'A stale request', 'Check the live state', 'Keyboard on rows', 'A dark theme'], 12),
  cl('c-ba', 'bulq-app', 'Check the login hotfix on Safari by hand', 'The Login hotfix session asks you to confirm on real devices before it closes the story.',
    ['Log in on Safari (Mac)', 'Log in on Safari (iPhone)', 'Private window', 'Log out, then in again'], 30),
  cl('c-sa', 'search-api', 'Verify the index migration on preprod', 'The Index migration session asks you to spot-check results after the run.',
    ['Search 5 known queries', 'Compare top-3 with yesterday', 'Check the rebuild time in the logs'], 50),
  cl('c-ds', 'docs-site', 'Proofread the v0.9 release notes', 'The Release notes session asks a human read before publishing.',
    ['Read the highlights', 'Check every link', 'Spot names that must not be public'], 70),
]
export const ORCH_GESTURES: Gesture[] = [
  ...CHECKLIST_GESTURES,
  { id: 'o-stale', title: 'Merge PR #207: CSV export of suppliers', project: 'bulq-app', tool: 'claude', form: 'authorize', scope: 'merge', command: 'gh pr merge 207 --squash', object: { kind: 'code_review', locator: 'acme/bulq-app#207' },
    options: [], steps: [], mine: false, risk: 'medium', score: 66, minutes: 10, stale: true, age: 95, staleWhy: 'PR #207 was already merged on GitHub 20 min ago (by hand). The request no longer matches its source.' },
  { id: 'o-sa9', title: 'SA-9: review the plan before the build starts', project: 'search-api', tool: 'claude', form: 'decision', scope: '', command: 'The plan of SA-9 Synonyms is ready: 4 tasks, 2 PRs, about 5 h of agent work. Approve it to start the build.',
    options: [{ key: 'a', label: 'Approve: move to the next step' }], steps: [], mine: false, risk: 'choice', score: 52, minutes: 15, stale: false, age: 20, orch: 'SA-9', planOf: 'SA-9' },
  { id: 'o-sa7', title: 'SA-7: choose the ranking regression threshold', project: 'search-api', tool: 'claude', form: 'decision', scope: '', command: 'How much may top-3 hits drop before CI fails the build?',
    options: [{ key: 'a', label: '1 point (strict)' }, { key: 'b', label: '3 points (recommended)' }], steps: [], mine: false, risk: 'choice', score: 58, minutes: 10, stale: false, age: 35, orch: 'SA-7' },
  { id: 'o-ba15', title: 'BA-15: 3 questions on the onboarding emails specs', project: 'bulq-app', tool: 'claude', form: 'decision', scope: '', command: 'Send the welcome email at signup or after the first login? (2 more questions in the specs)',
    options: [{ key: 'a', label: 'At signup (recommended)' }, { key: 'b', label: 'After the first login' }], steps: [], mine: false, risk: 'choice', score: 45, minutes: 15, stale: false, age: 80, orch: 'BA-15' },
]

// PR decision diff (stub): what the PR decides, read instead of the code
export type Decision = { text: string; risk: 'high' | 'medium' | 'low'; files: string[] }
export const PR_DETAIL: Record<number, { decisions: Decision[]; invariants: [string, boolean][]; checks: [string, 'passing' | 'failing' | 'running'][] }> = {
  212: { decisions: [
    { text: 'Filters are applied on the server; the page only sends the query', risk: 'low', files: ['api/suppliers/filter.rs', 'web/catalogue/filters.tsx'] },
    { text: 'A new index on suppliers(category, region) to keep the list under 200 ms', risk: 'medium', files: ['migrations/0042_supplier_filters.sql'] },
    { text: 'Unknown filter values are ignored instead of failing the request', risk: 'medium', files: ['api/suppliers/filter.rs'] }],
    invariants: [['No supplier data crosses tenants', true], ['Every query is paginated', true], ['Migrations are reversible', true]],
    checks: [['Tests (412)', 'passing'], ['Lint', 'passing'], ['Review agent', 'passing']] },
  215: { decisions: [{ text: 'The session cookie is set with SameSite=Lax so Safari keeps it', risk: 'high', files: ['auth/session.rs'] }],
    invariants: [['Sessions expire after 12 h', true], ['No token in the URL', true]], checks: [['Tests (88)', 'passing'], ['Preprod login check', 'passing']] },
  209: { decisions: [{ text: 'Upgrade the date library to the next major version', risk: 'medium', files: ['package.json', 'web/utils/dates.ts'] }],
    invariants: [['Dates are shown in the user time zone', false]], checks: [['Tests (402)', 'failing'], ['Lint', 'passing']] },
  57: { decisions: [{ text: 'New boost values from the 50-query benchmark', risk: 'medium', files: ['ranking/boosts.toml'] }, { text: 'Ties are broken by freshness instead of id', risk: 'low', files: ['ranking/score.rs'] }],
    invariants: [['Ranking is deterministic for one query', true]], checks: [['Tests', 'running'], ['Benchmark', 'running']] },
  55: { decisions: [{ text: 'Index layout v2: one index per tenant and per language', risk: 'high', files: ['index/layout.rs', 'scripts/migrate_v2.sh'] }, { text: 'The old index is kept 7 days for rollback', risk: 'low', files: ['scripts/migrate_v2.sh'] }],
    invariants: [['No tenant sees another tenant result', true], ['Rebuild is resumable', true]], checks: [['Tests (230)', 'passing'], ['Dry run on a copy', 'passing']] },
  91: { decisions: [{ text: 'Release notes v0.9 grouped by feature, not by PR', risk: 'low', files: ['docs/releases/v0.9.md'] }],
    invariants: [['Every merged PR since v0.8 is listed', true]], checks: [['Link check', 'passing']] },
}

export type Friction = { id: string; text: string; kind: 'friction' | 'need'; where: string; nav: string; when: string; shot: boolean; status: 'new' | 'triaged' | 'story' | 'dropped' }
export const FRICTIONS: Friction[] = [
  { id: 'f1', text: 'I cannot see why the login hotfix is high risk without opening it', kind: 'friction', where: 'bulq-app · Needs you', nav: 'p=bulq-app', when: '10 min ago', shot: true, status: 'new' },
  { id: 'f2', text: 'Want to answer the 3 BA-15 questions in one go, not one by one', kind: 'need', where: 'bulq-app · “BA-15: 3 questions…”', nav: 'p=bulq-app', when: '25 min ago', shot: false, status: 'new' },
  { id: 'f3', text: 'The calendar should show agent work blocks, not only mine', kind: 'need', where: 'All projects · Today', nav: 'page=today', when: '1 h ago', shot: true, status: 'new' },
  { id: 'f4', text: 'Session names are too long in the strip', kind: 'friction', where: 'search-api · Needs you', nav: 'p=search-api', when: 'yesterday', shot: false, status: 'triaged' },
  { id: 'f5', text: 'Copy the PR summary into the merge message', kind: 'need', where: 'All projects · Pull requests', nav: 'page=prs', when: 'yesterday', shot: false, status: 'story' },
]
