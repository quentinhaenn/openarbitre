// Read model and call plan of the project setup (ST-78): `agents.setup.show` rows, pages of 20, the ticked items as calls.
import { list, str, strings, type Obj, type Result } from './api.ts'

export const SHOW = 'agents.setup.show'

export type Item = { id: string; kind: 'knowledge' | 'epic'; text: string; files: string[]; cls: string; name: string; milestone: string; stories: string[]; exists: boolean; state: string }
export type SetupRepo = { repo: string; name: string; key: string; trusted: boolean; state: string; summary: string; items: Item[]; dropped: { what: string; reason: string }[] }
export type Call = { id: string; action: string; input: Obj }

const item = (o: Obj, kind: Item['kind']): Item => ({
  id: str(o, 'id') ?? '',
  kind,
  text: kind === 'epic' ? (str(o, 'title') ?? '') : (str(o, 'text') ?? ''),
  files: strings(o, 'files'),
  cls: str(o, 'class') ?? '',
  name: str(o, 'name') ?? '',
  milestone: str(o, 'milestone') ?? '',
  stories: strings(o, 'stories'),
  exists: o.exists === true,
  state: str(o, 'state') ?? 'pending',
})

export function toSetup(d: Obj): SetupRepo[] {
  return list(d, 'repos').map((r) => ({
    repo: str(r, 'repo') ?? '',
    name: str(r, 'name') ?? '',
    key: str(r, 'key') ?? '',
    trusted: r.trusted === true,
    state: str(r, 'state') ?? 'none',
    summary: str(r, 'summary') ?? '',
    items: [...list(r, 'knowledge').map((o) => item(o, 'knowledge')), ...list(r, 'epics').map((o) => item(o, 'epic'))],
    dropped: list(r, 'dropped').map((o) => ({ what: str(o, 'what') ?? '', reason: str(o, 'reason') ?? '' })),
  }))
}

/** The items still to decide, in page order. */
export const pending = (r: SetupRepo): Item[] => r.items.filter((i) => i.state === 'pending')

/** The pending items of a repository by kind: knowledge classes, then epics, each in proposal order. */
export function groups(r: SetupRepo): { kind: string; items: Item[] }[] {
  const m = new Map<string, Item[]>()
  for (const i of pending(r)) m.set(i.kind === 'epic' ? 'epic' : i.cls, [...(m.get(i.kind === 'epic' ? 'epic' : i.cls) ?? []), i])
  return [...m].map(([kind, items]) => ({ kind, items })).sort((a, b) => Number(a.kind === 'epic') - Number(b.kind === 'epic'))
}

/** One pass over all repositories: trust the untrusted ones, then start each repository that is not running. */
export function startPlan(project: string, repos: SetupRepo[]): Call[] {
  const trust = repos.filter((r) => !r.trusted).map((r) => ({ id: r.repo, action: 'agents.trust.set', input: { project, repo: r.repo, trusted: 'yes' } }))
  const start = repos.filter((r) => r.state !== 'running').map((r) => ({ id: r.repo, action: 'agents.setup.start', input: { project, repo: r.repo } }))
  return [...trust, ...start]
}

/** Start needs the trust and no running session. */
export const canSetup = (r: SetupRepo) => r.trusted && r.state !== 'running'

/** Validate needs the trust (a revoked one stops it: F-6). */
export const canValidate = (r: SetupRepo) => r.trusted

/** An epic already declared reads "replaces <name>". */
export const label = (i: Item) => (i.kind === 'epic' && i.exists ? `replaces ${i.name}` : '')

/** The calls of a set of items, in order: each ticked item's write. `edits` holds the text the pilot changed. */
export function plan(project: string, r: SetupRepo, page: Item[], ticked: Set<string>, edits: Record<string, string>): Call[] {
  return page
    .filter((i) => ticked.has(i.id) && i.state === 'pending')
    .map((i) => {
      const text = edits[i.id] ?? i.text
      const input: Obj =
        i.kind === 'knowledge'
          ? nodeInput(project, r.name, i.cls, text, i.files)
          : { name: i.name, title: text, milestone: i.milestone, repo: r.repo, story: i.stories, after: [] }
      return { id: i.id, action: i.kind === 'knowledge' ? 'anvil.kg.node.add' : 'agents.epic.open', input }
    })
}

/** `unknown`: no readable answer, the write may have happened. */
export type Outcome = { id: string; ok: boolean; why: string; unknown?: true }
/** Only an item the server refused stays ticked: validating again never sends an unknown one by itself (ST-214 RG-11). */
export const staysTicked = (_o: Outcome): boolean => { throw new Error('ST-214 T-2') }

/** Runs the plan: each write, then `agents.setup.mark [id]` right after its success; a failure is kept and the others still go. */
type Send = (action: string, input: Obj) => Promise<Result | null>

/** A send that throws counts as one that got no answer. */
const attempt = async (f: () => ReturnType<Send>) => {
  try {
    return await f()
  } catch {
    return null
  }
}

/** Each write on the plain route (not pilot-only), then one pilot-only `agents.setup.mark` for all written ids. */
export async function validate(project: string, r: SetupRepo, calls: Call[], write: Send, mark: Send): Promise<Outcome[]> {
  const out: Outcome[] = []
  for (const c of calls) {
    const w = await attempt(() => write(c.action, c.input))
    out.push(w?.ok ? { id: c.id, ok: true, why: '' } : { id: c.id, ok: false, why: w ? `${w.id}: ${w.message}` : 'nothing was sent' })
  }
  const applied = out.filter((o) => o.ok).map((o) => o.id)
  if (applied.length === 0) return out
  const m = await attempt(() => mark('agents.setup.mark', { project, repo: r.repo, applied }))
  return m?.ok ? out : out.map((o) => (o.ok ? { ...o, why: 'written, but not marked' } : o))
}

// ---- ST-176 skeleton ----
/** The setup state of a repository in words. */
export const setupLine = (r: SetupRepo): string => {
  const state = r.state === 'none' ? 'Setup not started' : r.state === 'running' ? 'Setup running' : r.summary || 'Setup ended'
  return r.trusted ? state : `Not trusted. ${state}`
}
/** Replay offers itself once a setup ended on a trusted repository. */
export const canReplay = (r: SetupRepo): boolean => r.trusted && r.state === 'ended'
/** The calls that start a setup again on one repository: the trust if missing, then the start; none while it runs. */
export const replayCalls = (project: string, r: SetupRepo): Call[] => (r.state === 'running' ? [] : startPlan(project, [r]))
const CLASS_OF: Record<string, [string, 'positive' | 'negative' | null]> = { trap: ['finding', 'negative'], finding: ['finding', 'positive'], decision: ['decision', null], convention: ['convention', null], 'file/component': ['finding', 'positive'] }
/** The `node.add` input of a setup knowledge item (`plan` uses it). `repo` is the registry name; empty means no link. */
export const nodeInput = (project: string, repo: string, cls: string, text: string, files: string[]): Obj => {
  const [c, polarity] = CLASS_OF[cls] ?? ['hypothesis', null]
  // A convention applies to its files; the other classes concern them (memory tbox).
  const rel = c === 'convention' ? 'applies_to' : 'concerns'
  const concerns = repo ? files.map((f) => `${rel}:file:${repo}:${f}`) : []
  const asHypothesis = c === 'finding' && !concerns.length
  return {
    class: asHypothesis ? 'hypothesis' : c,
    statement: text,
    ...(polarity && !asHypothesis ? { polarity } : {}),
    project,
    ...(concerns.length ? { links: concerns } : {}),
  }
}
