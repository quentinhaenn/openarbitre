// Pull requests for me (ST-53; frames 05a to 05c): pure functions of `prs.list` and the two open reads (sessions, requests).
import { list, num, str, strings, type Obj } from './api.ts'
import type { Card } from './card.ts'
import type { Session } from './model.ts'

export const ENVIRONMENTS = ['employer', 'personal'] as const
export type Environment = (typeof ENVIRONMENTS)[number]

export type CheckState = 'success' | 'failure' | 'pending' | 'none'
export type Pr = {
  locator: string
  title: string
  author: string
  headRef: string
  head: string
  state: 'open' | 'closed' | 'merged'
  draft: boolean
  reviewRequested: boolean
  crossRepo: boolean
  checks: CheckState
  items: { name: string; state: string }[]
  roles: string[]
  additions: number
  deletions: number
  updatedAt: string
  /** Why a merge is not possible now (a refusal id), when it is not. */
  blocker?: string
  blockerText?: string
  /** Triage score of the engine (ST-181): the page shows and sorts it, never computes it. */
  group?: number
  impact?: Impact
  difficulty?: Difficulty
  decisions?: number
}
export type Impact = 'high' | 'medium' | 'unknown' | 'low'
export type Difficulty = 'S' | 'M' | 'L' | 'XL'
export type PrList = { environment: string; viewer: string; truncated: boolean; prs: Pr[] }

const CHECKS: CheckState[] = ['success', 'failure', 'pending', 'none']
const IMPACTS: Impact[] = ['high', 'medium', 'unknown', 'low']
const DIFFICULTIES: Difficulty[] = ['S', 'M', 'L', 'XL']

/** `null` when the document is not a `prs.list` answer. */
export function toPrList(d: Obj): PrList | null {
  const environment = str(d, 'environment')
  const viewer = str(d, 'viewer')
  if (!environment || viewer === undefined || !Array.isArray(d.prs)) return null
  const prs = list(d, 'prs').flatMap((o): Pr[] => {
    const locator = str(o, 'locator')
    const head = str(o, 'head')
    if (!locator || !head) return []
    return [
      {
        locator,
        title: str(o, 'title') ?? locator,
        author: str(o, 'author') ?? '',
        headRef: str(o, 'head_ref') ?? '',
        head,
        state: str(o, 'state') === 'merged' ? 'merged' : str(o, 'state') === 'closed' ? 'closed' : 'open',
        draft: o.draft === true,
        reviewRequested: o.review_requested === true,
        crossRepo: o.cross_repo === true,
        checks: CHECKS.find((c) => c === str(o, 'checks')) ?? 'none',
        items: list(o, 'items').map((c) => ({ name: str(c, 'name') ?? '', state: str(c, 'state') ?? 'none' })),
        roles: strings(o, 'roles'),
        additions: num(o, 'additions') ?? 0,
        deletions: num(o, 'deletions') ?? 0,
        updatedAt: str(o, 'updated_at') ?? '',
        blocker: str(o, 'blocker'),
        blockerText: str(o, 'blocker_message'),
        group: [1, 2, 3, 4].find((g) => g === num(o, 'group')),
        impact: IMPACTS.find((i) => i === str(o, 'impact')),
        difficulty: DIFFICULTIES.find((x) => x === str(o, 'difficulty')),
        decisions: num(o, 'decisions'),
      },
    ]
  })
  return { environment, viewer, truncated: d.truncated === true, prs }
}

export type Connect = { state: 'idle' | 'running' | 'done' | 'failed'; environment: string; code?: string; url?: string; login?: string; reason?: string }

/** `prs.account.connection`: gh's web login (ST-79). The URL is kept only if it is a github.com page. */
export function toConnect(d: Obj): Connect | null {
  const state = str(d, 'state')
  const environment = str(d, 'environment')
  if (!(state === 'idle' || state === 'running' || state === 'done' || state === 'failed') || environment === undefined) return null
  const url = str(d, 'url')
  return { state, environment, code: str(d, 'code'), url: url?.startsWith('https://github.com/') ? url : undefined, login: str(d, 'login'), reason: str(d, 'reason') }
}

/** The environments with a login: `prs.account.list`. */
export const toAccounts = (d: Obj): Record<string, string> =>
  Object.fromEntries(list(d, 'accounts').flatMap((a) => (str(a, 'environment') && str(a, 'login') ? [[str(a, 'environment')!, str(a, 'login')!]] : [])))

/** gh's signed-in logins (`prs.account.logins`) that no environment holds yet. */
export const usableLogins = (d: Obj, accounts: Record<string, string>): string[] =>
  list(d, 'logins').flatMap((a) => {
    const l = str(a, 'login')
    return l && !Object.values(accounts).some((x) => x.toLowerCase() === l.toLowerCase()) ? [l] : []
  })

/** "acme/app #7" from `acme/app#7`, and its parts. */
export const locatorParts = (locator: string) => {
  const m = /^([\w.-]+)\/([\w.-]+)#([1-9]\d*)$/.exec(locator)
  return m && m[1] !== '.' && m[1] !== '..' && m[2] !== '.' && m[2] !== '..' ? { owner: m[1], repo: m[2], n: m[3] } : null
}
export const githubUrl = (locator: string): string | null => {
  const p = locatorParts(locator)
  return p ? `https://github.com/${p.owner}/${p.repo}/pull/${p.n}` : null
}
export const locatorText = (locator: string) => locator.replace('#', ' #')

export const ROLE: Record<string, string> = { review_requested: 'Review requested', assignee: 'Assigned', authored: 'Yours' }
export const roleWords = (roles: string[]) => roles.map((r) => ROLE[r] ?? r).join(' · ')

const PASSING: Record<string, string> = { success: 'succeeded', skipped: 'skipped', neutral: 'neutral' }
/** "2 succeeded, 1 skipped, 1 neutral": the checks that did not fail, by what they said. */
export const tally = (items: Pr['items']): string =>
  Object.entries(PASSING)
    .map(([state, word]) => [items.filter((i) => i.state === state).length, word] as const)
    .filter(([n]) => n > 0)
    .map(([n, word]) => `${n} ${word}`)
    .join(', ')
/** The checks that contradict a success rollup. */
export const oddChecks = (items: Pr['items']) => items.filter((i) => !(i.state in PASSING))
export const anySucceeded = (items: Pr['items']) => items.some((i) => i.state === 'success')

export function checksWords({ checks, items }: Pick<Pr, 'checks' | 'items'>): string {
  if (checks !== 'success') return { failure: 'Checks fail', pending: 'Checks running', none: 'No checks' }[checks]
  if (items.length === 0) return 'No check listed'
  const odd = oddChecks(items).length
  if (odd) return `GitHub says success, but ${odd} of the ${items.length} checks listed ${odd === 1 ? 'does' : 'do'} not`
  return `${anySucceeded(items) ? 'No check failing' : 'None of the checks listed succeeded'}: ${tally(items)}`
}

/** The session that holds a PR: its branch is the PR's head branch, and the PR is not from a fork (RG-ST53-2.1). The last listed wins. */
export function holder(pr: Pick<Pr, 'headRef' | 'crossRepo'>, sessions: Session[] | null): Session | null {
  if (!sessions || pr.crossRepo || !pr.headRef) return null
  return sessions.filter((s) => s.branch === pr.headRef).at(-1) ?? null
}

/** The active request of scope merge citing this PR (RG-ST53-6.3). */
export const agentRequest = (pr: Pick<Pr, 'locator'>, cards: Card[]): Card | null =>
  cards.find((c) => c.scope === 'merge' && c.objects.some((o) => o.kind === 'code_review' && o.locator === pr.locator)) ?? null

/** The project of a row: the holder's, else the one of the request, else none (RG-ST53-6.2). */
export function projectOf(session: Session | null, request: Card | null, at: { session: (id: string) => string; request: (id: string) => { project: string } }, none: string): string {
  if (session) return at.session(session.id)
  if (request) return at.request(request.id).project
  return none
}

/** The sentence under the buttons (RG-ST53-6.4). */
export const footerText = (windowOpen: boolean) =>
  `${windowOpen ? 'No Touch ID needed (window open).' : 'Touch ID once, then the window stays open.'} Merge now and Hand to an agent exclude each other: handing it adds one request in Needs you, authorized once.`

/** The question asked before a merge while the session works or a phase waits (RG-ST53-2.2); `null` when none is needed. `phase`: the work item's current (first unvalidated) phase. */
export function confirmText(s: Session | null, phase: string): string | null {
  const busy = s && (s.state === 'active' || s.state === 'waiting_permission')
  const parts = [busy ? `The session ${s.role || s.id} is still ${s.state === 'active' ? 'working' : 'waiting for your permission'} on this branch.` : '', s && phase ? `The step “${phase}” of its story is not validated yet.` : '']
  const text = parts.filter(Boolean).join(' ')
  return text ? `${text} Merge anyway?` : null
}

/** The input of `prs.merge` (the page never sends a decision: the server's gate adds it). */
export const mergeInput = (environment: string, pr: Pick<Pr, 'locator' | 'head'>, title: string, message: string, reason = ''): Obj => ({
  environment,
  locator: pr.locator,
  head: pr.head,
  title,
  message,
  ...(reason.trim() ? { override_reason: reason.trim() } : {}),
})

/** The commit title offered: one line of at most 256 characters. */
export const defaultTitle = (pr: Pick<Pr, 'locator' | 'title'>) => `Merge ${pr.locator}: ${pr.title}`.replace(/\p{Cc}/gu, ' ').slice(0, 256)

/** A failed decision summary or an unreadable one: the two refusals "Merge anyway" answers. */
export const mergeAnywayOffered = (id: string) => id === 'pr_decision_failed' || id === 'pr_decision_unreadable'

const BLOCKER: Record<string, string> = {
  pr_draft: 'It is a draft.',
  pr_conflict: 'It has a merge conflict.',
  pr_mergeability_unknown: 'GitHub has not computed mergeability yet: check again in a moment.',
  pr_checks_failed: 'Checks are failing.',
  pr_checks_pending: 'Checks are still running.',
  pr_checks_missing: 'It has no checks.',
  pr_behind: 'The branch is behind its base.',
  pr_blocked: 'The repository’s rules block the merge (a review is probably missing).',
}

/** Why Merge now is off for a row, in words; the server's own sentence if the id is new. */
export const blockerWords = (pr: Pick<Pr, 'blocker' | 'blockerText'>): string | null => (pr.blocker ? (BLOCKER[pr.blocker] ?? pr.blockerText ?? pr.blocker) : null)

/** Why Merge now is off for a row, `null` when it is on: an old list first, then a draft or what the server says blocks it. */
export const mergeOff = (pr: Pick<Pr, 'draft' | 'blocker' | 'blockerText'>, old: boolean): string | null =>
  old ? 'The list is old: read it again before merging.' : pr.draft ? BLOCKER.pr_draft : blockerWords(pr)

/** Refusal ids of `prs.*` to plain sentences (merged into `card.ts` SENTENCE). The boolean says the server's message is appended. */
export const PR_SENTENCE: Record<string, [string, boolean]> = {
  ...Object.fromEntries(Object.entries(BLOCKER).map(([k, v]) => [k, [v, false]])),
  pr_input_invalid: ['the pull request, the commit title or the account is not valid.', true],
  pr_not_found: ['GitHub does not know this pull request for this account.', false],
  pr_not_open: ['the pull request is not open any more.', true],
  pr_head_moved: ['the pull request changed since you saw it: read it again before merging.', false],
  pr_merge_refused: ['GitHub refused the merge.', true],
  pr_forbidden: ['this GitHub account may not merge here.', false],
  pr_merge_unconfirmed: ['the merge may or may not have happened: refresh the list before trying again.', true],
  pr_account_unset: ['no GitHub account is set for this environment.', false],
  pr_account_unavailable: ['this GitHub account is not signed in on this machine.', true],
  pr_decision_failed: ['a rule that must hold is violated. Merge anyway needs a written reason.', true],
  pr_decision_unreadable: ['the decision summary could not be read. Merge anyway needs a written reason.', false],
  pr_override_reason_invalid: ['the reason must be one line of at most 500 characters.', false],
  forge_unreachable: ['GitHub cannot be reached.', false],
  forge_failed: ['GitHub failed.', true],
}

/** The line after a merge: what the decision check did. */
export const mergedText = (locator: string, decisionCheck: string) =>
  `Merged ${locatorText(locator)}. ${({ checked: 'The decision check found no violated rule and no refused decision.', overridden: 'Merged anyway: the reason is in the commit and the journal.', not_available: 'Decision check not available yet.' } as Record<string, string>)[decisionCheck] ?? ''}`.trim()

export type Decision = { id: string; category: string; summary: string; files: string[]; risk: string; coverage: string }
/** What the panel shows of `decisions` in a `diff.summary` answer (add-only key, never read by the gate). */
export type Decisions = { kind: 'absent' } | { kind: 'too_large' } | { kind: 'list'; items: Decision[] }

const RISKS = ['high', 'medium', 'low', 'unrated']
const COVERAGES = ['respects', 'violates', 'uncovered']

/** An unknown risk or coverage is shown as `unknown`, never as a known value. */
export function toDecisions(d: Obj): Decisions {
  if (str(d, 'decisions_error') === 'change_too_large') return { kind: 'too_large' }
  if (!Array.isArray(d.decisions)) return { kind: 'absent' }
  const items = list(d, 'decisions').flatMap((o): Decision[] => {
    const id = str(o, 'id')
    const summary = str(o, 'summary')
    if (!id || !summary) return []
    const risk = str(o, 'risk') ?? ''
    const coverage = str(o, 'coverage') ?? ''
    return [{ id, category: str(o, 'category') ?? '', summary, files: strings(o, 'files'), risk: RISKS.includes(risk) ? risk : 'unknown', coverage: COVERAGES.includes(coverage) ? coverage : 'unknown' }]
  })
  return { kind: 'list', items }
}

export const RISK_WORDS: Record<string, string> = { high: 'High risk', medium: 'Medium risk', low: 'Low risk', unrated: 'Not rated (no zone file)', unknown: 'Risk unknown' }
export const COVERAGE_WORDS: Record<string, string> = { respects: 'No violation in the rules that read its files', violates: 'Violates a rule', uncovered: 'No rule covers it', unknown: 'Coverage unknown' }
export const decisionsNote = (d: Decisions) =>
  d.kind === 'absent' ? 'Decisions: not computed yet.' : d.kind === 'too_large' ? 'Change too large to list its decisions.' : d.items.length === 0 ? 'No decision in this change.' : ''

/** The PRs of a project: the repo name of the locator equals the last segment of one of the project's repo paths. ponytail: name only (owner unknown on the path side), a full remote match if two repos share a name. */
export function prsOfProject(prs: Pr[], repos: string[]): Pr[] {
  const names = new Set(repos.map((r) => r.replace(/\/+$/, '').split('/').pop()?.toLowerCase()))
  return prs.filter((p) => {
    const repo = locatorParts(p.locator)?.repo
    return !!repo && names.has(repo.toLowerCase())
  })
}
