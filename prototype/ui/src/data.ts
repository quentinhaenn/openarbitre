// THROWAWAY prototype (ST-45). Gestures and own items are read from the real API; everything else is stub data.

export type Risk = 'high' | 'medium' | 'low' | 'hands' | 'choice' | 'mine'
export type Gesture = {
  id: string; title: string; project: string | null; tool: string; form: string; scope: string
  command: string; object?: { kind: string; locator: string }; options: { key: string; label: string }[]
  steps: string[]; address?: string; mine: boolean; risk: Risk; score: number; minutes: number
  due?: string; urgent?: boolean; stale: boolean; age: number
}
export type RunState = { state: 'running' | 'success' | 'failed' | 'refused' | 'deferred' | 'answered'; text: string }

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
]
export const projectColor = (p: string | null) => PROJECTS.find((x) => x.id === p)?.color ?? 'bg-zinc-400'

export type SessionState = 'working' | 'waiting' | 'idle' | 'finished'
export type Session = { id: string; project: string; name: string; state: SessionState; note: string; since: string; asks?: string; tool: string; log: string[] }
export const SESSIONS: Session[] = [
  { id: 's1', project: 'bulq-app', name: 'Supplier filters', state: 'waiting', tool: 'Claude', since: '6 min', asks: 'PR #212', note: 'PR #212 ready, asks to merge',
    log: ['Wrote 14 tests for the filter query builder', 'All checks pass on PR #212', 'Asked you to merge PR #212 into main'] },
  { id: 's2', project: 'bulq-app', name: 'Login hotfix', state: 'waiting', tool: 'Claude', since: '11 min', asks: 'login hotfix', note: 'Wants to deploy to production',
    log: ['Reproduced the login loop on Safari', 'Fix verified on preprod (12 logins, 0 failures)', 'Asked you to deploy to production'] },
  { id: 's3', project: 'bulq-app', name: 'Payment setup', state: 'waiting', tool: 'Claude', since: '25 min', asks: 'payment API key', note: 'Needs a key only you can create',
    log: ['Wired the payment client', 'Blocked: no API key in the vault', 'Asked you to create the key by hand'] },
  { id: 's4', project: 'bulq-app', name: 'Onboarding emails', state: 'working', tool: 'Claude', since: '3 min', note: 'Writing the welcome email template', log: ['Drafting templates'] },
  { id: 's5', project: 'search-api', name: 'Index migration', state: 'waiting', tool: 'Claude', since: '18 min', asks: 'index migration', note: 'Wants to migrate preprod',
    log: ['Migration script written and dry-run locally', 'Asked you to run it on preprod'] },
  { id: 's6', project: 'search-api', name: 'Ranking change', state: 'waiting', tool: 'Claude', since: '32 min', asks: 'ranking change', note: 'Wants to open its PR',
    log: ['Tuned boosts on the 50-query benchmark (+4% top-3 hits)', 'Asked to open PR #57'] },
  { id: 's7', project: 'search-api', name: 'Query cache', state: 'idle', tool: 'Claude', since: '2 h', note: 'Nothing to do since 2 h', log: ['Finished the cache spike'] },
  { id: 's8', project: 'docs-site', name: 'Release notes', state: 'waiting', tool: 'Codex', since: '40 min', asks: 'release notes', note: 'Wants to publish a draft release',
    log: ['Read 38 merged PRs since v0.8', 'Drafted the notes', 'Asked to publish the draft release v0.9'] },
  { id: 's9', project: 'docs-site', name: 'Docs search study', state: 'waiting', tool: 'Claude', since: '1 h', asks: 'docs search engine', note: 'Asks you to choose an engine',
    log: ['Compared 2 engines on 20 queries', 'Asked you to choose'] },
  { id: 's10', project: 'docs-site', name: 'Typo sweep', state: 'finished', tool: 'Claude', since: '3 h', note: 'Done, PR #88 merged', log: ['Fixed 41 typos', 'PR #88 merged'] },
]
export const sessionOf = (g: Gesture) => SESSIONS.find((s) => s.project === g.project && s.asks && g.title.toLowerCase().includes(s.asks.toLowerCase()))

export const WHY: [string, string][] = [
  ['PR #212', 'The supplier filters feature is finished: 14 new tests, all checks green, reviewed by the review agent with no blocking remark. Merging puts it in main; it ships with the next release.'],
  ['login hotfix', 'Customers on Safari are stuck in a login loop since this morning (about 30 reports). The fix was checked on preprod: 12 logins, 0 failures. Deploying replaces the live login service; rollback takes about 2 minutes.'],
  ['index migration', 'The new index layout is needed for the ranking change. The migration was dry-run locally; on preprod it rebuilds the index (about 8 minutes, search is slower meanwhile). No customer data is touched.'],
  ['release notes', 'Version 0.9 notes are written from 38 merged pull requests. Publishing creates a draft release on GitHub: nothing is visible to the public until you publish it there.'],
  ['ranking change', 'Boost values were tuned on the 50-query benchmark (+4% top-3 hits). Opening the PR only makes it reviewable; nothing changes for users.'],
  ['payment API key', 'The payment client is wired but has no key. Keys are secrets: agents never create them. You create it in the provider console and paste it in the vault.'],
  ['docs search engine', 'Two candidates were tested on 20 real queries. Built-in: no new service, slower on long pages. Hosted: faster to set up, adds a monthly cost and an outside service.'],
]
export const whyOf = (g: Gesture) => WHY.find(([k]) => g.title.toLowerCase().includes(k.toLowerCase()))?.[1]

export type Note = { id: string; project: string; title: string; body: string; tags: string[]; updated: string }
export const NOTES: Note[] = [
  { id: 'n1', project: 'bulq-app', title: 'Release rules', body: 'Hotfixes go to production only after a preprod check. A deploy outside working hours needs a second look.', tags: ['hotfix', 'production', 'deploy'], updated: '3 d' },
  { id: 'n2', project: 'bulq-app', title: 'Supplier filters design', body: 'Filters are applied server side; the front only sends the query.', tags: ['supplier', 'pr #212'], updated: '1 d' },
  { id: 'n3', project: 'bulq-app', title: 'Secrets handling', body: 'Keys live in the vault; agents read them, never create them.', tags: ['key', 'payment', 'secret'], updated: '2 w' },
  { id: 'n4', project: 'bulq-app', title: 'Login flow', body: 'Session cookie is set by the auth service; Safari blocks third-party cookies.', tags: ['login', 'hotfix'], updated: '5 d' },
  { id: 'n5', project: 'search-api', title: 'Index layout', body: 'One index per tenant, rebuilt nightly.', tags: ['index', 'migration'], updated: '4 d' },
  { id: 'n6', project: 'search-api', title: 'Ranking benchmark', body: 'Boost values are tuned on the 50-query benchmark.', tags: ['ranking'], updated: '1 w' },
  { id: 'n7', project: 'docs-site', title: 'Search options', body: 'Two candidates: built-in or hosted. Cost ceiling: 20 per month.', tags: ['search engine'], updated: '6 d' },
  { id: 'n8', project: 'docs-site', title: 'Release checklist', body: 'Draft first, publish after a read by a human.', tags: ['release'], updated: '2 w' },
]
export const notesOf = (g: Gesture) => NOTES.filter((n) => n.project === g.project && n.tags.some((t) => g.title.toLowerCase().includes(t)))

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
export const NOTIFS: Notif[] = [
  { id: 'x1', kind: 'A session waits for you', text: 'Login hotfix asks to deploy to production', project: 'bulq-app', when: '11 min', target: { type: 'gesture', match: 'login hotfix' } },
  { id: 'x2', kind: 'You are named reviewer', text: 'Review requested on PR #215 Fix login loop on Safari', project: 'bulq-app', when: '14 min', target: { type: 'prs' } },
  { id: 'x3', kind: 'A run failed', text: 'Nightly index rebuild failed at step 2 of 3', project: 'search-api', when: '1 h', target: { type: 'session', id: 's5' } },
  { id: 'x4', kind: 'A session waits for you', text: 'Docs search study asks you to choose an engine', project: 'docs-site', when: '1 h', target: { type: 'gesture', match: 'docs search engine' } },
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
