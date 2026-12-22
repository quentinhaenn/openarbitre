// Approving a phase on evidence that was shown: pure rules of screens/Approval.tsx (.ctdd/stories/ST-239/01_story.md). Tested by approval.test.ts.
import { list, num, str, type Obj, type Result } from './api.ts'
import { itemVerbs, type Verb } from './pilotWrites.ts'
import { toDocs, warningsOf, type Story } from './progress.ts'
import { projectOf } from './roadmap.ts'

export type Waiting = { chantier: string; project: string; phase: string; rev?: number; digest: string; base: string; approved: boolean; head: string; warnings: string[]; approve: Verb | null; changes: Verb | null }

/** The phase of `agents.chantier.show` that waits for the pilot, `null` when none does. `base`: the last commit the pilot approved, else where `startOf` says the work started (R-12). */
export function toWaiting(show: Obj, startOf: (session: string) => string = () => ''): Waiting | null {
  const chantier = str(show, 'chantier') ?? ''
  const phase = str(show, 'current')
  const phases = list(show, 'phases')
  const at = phases.findIndex((p) => str(p, 'name') === phase)
  if (!phase || str(show, 'end') || at < 0 || str(phases[at], 'state') !== 'to_validate') return null
  const history = list(show, 'history')
  const submitted = (name: string, before: number) => history.slice(0, before).findLast((e) => str(e, 'kind') === 'submitted' && str(e, 'phase') === name)
  const headOf = (e?: Obj) => (e && (str(e, 'head') || str(e, 'base'))) || ''
  const last = submitted(phase, history.length)
  const approved = history
    .slice(0, last ? history.indexOf(last) : history.length)
    .flatMap((e, i) => (str(e, 'kind') === 'validated' && str(e, 'by') === 'pilot' ? [headOf(submitted(str(e, 'phase') ?? '', i))] : []))
    .findLast(Boolean)
  const first = history.find((e) => str(e, 'kind') === 'submitted')
  const verbs = itemVerbs(show)
  const verb = (action: string, label: string): Verb | null => {
    const v = verbs.find((x) => x.action === action && x.enabled && x.name === 'agents.chantier.decide')
    return v ? { ...v, label } : null
  }
  return { chantier, project: str(show, 'project') ?? '', phase, rev: num(show, 'rev'), digest: str(show, 'digest') ?? '', base: approved ?? startOf(str(first ?? {}, 'by') ?? ''), approved: !!approved, head: headOf(last), warnings: warningsOf(last ?? {}), approve: verb('validate', 'Approve'), changes: verb('resume', 'Request changes') }
}

export type DocKind = 'sheet' | 'da' | 'review'
/** The document a phase hands over; `null` when it hands over a change. */
export const docKind = (phase: string): DocKind | null => (phase === 'sheet' || phase === 'da' || phase === 'review' ? phase : null)

export type Part = { title: string; state: 'reading' | 'missing' | 'folded' | 'shown'; why: string }

/** Why Approve waits or is locked, `null` when every part was shown. */
export function approveLock(parts: Part[]): string | null {
  const locked = (why: string) => `Approve is locked: ${why}. You can request changes.`
  if (!parts.length) return locked('nothing was handed over to read')
  const missing = parts.find((p) => p.state === 'missing')
  if (missing) return locked(missing.why)
  const next = parts.find((p) => p.state !== 'shown')
  if (!next) return null
  return next.state === 'reading' ? `Approve waits: reading ${next.title}.` : `Approve waits: open ${next.title} first.`
}

/** `null` when the document read now is the text shown, else why nothing may be sent. */
export function stillShown(name: string, text: string, now: Result): string | null {
  if (!now.ok) return `the document could not be read again: ${now.message || now.id}`
  return toDocs(now.data).find((d) => d.name === name)?.text === text ? null : 'the document changed since you read it: read it again'
}

/** The rules the `- Rules:` lines of a sheet cite, once each. */
export const citedRules = (sheet: string): string[] => [
  ...new Set([...sheet.matchAll(/^[ \t]*- Rules:(.*)$/gm)].flatMap((m) => m[1].split(',').map((x) => x.replaceAll('`', '').trim()).filter(Boolean))),
]

/** The two reads of a change: every path that differs between two commits, then one side of a file. */
export const changesInput = (repo: string, base: string, head: string): Obj => ({ repo, rev: head, under: '', since: base })
export const fileInput = (repo: string, rev: string, path: string): Obj => ({ repo, rev, path })

const KINDS = ['added', 'modified', 'deleted', 'renamed'] as const
export type Change = { path: string; kind: (typeof KINDS)[number]; old_path?: string; file: boolean; mode_changed?: true }

/** The changes of `repo.files` with `since`; `null` unless it answers for these two commits and every row is whole. */
export function toChanges(d: Obj, base: string, head: string): Change[] | null {
  if (d.rev !== head || d.since !== base || !Array.isArray(d.changes)) return null
  const out: Change[] = []
  for (const row of d.changes as unknown[]) {
    const o = (row && typeof row === 'object' ? row : {}) as Obj
    const kind = KINDS.find((k) => k === o.kind)
    const [path, old] = [str(o, 'path'), str(o, 'old_path')]
    if (!kind || !path || (kind === 'renamed' && !old) || typeof o.file !== 'boolean' || !['boolean', 'undefined'].includes(typeof o.mode_changed)) return null
    out.push({ path, kind, ...(old ? { old_path: old } : {}), file: o.file, ...(o.mode_changed ? { mode_changed: true as const } : {}) })
  }
  return out
}

export type Line = { t: ' ' | '-' | '+'; text: string; a?: number; b?: number }
const linesOf = (s: string) => (s ? s.replace(/\n$/, '').split('\n') : [])
/** Largest table the diff builds. */
const CELLS = 4_000_000

/** Line diff: common ends trimmed, longest common subsequence in the middle. */
export function lineDiff(before: string, after: string): Line[] {
  const [a, b] = [linesOf(before), linesOf(after)]
  let start = 0
  while (start < a.length && start < b.length && a[start] === b[start]) start++
  let end = 0
  while (end < a.length - start && end < b.length - start && a[a.length - 1 - end] === b[b.length - 1 - end]) end++
  const [n, m] = [a.length - start - end, b.length - start - end]
  // ponytail: quadratic table; above CELLS the middle is shown as removed then added, a linear-space diff if that reads badly
  const fits = (n + 1) * (m + 1) <= CELLS
  const w = m + 1
  const t = new Uint32Array(fits ? (n + 1) * w : 0)
  if (fits) for (let i = n - 1; i >= 0; i--) for (let j = m - 1; j >= 0; j--) t[i * w + j] = a[start + i] === b[start + j] ? t[(i + 1) * w + j + 1] + 1 : Math.max(t[(i + 1) * w + j], t[i * w + j + 1])
  const out: Line[] = []
  const same = (i: number, j: number) => out.push({ t: ' ', text: a[i], a: i + 1, b: j + 1 })
  for (let i = 0; i < start; i++) same(i, i)
  let [i, j] = [0, 0]
  while (i < n || j < m) {
    if (fits && i < n && j < m && a[start + i] === b[start + j]) same(start + i++, start + j++)
    else if (i < n && (j === m || !fits || t[(i + 1) * w + j] >= t[i * w + j + 1])) out.push({ t: '-', text: a[start + i], a: start + ++i })
    else out.push({ t: '+', text: b[start + j], b: start + ++j })
  }
  for (let k = end; k > 0; k--) same(a.length - k, b.length - k)
  return out
}

/** The changed lines with `context` lines around them, close groups joined. */
export function hunks(lines: Line[], context: number): Line[][] {
  const ranges: [number, number][] = []
  lines.forEach((l, i) => {
    if (l.t === ' ') return
    const last = ranges.at(-1)
    if (last && i - context <= last[1] + 1) last[1] = i + context
    else ranges.push([Math.max(0, i - context), i + context])
  })
  return ranges.map(([from, to]) => lines.slice(from, to + 1))
}

/** What the engine checked at this hand-over, never more (docs/contract/ST-217.md). */
export function checkedLines(o: { chantier: string; phase: string; head: string; sealed: boolean; cited: number }): string[] {
  const nothing = ['Anvil checked nothing in this hand-over.']
  if (!o.chantier.startsWith('st-') || !o.head) return nothing
  if (o.phase === 'skeleton') return [o.cited ? 'Anvil ran the tests tagged with the rules the tasks cite, and refused any that did not fail.' : 'The tasks cite no rule: Anvil ran no test.']
  if (o.phase !== 'code') return nothing
  return ['Anvil refused a task not done and a changed file outside the plan.', ...(o.sealed && o.cited ? ['Anvil checked that none of the red tests changed.'] : []), 'It did not run the tests.']
}

/** The stories of a name, in the project of the address when it has one (R-8). */
export function matching(all: Story[], id: string, project: string | undefined, projects: { name: string; repos: string[] }[]): Story[] {
  return all.filter((s) => s.story.toLowerCase() === id.toLowerCase() && (!project || projectOf(s.repo, projects) === project))
}
