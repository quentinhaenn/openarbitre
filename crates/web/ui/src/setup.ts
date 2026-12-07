// Read model and call plan of the project setup (ST-78): `agents.setup.show` rows, pages of 20, the ticked items as calls.
import { list, str, strings, type Obj, type Result } from './api.ts'

export const SHOW = 'agents.setup.show'
export const PAGE = 20

export type Item = { id: string; kind: 'knowledge' | 'epic'; text: string; files: string[]; cls: string; name: string; milestone: string; stories: string[]; exists: boolean; state: string }
export type SetupRepo = { repo: string; key: string; trusted: boolean; state: string; summary: string; items: Item[]; dropped: { what: string; reason: string }[] }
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

/** A screen limit, not a cap on the proposal. */
export const paged = <T,>(xs: T[], size = PAGE): T[][] => Array.from({ length: Math.ceil(xs.length / size) }, (_, i) => xs.slice(i * size, (i + 1) * size))

/** Start needs the trust and no running session. */
export const canSetup = (r: SetupRepo) => r.trusted && r.state !== 'running'

/** Validate needs the trust (a revoked one stops it: F-6). */
export const canValidate = (r: SetupRepo) => r.trusted

/** An epic already declared reads "replaces <name>". */
export const label = (i: Item) => (i.kind === 'epic' && i.exists ? `replaces ${i.name}` : '')

/** The calls of one page, in order: each ticked item's write. `edits` holds the text the pilot changed. */
export function plan(project: string, r: SetupRepo, page: Item[], ticked: Set<string>, edits: Record<string, string>): Call[] {
  return page
    .filter((i) => ticked.has(i.id) && i.state === 'pending')
    .map((i) => {
      const text = edits[i.id] ?? i.text
      const input: Obj =
        i.kind === 'knowledge'
          ? { project, kinds: [i.cls], statement: text, concerns: i.files.map((f) => `${r.repo}:${f}`), links: [`setup:${r.key}`] }
          : { name: i.name, title: text, milestone: i.milestone, repo: r.repo, story: i.stories }
      return { id: i.id, action: i.kind === 'knowledge' ? 'arbitre.memory.assert' : 'agents.epic.open', input }
    })
}

export type Outcome = { id: string; ok: boolean; why: string }

/** Runs the plan: each write, then `agents.setup.mark [id]` right after its success; a failure is kept and the others still go. */
export async function validate(project: string, r: SetupRepo, calls: Call[], run: (action: string, input: Obj) => Promise<Result | null>): Promise<Outcome[]> {
  const out: Outcome[] = []
  for (const c of calls) {
    const w = await run(c.action, c.input)
    if (w?.ok) {
      const m = await run('agents.setup.mark', { project, repo: r.repo, applied: [c.id] })
      out.push({ id: c.id, ok: true, why: m?.ok ? '' : 'written, but not marked' })
    } else out.push({ id: c.id, ok: false, why: w ? w.id : 'nothing was sent' })
  }
  return out
}
