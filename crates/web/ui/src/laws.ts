// Laws screen logic (ST-174, ST-205): `law.status` read as domains, findings on their lines, results by rule, the verify task state. Rules LW-nn: .ctdd/stories/ST-205/02_specs.md
import { list, num, str, strings, type Obj, type Result } from './api.ts'
import { hallmarkOf, type Hallmark } from './hallmark.ts'
import { linesOf, rulesOf, shown, type Rule } from './lawMode.ts'

export const STATUS = 'law.status'
export const COMPILE = 'law.compile'
export const VERIFY = 'law.verify'

export type Diag = { file: string; line: number; col: number; code: string; kind: string; message: string }
/** `stale` is absent when the engine does not say whether the result still holds (LW-109). */
export type Verdict = { id: string; verdict: string; detail: string; at: number; head: string; stale?: boolean }
export type Domain = { domain: string; law: string; spec: string; diagnostics: Diag[]; locked: boolean; lockedBy: string[]; verdicts: Verdict[] }

/** `law.status` read as domains; short words are made safe to show, the domain name stays as it is for the address (LW-04). */
export const toDomains = (d: Obj): Domain[] =>
  list(d, 'domains').map((o) => {
    const word = (x: Obj, k: string) => shown(str(x, k) ?? '')
    return {
      domain: str(o, 'domain') ?? '',
      law: str(o, 'law') ?? '',
      spec: str(o, 'spec') ?? '',
      diagnostics: list(o, 'diagnostics').map((x) => ({ file: word(x, 'file'), line: num(x, 'line') ?? 0, col: num(x, 'col') ?? 0, code: word(x, 'code'), kind: word(x, 'kind'), message: word(x, 'message') })),
      locked: str(o, 'skeleton_lock') === 'locked',
      lockedBy: strings(o, 'locked_by').map(shown),
      verdicts: list(o, 'verdicts').map((x) => ({ id: word(x, 'id'), verdict: word(x, 'verdict'), detail: word(x, 'detail'), at: num(x, 'at') ?? 0, head: word(x, 'head'), ...(typeof x.stale === 'boolean' ? { stale: x.stale } : {}) })),
    }
  })

/** A finding of the committed `.spec`, not of the law's text. */
const ofSpec = (d: Diag) => d.file.endsWith('.spec')

/** The names the compiler could not resolve; the service gives the same kind to other findings (crates/ctdd/src/resolve.rs, trace.rs). */
export const resolutionTable = (d: Domain): Diag[] => d.diagnostics.filter((x) => x.kind === 'resolve' && !ofSpec(x) && (x.code === 'missing' || x.code === 'ambiguous'))

export type Place = { line: number } | { outside: string }
/** Where a finding sits in the text; never moved to a nearby line (LW-101). */
export const placeOf = (d: Diag, lines: string[]): Place => {
  if (ofSpec(d)) return { outside: `line ${d.line} of ${d.file}` }
  if (d.line === 0) return { outside: 'about the whole file' }
  const text = lines[d.line - 1]
  if (text === undefined) return { outside: `line ${d.line} is not in this text` }
  if (!Number.isInteger(d.col) || d.col < 1 || d.col > [...text].length + 1) return { outside: `column ${d.col} is not in line ${d.line}` }
  return { line: d.line }
}

/** Findings by line, those outside the text, and whether the compiled spec is older than the law (LW-101, LW-114). */
export const findingsOf = (d: Domain, lines: string[]): { on: Map<number, Diag[]>; outside: { d: Diag; why: string }[]; all: Diag[]; oldSpec: boolean } => {
  const all = d.diagnostics.filter((x) => x.code !== 'spec_drift')
  const on = new Map<number, Diag[]>()
  const outside: { d: Diag; why: string }[] = []
  for (const x of all) {
    const p = placeOf(x, lines)
    if ('outside' in p) outside.push({ d: x, why: p.outside })
    else if (on.has(p.line)) on.get(p.line)!.push(x)
    else on.set(p.line, [x])
  }
  return { on, outside, all, oldSpec: all.length < d.diagnostics.length }
}

/** What the page says about the findings of a law just read. */
export const findingsLine = (all: Diag[]): string =>
  !all.length ? 'No finding when this law was read. This is not a test result and not a proof.'
    : `${all.length} finding${all.length === 1 ? '' : 's'} when this law was read.${all.some((d) => d.kind === 'syntax') ? ' The later checks did not run.' : ''}`

/** The UTC day of a result, in seconds. */
export const dayOf = (at: number): string => {
  const d = new Date(at * 1000)
  return at > 0 && !Number.isNaN(d.getTime()) ? d.toISOString().slice(0, 10) : 'date not recorded'
}

/** The mark and the words of a result; `null` is a rule without one (LW-40, LW-41, LW-109). */
export const resultOf = (v: Verdict | null): { mark: Hallmark; words: string } => {
  if (!v) return { mark: hallmarkOf(undefined, 'none'), words: 'No result recorded. This does not mean it holds.' }
  const word = v.verdict.toLowerCase()
  let mark = hallmarkOf(undefined, word)
  if (mark.struck && v.stale !== false) mark = v.stale ? hallmarkOf(undefined, 'stale') : { ...hallmarkOf(undefined, 'none'), word: mark.word }
  const at = `${word}${v.head && ` at ${v.head.slice(0, 7)}`}, ${dayOf(v.at)}.`
  const holds = v.stale === false ? '' : v.stale ? ' Stale: something changed since.' : ' Whether it still holds is not known.'
  return { mark, words: at + holds }
}

/** Results attached by rule id, `why` none can be, and those attached to no rule (LW-41). */
export const bindResults = (rules: Rule[], verdicts: Verdict[]): { of: (id: string) => Verdict | null; why: (id: string) => '' | 'id used twice' | 'several results'; loose: Verdict[] } => {
  const count = (xs: { id: string }[]) => xs.reduce((m, x) => m.set(x.id, (m.get(x.id) ?? 0) + 1), new Map<string, number>())
  const [r, v] = [count(rules), count(verdicts)]
  const why = (id: string) => ((r.get(id) ?? 0) > 1 ? 'id used twice' : (v.get(id) ?? 0) > 1 ? 'several results' : '')
  const of = (id: string) => (r.get(id) === 1 && v.get(id) === 1 ? verdicts.find((x) => x.id === id)! : null)
  return { of, why, loose: verdicts.filter((x) => !of(x.id)) }
}

/** Badge of the rules card on the story and project pages: green only for a result the engine says is current (LW-109). */
export const verdictBadge = (v: Verdict): { label: string; tone: 'ok' | 'bad' | 'warn' } => {
  const h = hallmarkOf(undefined, v.verdict.toLowerCase())
  const age = v.stale === false ? '' : v.stale ? ' · stale' : ' · may be old'
  return { label: v.verdict + age, tone: h.shape === 'broken' || h.word === 'drift' ? 'bad' : h.struck && v.stale === false ? 'ok' : 'warn' }
}

export type Read = { repo: string; domains: Domain[] }
export type Picked = { repo: string; domain: string; id: string } | { say: string }
/** The rule an address names (LW-111): `g` a repository, `sel` `<domain>/<rule id>`, `<domain>/` for the whole file, or a bare rule id. `null`: nothing asked. `unread`: repositories that could not be read. */
export const pickOf = (g: string | undefined, sel: string | undefined, reads: Read[], unread: string[] = []): Picked | null => {
  if (!sel) return null
  const dark = unread.filter((r) => !g || r === g)
  if (dark.length) return { say: `${dark.join(', ')} could not be read, so ${sel} cannot be looked up.` }
  const cut = sel.lastIndexOf('/')
  const domain = sel.slice(0, Math.max(cut, 0))
  const id = sel.slice(cut + 1)
  const hits = reads
    .filter((r) => !g || r.repo === g)
    .flatMap((r) =>
      r.domains
        .filter((d) => (cut < 0 || d.domain === domain) && (!id || rulesOf(linesOf(d.law)).some((x) => x.id === id)))
        .map((d) => ({ repo: r.repo, domain: d.domain, id })),
    )
  if (hits.length === 1) return hits[0]
  if (!hits.length) return { say: `${sel} is not in the laws of this scope.` }
  return { say: `${sel} names ${hits.length} ${id ? 'rules' : 'files'}: ${hits.map((h) => `${h.domain} in ${h.repo}`).join(', ')}. Choose one in the list.` }
}

export const lockLine = (d: Domain): string => (d.locked ? `Skeleton locked${d.lockedBy.length ? ` by ${d.lockedBy.join(', ')}` : ''}` : 'Skeleton free')

export const statusInput = (repo: string): Obj => ({ repo })
export const compileInput = (repo: string): Obj => ({ check: true, repo })
export const verifyInput = (repo: string): Obj => ({ repo })

export type Verify = { s: 'idle' } | { s: 'running' } | { s: 'done'; lines: string[] } | { s: 'failed'; lines: string[] }
export type VerifyAction = { t: 'start' } | { t: 'finish'; ok: boolean; lines: string[] } | { t: 'reset' }
export const verifyReduce = (s: Verify, a: VerifyAction): Verify => {
  if (a.t === 'reset') return { s: 'idle' }
  if (a.t === 'start') return s.s === 'running' ? s : { s: 'running' }
  return s.s === 'running' ? { s: a.ok ? 'done' : 'failed', lines: a.lines } : s
}

/** The lines of a `law.verify` answer; says when nothing was recorded, or when the result is not for a committed state (RG-209-8, -10). */
export const verifyLines = (r: Result): string[] => {
  if (!r.ok) {
    // a lost answer, or a run already in progress, says nothing about the record
    const said = r.id === 'law_verify_failed' ? ['Recorded, but the state of the working copy is not in this answer.'] : r.id === 'unreachable' || r.id === 'law_verify_running' ? [] : ['No verdict was recorded.']
    return [...said, ...r.message.split('\n')]
  }
  const revisions = list(r.data, 'revisions')
  const stale = !revisions.length ? ['No revision was recorded.'] : revisions.every((x) => x.clean === true) ? [] : ['Stale: the working copy had uncommitted changes.']
  return [...strings(r.data, 'verdicts'), ...strings(r.data, 'diagnostics'), ...stale]
}
