// Live review (ST-220 wiring): a real pull request read through `diff.report`, its text through `diff.excerpt`. Pure mappers, then the loaders.
import { post, read, type Obj, type Result } from './api.ts'
import type { Kind, Window } from './excerpt.ts'
import type { Fixture } from './fixtures/index.ts'
import { locatorParts } from './prs.ts'
import type { Comparison, Report } from './renderDecision.ts'

export const selOf = (locator: string) => `pr:${locator}`
export const locatorOfSel = (sel?: string): string | null => (sel?.startsWith('pr:') && locatorParts(sel.slice(3)) ? sel.slice(3) : null)
/** The locator `sel` names, as the list spells it (ST-245 rule 6). */
export const locatorIn = (rows: { locator: string }[], sel?: string): string | null => {
  const loc = locatorOfSel(sel)
  return loc && (rows.find((r) => r.locator.toLowerCase() === loc.toLowerCase())?.locator ?? loc)
}
/** The list gives no base: the clone's default branch is used (signed `diff.report` behaviour). */
export const reportInput = (pr: string, head: string): Obj => ({ pr, head })

export type LiveOutcome = { kind: 'ok'; report: Report; comparison?: Comparison; id?: string } | { kind: 'refused'; id: string; text: string }

const REFUSALS: Record<string, string> = {
  pr_input_invalid: 'The request was malformed (pull request, head or base).',
  pr_not_local: 'No local clone of this repository is registered. Run `anvil diff summarize` inside it once.',
  head_unavailable: 'The head commit is not in the local clone. Anvil never fetches: fetch the pull request in the clone, then read again.',
  base_unavailable: 'The base commit (the clone\u2019s default branch) is not in the local clone. Anvil never fetches.',
  git_unsupported: 'The installed git is older than the floor (2.45.0).',
  partial_clone_unsupported: 'The clone is a partial clone: Anvil does not read those. A complete clone is needed.',
  unsafe_attributes: 'The repository\u2019s attributes are not safe to read through.',
  invalid_rev: 'The head or base could not be resolved to a commit.',
  comparison_conflict: 'A different comparison is already stored under the same key. Nothing was overwritten.',
}
/** A refusal in words: the signed ones have their own, any other is shown verbatim. */
export const refusalWords = (id: string, message: string): string => (Object.hasOwn(REFUSALS, id) ? `${id}: ${REFUSALS[id]}` : `${id}: ${message}`)

export function outcomeOf(r: Result): LiveOutcome {
  if (!r.ok) return { kind: 'refused', id: r.id, text: refusalWords(r.id, r.message) }
  const report = r.data.report
  if (!report || typeof report !== 'object') return { kind: 'refused', id: 'unexpected', text: 'unexpected: the answer holds no report.' }
  const c = r.data.comparison
  return { kind: 'ok', report: report as Report, comparison: c && typeof c === 'object' ? (c as Comparison) : undefined, id: typeof r.data.id === 'string' ? r.data.id : undefined }
}

type Cmp = Pick<Comparison, 'blocks'> & { head?: string; base?: { resolved?: string } }
/** `new` reads the head, `old` the resolved merge base; never the requested oid (contract, PR 1). */
export const excerptRef = (side: string, c?: Cmp): string | null => (side === 'new' ? c?.head : side === 'old' ? c?.base?.resolved : undefined) ?? null
/** The commit and the path one side reads: a renamed file's old side is its `old_path` at the base. */
export function excerptTarget(side: string, path: string, c?: Cmp): { ref: string; path: string } | null {
  const ref = excerptRef(side, c)
  if (!ref) return null
  return { ref, path: (side === 'old' && c?.blocks.find((b) => b.path === path && b.old_path)?.old_path) || path }
}
export const excerptInput = (repo: string, ref: string, path: string, side: string, r: { start: number; end: number }, context: number): Obj => ({ repo, ref, path, side, start: r.start, end: r.end, context })

export function toWindow(d: Obj, kind: Kind): Window | null {
  const w = d.window as Obj | undefined
  if (typeof d.side !== 'string' || typeof d.path !== 'string' || !w || typeof w.start !== 'number' || typeof w.end !== 'number' || !Array.isArray(d.lines)) return null
  const lines: Window['lines'] = []
  for (const l of d.lines as Obj[]) {
    if (typeof l.line !== 'number' || typeof l.text !== 'string') return null
    lines.push([l.line, l.text, kind])
  }
  return { side: d.side, path: d.path, start: w.start, end: w.end, lines }
}

/** The changed ranges of the blocks, one request per side that has one. */
export function blockRequests(c: Pick<Comparison, 'blocks'>, cap: number): { side: string; path: string; start: number; end: number }[] {
  return c.blocks.flatMap((b) => (['old', 'new'] as const).flatMap((side) => (b[side] ? [{ side, path: b.path, start: b[side]!.start, end: b[side]!.end }] : []))).slice(0, cap)
}

// ---- loaders (explicit user action only) ----
export type LiveState =
  | { kind: 'loading'; since: number }
  | { kind: 'down' }
  | { kind: 'refused'; id: string; text: string }
  | { kind: 'ok'; fx: Fixture; head: string }

const states = new Map<string, LiveState>()
const subs = new Set<() => void>()
let ver = 0
const set = (loc: string, s: LiveState) => (states.set(loc, s), ver++, subs.forEach((f) => f()))
export const live = { get: (loc: string) => states.get(loc), subscribe: (f: () => void) => (subs.add(f), () => void subs.delete(f)), snapshot: () => ver }

/** One id per page load, sent with every `diff.report` so the server drops the ones this page abandoned. */
const PAGE = crypto.randomUUID()
let flight: { loc: string; ctl: AbortController } | null = null

const readings = new Map<string, { text: string; n: number }>()
/** The id sources are marked read under: another one as soon as the report shows another text for the same head (ST-235 R-2). */
function readingId(at: string, r: Report, c?: Comparison): string {
  const text = JSON.stringify([r.base?.resolved, r.decisions?.map((d) => ({ ...d, review: null })), c && [c.head, c.base?.resolved, c.blocks, c.observations]])
  const last = readings.get(at)
  if (last?.text !== text) readings.set(at, { text, n: (last?.n ?? 0) + 1 })
  return `${at}@${readings.get(at)!.n}`
}

/** `diff.report` is mutating: it runs on an explicit selection or "Read again" only, and a new one aborts the one in flight. */
export async function loadReport(locator: string, head: string, title?: string, base?: string): Promise<void> {
  if (states.get(locator)?.kind === 'loading') return
  if (flight) {
    flight.ctl.abort()
    states.delete(flight.loc)
  }
  const ctl = new AbortController()
  flight = { loc: locator, ctl }
  set(locator, { kind: 'loading', since: Date.now() })
  const ask = () => post('diff.report', reportInput(locator, head), false, { signal: ctl.signal, headers: { 'X-Anvil-Page': PAGE } })
  let r: Result | null = null
  try {
    r = await ask()
    // an abandoned request that reached the server late can take this one's place, once
    if (!r.ok && r.id === 'superseded') r = await ask()
  } catch {
    // no answer: 'down' below, unless this call was aborted
  }
  if (ctl.signal.aborted) return
  flight = null
  if (!r) return set(locator, { kind: 'down' })
  const o = outcomeOf(r)
  if (o.kind === 'refused') return set(locator, o)
  const label = title ?? locator
  set(locator, { kind: 'ok', head, fx: { id: readingId(`${selOf(locator)}@${head}`, o.report, o.comparison), file: locator, label, report: o.report, comparison: o.comparison, windows: [], live: { locator, base, report: o.id } } })
}

const clones = new Map<string, string>() // owner/repo -> the declared directory that held its commit
const slug = (locator: string) => locator.slice(0, locator.indexOf('#'))
const cache = new Map<string, Window>()

/** The declared repositories, those whose folder is named like the pull request's repository first. */
export const reposFor = (locator: string, repos: string[]): string[] => {
  const named = (r: string) => r.replace(/\/+$/, '').endsWith(`/${slug(locator).split('/')[1]}`)
  return [...repos.filter(named), ...repos.filter((r) => !named(r))]
}

/** One `diff.excerpt` read. The clone directory is not in the report: each declared repository is tried until one holds the commit (a commit id names one content). */
export async function readWindow(fx: Fixture, repos: string[], path: string, side: string, r: { start: number; end: number }, context: number, kind: Kind = 'ctx'): Promise<{ ok: true; w: Window } | { ok: false; text: string }> {
  const t = excerptTarget(side, path, fx.comparison)
  if (!t) return { ok: false, text: 'the report carries no comparison to name the commit' }
  const k = `${fx.id}|${t.ref}|${t.path}|${side}|${r.start}-${r.end}|${context}`
  const hit = cache.get(k)
  if (hit) return { ok: true, w: hit }
  const known = clones.get(slug(fx.live!.locator))
  const order = known ? [known] : reposFor(fx.live!.locator, repos)
  let last = 'no declared project repository'
  for (const repo of order) {
    let res: Result
    try {
      res = await read('diff.excerpt', excerptInput(repo, t.ref, t.path, side, r, context))
    } catch {
      return { ok: false, text: 'the server does not answer' }
    }
    if (res.ok) {
      const w = toWindow(res.data, kind)
      if (!w) return { ok: false, text: 'unexpected excerpt answer' }
      w.path = path // shown under the file's current path, whichever path the side was read at
      clones.set(slug(fx.live!.locator), repo)
      cache.set(k, w)
      return { ok: true, w }
    }
    last = `${res.id}: ${res.message}`
  }
  return { ok: false, text: order.length === 0 ? last : `no declared repository could read it (${last})` }
}
