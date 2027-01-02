// Inputs the page builds, through its real builders: the source of `ui-inputs.json` (ST-166). Owner-written; a coder never edits it.
import { changesInput, fileInput } from './approval.ts'
import { excerptInput, reportInput } from './live.ts'
import { declareInput } from './agentSettings.ts'
import { SYNC_INPUT } from './calendarSync.ts'
import { pilotCall, toCard, type Action } from './card.ts'
import { stepCapacity } from './model.ts'
import { addInput, projectEdit } from './projects.ts'
import { progressInput, storyInput } from './progress.ts'
import { callInput, itemVerbs, sessionVerbs, type Verb } from './pilotWrites.ts'
import { compileInput, statusInput, verifyInput } from './laws.ts'
import { mergeInput } from './prs.ts'
import { askInput, overrideInput, reviewsInput, settleInput, verdictInput } from './verdicts.ts'
import { calendarRefreshInput, listInput, refreshInput } from './snapshot.ts'
import { summarizeInput } from './summarize.ts'
import { plan, startPlan, type SetupRepo } from './setup.ts'
import { addNodeInput, answerInput, linkInput, readInput, searchInput, supersedeInput, traceInput } from './kg.ts'
import { budgetInput, limitsInput, runLimitsInput, tierInput, unsetInput } from './agentSettings.ts'
import { acceptInput } from './cards.ts'
import type { Obj } from './api.ts'
import { RESOLVE, resolveInput } from './orchestrator.ts'
import { composeMessage, launchInput } from './agentPanel.ts'
import { CLOSE_RESULT, closeResultInput } from './results.ts'

export type Pair = { action: string; input: Obj }

const card = toCard({
  id: 'g1', title: 'Deploy it', form: 'authorize', state: 'waiting', playable: true, verified: true, critical: false,
  fingerprint: 'fp1', modified_at: 100, command: 'deploy.sh', scope: 'merge', target: 'prod-eu', blockers: [], target_branch: 'main', head: 'abc1234def',
  objects: [{ kind: 'code_review', locator: 'o/r#7', seen_version: '7' }], options: [], steps: [],
})!
const actions: Action[] = [{ t: 'go' }, { t: 'withdraw' }, { t: 'done' }, { t: 'defer', minutes: 60 }, { t: 'sendBack' }, { t: 'tick', index: 1, on: true }, { t: 'subAdd', text: 'more' }, { t: 'choose', key: 'a', label: 'A' }]
const gestures: Pair[] = actions.map((a) => {
  const c = pilotCall(card, a)!
  return { action: c.name, input: c.body.input as Obj }
})

const repo: SetupRepo = {
  repo: '/r', name: 'r', key: '/r', trusted: false, state: 'none', summary: '', dropped: [],
  items: [
    { id: 'k1', kind: 'knowledge', cls: 'trap', text: 'a trap', files: ['a.rs'], state: 'pending', name: '', milestone: '', stories: [] },
    { id: 'e1', kind: 'epic', cls: '', text: 'Login', files: [], state: 'pending', name: 'login', milestone: 'v1', stories: ['S-1=Form'] },
  ] as unknown as SetupRepo['items'],
}
const setup: Pair[] = [...startPlan('acme', [repo]), ...plan('acme', repo, repo.items, new Set(['k1', 'e1']), {})].map((c) => ({ action: c.action, input: c.input }))

const kgForm = { cls: 'decision', statement: 'Use sqlite', polarity: '', name: '', level: 'project' as const, project: 'acme', environment: 'employer', concerns: [] }

// One row per served call (docs/contract/ST-217.md, `VerbRow`; the session shape of docs/contract/ST-216.md).
const flat = (action: string, name: string, option: string, expects: Obj, takes_note = false) => ({ action, label: action, name, option, enabled: true, reason: '', takes_note, confirm: false, expects })
const item: Obj = { actions: [
  flat('resume', 'agents.chantier.decide', 'resume', { chantier: 'c1', rev: 3 }, true),
  flat('resume_extend_cap', 'agents.chantier.decide', 'resume', { chantier: 'c1', rev: 3, extend_cap: 'true' }, true),
  flat('back-plan', 'agents.chantier.decide', 'back-plan', { chantier: 'c1', rev: 3 }, true),
  flat('reopen-plan', 'agents.chantier.reopen', '', { chantier: 'c1', phase: 'plan', rev: 3 }),
  flat('end', 'agents.chantier.end', '', { chantier: 'c1', rev: 3 }),
  flat('abandon', 'agents.chantier.abandon', '', { chantier: 'c1', rev: 3 }),
  flat('reconcile_now', 'agents.reconcile', '', { chantier: 'c1' }),
  flat('settle_release', 'agents.chantier.settle', '', { chantier: 'c1', answer: 'release' }),
] }
const nested = (action: string, to: string, input: Obj) => ({ action, label: action, enabled: true, reason: '', expects: { action: to, input } })
const sessionRow: Obj = { id: 's-1', other_actions: [nested('stop', 'agents.session.stop', { id: 's-1' }), nested('declare_lost', 'agents.session.declare-lost', { id: 's-1', confirm: true }), nested('declare_ended', 'agents.session.declare-ended', { id: 's-1', confirm: true })] }
const verbs: Pair[] = [...itemVerbs(item), ...sessionVerbs(sessionRow)].map((v: Verb) => ({ action: v.name, input: callInput(v, 'p1', v.takesNote ? 'try again' : '') }))

const seenPr = { locator: 'o/r#7', head: 'abc', base: 'main', report: 'rep-1', review_version: 4 }

export const CASES: Pair[] = [
  { action: 'anvil.kg.search', input: searchInput('cache', { mode: 'project', project: 'acme' }, 'tok') },
  { action: 'anvil.kg.read', input: readInput('D1', 2) },
  { action: 'anvil.kg.node.add', input: addNodeInput(kgForm)! },
  { action: 'anvil.kg.link', input: linkInput('D1', 'motivates', 'F2')! },
  { action: 'anvil.kg.supersede', input: supersedeInput('D1', 'better')! },
  { action: 'anvil.kg.withdraw', input: traceInput('D1') },
  { action: 'anvil.kg.question.answer', input: answerInput('Q1', 'keep both')! },
  { action: 'agents.settings.tier', input: tierInput({ tier: 2, model: 'opus', effort: 'high' })! },
  { action: 'agents.settings.machine-limits', input: limitsInput({ memoryShare: '50', sessionGb: '4', diskGb: '20', load: '1.5', pressure: 'high' })! },
  { action: 'agents.settings.run-limits', input: runLimitsInput('60000000', '90')! },
  { action: 'agents.chantier.budget', input: budgetInput([{ input: { chantier: 'c1', rev: 3 } }], 'p1', '12000000')! },
  { action: 'agents.role.unset', input: unsetInput('codeur') },
  { action: 'law.status', input: statusInput('/r') },
  { action: 'law.compile', input: compileInput('/r') },
  { action: 'law.verify', input: verifyInput('/r') },
  { action: 'agents.session.send', input: { id: 's-1', text: (composeMessage('[ref: review pr=o/r#7 head=abc]', 'Why is this risky?') as { text: string }).text } },
  { action: 'agents.session.launch', input: launchInput('ST-9', '/r', 'coder') },
  ...gestures,
  ...setup,
  { action: 'agents.role.set', input: declareInput({ role: 'coder', model: 'haiku', effort: 'low' }) },
  { action: 'agents.card.list', input: { project: 'p1' } },
  { action: 'agents.card.accept', input: acceptInput('p1')! },
  { action: 'plan.add', input: addInput('Write', '30', 'acme') },
  { action: 'plan.add', input: addInput('Write', '', '') },
  { action: 'plan.edit', input: projectEdit('item-1', 'acme') },
  { action: 'plan.edit', input: projectEdit('item-1', '') },
  { action: 'plan.capacity.set', input: { minutes: stepCapacity(480, 1) } },
  { action: 'plan.calendar.version', input: {} },
  { action: 'plan.calendar.refresh', input: calendarRefreshInput() },
  { action: 'plan.calendar.refresh', input: calendarRefreshInput(true) },
  { action: 'plan.blocks.preview', input: { ...SYNC_INPUT } },
  { action: 'plan.blocks.apply', input: { ...SYNC_INPUT } },
  // The page's approval of a sheet: the served call, its identity and the cycle it confirms.
  { action: 'agents.chantier.decide', input: { ...callInput(itemVerbs({ actions: [flat('validate', 'agents.chantier.decide', 'validate', { chantier: 'c1', rev: 3, digest: 'ab'.repeat(32) })] })[0], 'p1', ''), cycle: 'full', size: 'M' } },
  { action: 'repo.files', input: changesInput('/r', 'a'.repeat(40), 'b'.repeat(40)) },
  { action: 'repo.file', input: fileInput('/r', 'a'.repeat(40), 'src/a.rs') },
  { action: 'agents.progress.list', input: progressInput() },
  { action: 'agents.story.documents', input: storyInput('st-9', 'acme') },
  { action: RESOLVE, input: resolveInput('push-1', 'delivered') },
  { action: RESOLVE, input: resolveInput('push-1', 'resend') },
  ...verbs,
  { action: CLOSE_RESULT, input: closeResultInput({ project: 'p1', key: 'bench', rev: 1 }) },
  { action: 'prs.list', input: listInput('employer') },
  { action: 'prs.version', input: listInput('employer') },
  { action: 'prs.refresh', input: refreshInput('employer') },
  { action: 'prs.refresh', input: refreshInput('personal', true) },
  { action: 'prs.merge', input: mergeInput('employer', seenPr, 'Merge', 'msg') },
  { action: 'diff.reviews', input: reviewsInput('o/r#7') },
  { action: 'diff.verdict', input: verdictInput('o/r#7', 'a'.repeat(40), { id: 'd1', revision: 'r1' }, 'rejected', 'too risky') },
  { action: 'diff.verdict', input: verdictInput('o/r#7', 'a'.repeat(40), { id: 'd1', revision: 'r1' }, 'accepted') },
  { action: 'diff.verdict', input: verdictInput('o/r#7', 'a'.repeat(40), { id: 'd1', revision: 'r1' }, 'acknowledged') },
  { action: 'diff.ask', input: askInput('o/r#7', 'a'.repeat(40), { id: 'd1', revision: 'r1' }, 'why?') },
  { action: 'diff.objection.resolve', input: settleInput('o/r#7', 'config:x', 'fixed since') },
  { action: 'diff.override', input: overrideInput('o/r#7', { head: 'a'.repeat(40), report: 'rep-1', version: 4 }, ['analysis_partial'], 'too large') },
  { action: 'diff.summarize', input: summarizeInput('o/r#7', 'a'.repeat(40)) },
  { action: 'diff.report', input: reportInput('o/r#7', 'a'.repeat(40)) },
  { action: 'diff.excerpt', input: excerptInput('/r', 'a'.repeat(40), 'a/b.rs', 'new', { start: 3, end: 5 }, 12) },
]
