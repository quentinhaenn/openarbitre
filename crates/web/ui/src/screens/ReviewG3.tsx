// Review by decision (C.3, G3 Lamp-lit desk). Live pull requests are read through diff.report, diff.excerpt and diff.summary; B's fixtures are the examples (ST-231). Verdicts are sent for live ones only.
import { createContext, useCallback, useContext, useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore, type CSSProperties, type ReactNode } from 'react'
import { createPortal } from 'react-dom'
import { ChevronRight } from 'lucide-react'
import '../g3.css'
import { checksRow, freshWords, linkDecisions, mergeHereOff, mergeRow, rulesRow, short, unsettledLine, type GateRead, type LedgerRow, type Listed } from '../gateReads.ts'
import { byPath, expand, hunks, pick, windowOf, type Excerpt, type Window } from '../excerpt.ts'
import { groupBy, observationWarnings, quoteFolds, quoteWords, rankDecisions, risks, storyWords, unexplainedWarning, usesOf, type Ranked, type Risk } from '../folds.ts'
import { FIXTURES, type Fixture } from '../fixtures/index.ts'
import { hallmarkOf } from '../hallmark.ts'
import { Rune } from '../marks.tsx'
import { buildModel, spelled, visible, type DecView, type EvView, type Model, type ObsView, type StmtView, type UnxView } from '../renderDecision.ts'
import { gate, proofs, step, type Target } from '../proofs.ts'
import { morph, morphTo } from '../morph.ts'
import { mechanicalWords, readWords, REGISTER_HINT, ROLE_HINT, runWords, unexplainedWords } from '../reportWords.ts'
import { blockRequests, excerptRef, live, loadReport, locatorIn, readWindow, selOf } from '../live.ts'
import { countWords, groupPrs, readClosed, writeClosed, type RepoGroup } from '../prGroups.ts'
import { NO_PROJECT } from '../projects.ts'
import { COVERAGE_WORDS, ENVIRONMENTS, RISK_WORDS } from '../prs.ts'
import { reviewRows, type RDecision, type ReviewRow } from '../review.ts'
import { go, hashOf, parseRoute, useRoute, type Route } from '../route.ts'
import { useScope } from '../scope.ts'
import { useMedia } from '../shell.tsx'
import { LOAD_TIMEOUT_MS } from '../loading.ts'
import { problemsOf, snapshotLabel, unread } from '../snapshot.ts'
import { missingLine, sourceTitle } from '../sources.ts'
import { usePrSnapshots, useProjects, useStore } from '../store.tsx'
import { ComputeSummary } from './ComputeSummary.tsx'
import { owedLines, verdictsRowOf, type Reviews } from '../verdicts.ts'
import { GateSection, judgedWords, OwedRows, useGate, useReviews, VerdictWell } from './GateReads.tsx'
import { MergeBox } from './MergeBox.tsx'

const models = new WeakMap<object, Model>()
const modelOf = (f: Fixture) => models.get(f.report) ?? (models.set(f.report, buildModel(f.report, f.comparison)), models.get(f.report)!)
/** The declared repositories, read once by the page: a panel that opens never waits for its own read. */
// `answer` changes with each answer of the list, an identical refusal included
const Repos = createContext<{ repos: string[] | null; refused: string | null; answer: unknown }>({ repos: null, refused: null, answer: null })
const DRAWER = '(max-width: 1279px)' // below the source column of g3.css
const useLive = () => useSyncExternalStore(live.subscribe, live.snapshot)
const useProofs = () => useSyncExternalStore(proofs.subscribe, proofs.snapshot)
// ponytail: module-level state assumes one reader at a time; move into a ref/store if two readers can mount
let opener: HTMLElement | null = null // where focus returns when the Inspect panel closes
let stepDir = 0 // direction of the last step in the reader: the next proof slides in from that side
const inspect = (fx: string, dec: string, key: string, from?: HTMLElement) => {
  const open = () => proofs.inspect({ fx, dec, key })
  opener = from ?? (document.activeElement as HTMLElement | null)
  stepDir = 0
  if (proofs.target()) open()
  else morph(open)
}
/** Closes the reader; focus goes back to what opened it. */
const closeInspect = () => {
  const o = opener
  const t = proofs.target()
  opener = null
  const free = () => !document.activeElement || document.activeElement === document.body // a key pressed during the transition keeps its focus
  // the opener may be gone (Next source turns into "Every source opened"): fall back to the row shown, then to its decision
  const back = () => (o?.isConnected ? o : t && (document.querySelector<HTMLElement>(`.evb[data-key="${CSS.escape(t.key)}"]`) ?? document.getElementById(`dec-${t.dec}`) ?? document.querySelector<HTMLElement>(`[data-observation="${CSS.escape(t.dec)}"] > summary`) ?? document.querySelector<HTMLElement>('[data-fold=observations] > summary')))
  // another source may be opened before the transition starts: it stays
  morph(() => { if (proofs.target() === t) proofs.inspect(null) }, () => { const b = back(); if (b && !proofs.target() && free()) (b.focus({ preventScroll: true }), b.scrollIntoView({ block: 'nearest' })) })
}
/** The reading column follows the proof shown beside it: a row out of view comes to the middle, a visible one stays put. */
const scrollNear = (el: HTMLElement | null) => {
  const box = el?.closest('.fr')?.getBoundingClientRect()
  const r = el?.getBoundingClientRect()
  if (el && r && (r.top < Math.max(box?.top ?? 0, 0) + 64 || r.bottom > Math.min(box?.bottom ?? innerHeight, innerHeight) - 64)) el.scrollIntoView({ block: 'center' })
}
const plural = (n: number, w: string) => `${n} ${w}${n === 1 ? '' : 's'}`
const SIGN = { add: '+', del: '−', ctx: ' ' }
const scrolls = new Map<string, number[]>() // the place left on each summary: [.fr, main]
const scrollers = () => [document.querySelector('[data-g3] .fr'), document.querySelector('main')]
const positions = () => scrollers().map((x) => x?.scrollTop ?? 0)
/** From the summary one history entry is added; from a decision it is replaced, so Back returns in one step (AC-6). */
function toDecision(r: Route, id: string, fx: Fixture, shown: string | null) {
  if (shown === id) return
  if (shown === null) {
    scrolls.set(fx.id, positions())
    location.hash = hashOf({ ...r, g: id })
    history.replaceState({ g3: true }, '')
  } else {
    history.replaceState(history.state, '', hashOf({ ...r, g: id }))
    dispatchEvent(new HashChangeEvent('hashchange'))
  }
}
let leaving = false // a Back asked and not answered yet
function toSummary(r: Route) {
  if (history.state?.g3) {
    if (leaving) return
    leaving = true
    addEventListener('popstate', () => (leaving = false), { once: true })
    return history.back()
  }
  history.replaceState(null, '', hashOf({ ...r, g: undefined }))
  dispatchEvent(new HashChangeEvent('hashchange'))
}
/** Opens what holds a row (`path`, outermost first), then scrolls to it and gives it the focus. */
function reveal(path: string[], tries = 30): void {
  const el = document.querySelector<HTMLElement>(`[data-g3] ${path[0]}`)
  if (!el) return void (tries && requestAnimationFrame(() => reveal(path, tries - 1)))
  for (let d = el.parentElement?.closest('details'); d; d = d.parentElement?.closest('details')) d.open = true
  if (path.length > 1) return ((el as HTMLDetailsElement).open = true, reveal(path.slice(1)))
  if (el instanceof HTMLDetailsElement && el.dataset.fold) el.open = true
  const to = el instanceof HTMLDetailsElement ? el.querySelector('summary')! : el
  requestAnimationFrame(() => (to.focus({ preventScroll: true }), to.scrollIntoView({ block: 'center' })))
}
const openFolds = new Set<string>() // the folds left open, so that a restored position means the same thing

const St = ({ rune, tone, children }: { rune: string; tone?: string; children: ReactNode }) => <span className={`st ${tone ?? ''}`}><Rune id={rune} />{children}</span>
const LSTATE = { unknown: ['perthro', 'calm'], need: ['naudiz', 'need'], info: ['struck-block', 'calm'] } as const
/** What a live page knows of the decision summary. */
type Judge = { gate: GateRead; byId: Map<string, RDecision>; rest: RDecision[]; listed: Listed; rv: Reviews | null; again: () => void }
/** The pilot's state on a report decision, as the engine serves it; `null` while unknown. */
const judgedOf = (judge: Judge, id: string) => (judge.rv?.kind === 'read' ? (judge.rv.decisions?.find((x) => x.id === id) ?? null) : null)

/** The whole quote of a statement's source, when it says more than the statement. */
const Quote = ({ q }: { q: StmtView['quote'] }) => q ? <><blockquote>{q.text}</blockquote><span className="by">{q.from}</span></> : null

function Stmt({ s, label }: { s: StmtView; label?: string }) {
  return (
    <div className={`stmt ${s.register}`} data-register={s.register}>
      <span className="reg" title={REGISTER_HINT[s.register]}><Rune id={s.rune} />{label ?? s.word}</span>
      <p className="t">{s.text}</p>
      <Quote q={s.quote} />
      {s.by && <span className="by">{s.by}</span>}
    </div>
  )
}

function Seal({ kind, result, words }: { kind?: string; result: string; words: string }) {
  const h = hallmarkOf(kind, result)
  return <span className={`seal ${h.shape}`} data-hallmark={h.shape}><span className="stamp"><Rune id={h.shape} /></span><span>{words}</span></span>
}

/** The text of one source; `at` is the proof it counts for, once shown or failed. */
function Code({ fx, ev, range, ctx = 2, at }: { fx: Fixture; ev: { side: string; path: string }; range: { start: number; end: number }; ctx?: number; at?: Target }) {
  const { repos, refused, answer } = useContext(Repos)
  const { reload } = useStore()
  const [x, setX] = useState<Excerpt | null>(() => pick(fx.windows, ev.side, ev.path, range, ctx))
  const [err, setErr] = useState<string | null>(null)
  const [retried, setRetried] = useState<unknown>(undefined) // the refusal Retry was pressed on
  const listRefused = !repos && refused !== null && answer !== retried
  const ref = excerptRef(ev.side, fx.comparison)
  const key = repos?.join('|')
  useEffect(() => setErr(null), [key]) // another list may hold the commit the last one did not
  useEffect(() => {
    if (x || !fx.live || err) return
    if (listRefused) return setErr(`the declared repositories could not be read (${refused})`)
    if (!ref) return setErr('the report carries no comparison to name the commit')
    let off = false
    const late = setTimeout(() => setErr(`no answer after ${LOAD_TIMEOUT_MS / 1000} s`), LOAD_TIMEOUT_MS)
    if (repos) void readWindow(fx, repos, ev.path, ev.side, range, 12).then((r) => {
      if (off) return
      if (!r.ok) return setErr(r.text)
      if (!fx.windows.includes(r.w)) fx.windows.push(r.w)
      const got = pick(fx.windows, ev.side, ev.path, range, ctx)
      got ? setX(got) : setErr('the excerpt does not cover the cited lines')
    })
    return () => { off = true; clearTimeout(late) }
  }, [x, err, ref, key, listRefused]) // eslint-disable-line react-hooks/exhaustive-deps
  const failed = x ? null : fx.live ? err : 'its text is not in the fixture'
  useEffect(() => { if (at) x ? proofs.mark(at) : failed && proofs.fail(at, failed) }, [!x, failed]) // eslint-disable-line react-hooks/exhaustive-deps
  const retry = (from: HTMLElement) => {
    from.closest<HTMLElement>('[tabindex="-1"]')?.focus({ preventScroll: true }) // the button goes away with the failure
    if (!repos && refused) (setRetried(answer), reload()) // the list of repositories is what failed: ask for it again
    setErr(null)
  }
  if (!x) {
    if (!fx.live) return <p className="hintl">The text of this excerpt is not in the fixture (lines {range.start}–{range.end} of {visible(ev.path)}, {ev.side} side). </p>
    if (!err) return <p className="hintl" role="status">Reading lines {range.start}–{range.end} of {visible(ev.path)} through diff.excerpt…</p>
    return (
      <div className="unreadable" role="status">
        <p><Rune id="perthro" /><b>Source unreadable</b></p>
        <p className="hintl">The text of lines {range.start}–{range.end} of {visible(ev.path)} ({ev.side} side) could not be read: {err}.</p>
        <button type="button" className="btn" onClick={(e) => retry(e.currentTarget)}>Retry</button>
      </div>
    )
  }
  const w = windowOf(fx.windows, x)
  return (
    <div className="code" role="group" aria-label={sourceTitle(x)}>
      <div className="head"><span>{sourceTitle(x)}</span><span>{fx.live ? `read through diff.excerpt at ${short(ref ?? '')}` : 'fixture text'}</span></div>
      <button className="more" disabled={!x.canUp} onClick={() => setX(expand(x, w, 'up'))}>↑ 5 more lines</button>
      {x.rows.map((r) => <div key={r.n} className={`ln ${r.kind}${r.hit ? ' hit' : ''}`} style={r.hit ? { '--i': r.n - x.range.start } as CSSProperties : undefined}><span className="n">{r.n}</span><span className="sg">{SIGN[r.kind]}</span><span className="tx">{spelled(r.text)}</span></div>)}
      <button className="more" disabled={!x.canDown} onClick={() => setX(expand(x, w, 'down'))}>↓ 5 more lines</button>
    </div>
  )
}

/** One mark per source of a decision: hollow, then struck once opened; a click opens it. Rows stay the keyboard path. */
function Pips({ fx, d }: { fx: Fixture; d: DecView }) {
  useProofs()
  const cur = proofs.target()
  return (
    <span className="pips">
      {d.evidence.map((e) => {
        const here = cur?.fx === fx.id && cur.dec === d.id && cur.key === e.key
        const seen = proofs.count(fx.id, d.id, [e]) === 1
        const name = `${sourceTitle(e)}. ${e.roleWord}: ${e.claim}`
        return <button key={e.key} type="button" tabIndex={-1} className={`pip ${e.role}${seen ? ' seen' : ''}${here ? ' here' : ''}`} title={`${name}${seen ? ' (opened)' : proofs.unread(fx.id, d.id, [e]) ? ' (could not be read)' : ''}`} aria-label={name} onClick={(ev) => inspect(fx.id, d.id, e.key, ev.currentTarget)} />
      })}
    </span>
  )
}

/** The first source not opened yet, from decision `from` on, then wrapping around. */
function nextSource(fx: Fixture, ds: DecView[], from: number): { d: DecView; e: EvView } | null {
  for (let i = 0; i < ds.length; i++) {
    const d = ds[(from + i) % ds.length]
    const e = d.evidence.find((x) => proofs.count(fx.id, d.id, [x]) === 0 && proofs.unread(fx.id, d.id, [x]) === 0) // a failed one waits for its Retry
    if (e) return { d, e }
  }
  return null
}
/** Opens the next unread source, on the page of its decision. */
function openNext(fx: Fixture, ds: DecView[], from: number, r: Route, shown: string | null, by?: HTMLElement) {
  const n = nextSource(fx, ds, from)
  if (!n) return
  const there = n.d.id === shown
  if (!there) toDecision(r, n.d.id, fx, shown)
  // a row not drawn yet cannot take the focus back: a detached node makes closeInspect look for it
  inspect(fx.id, n.d.id, n.e.key, by ?? (there ? document.querySelector<HTMLElement>(`.evb[data-key="${CSS.escape(n.e.key)}"]`) ?? undefined : document.createElement('i')))
}

/** The one next step, always in the same place: the first decision, then the next unread source, until none is left. */
function NextStep({ fx, ds, shown }: { fx: Fixture; ds: DecView[]; shown: string | null }) {
  useProofs()
  const r = useRoute()
  if (shown === null) return ds.length ? <a className="next" href={hashOf({ ...r, g: ds[0].id })} onClick={(e) => (e.preventDefault(), toDecision(r, ds[0].id, fx, null))}><span className="nl">Start with decision 1</span><kbd aria-label="key j">j</kbd></a> : null
  const from = Math.max(0, ds.findIndex((d) => d.id === shown))
  const n = nextSource(fx, ds, from)
  if (!ds.some((d) => d.evidence.length)) return null
  const unread = ds.reduce((s, d) => s + proofs.unread(fx.id, d.id, d.evidence), 0)
  return n
    ? <button type="button" className="next" title={sourceTitle(n.e)} onClick={(ev) => openNext(fx, ds, from, r, shown, n.d.id === shown ? ev.currentTarget : undefined)}><span className="nl">Next source</span><span className="nc">Decision {n.d.index} · {n.e.claim}</span><kbd aria-label="key o">o</kbd></button>
    : unread ? <span className="next"><Rune id="perthro" />{plural(unread, 'source')} could not be read</span> : <span className="next done"><Rune id="dagaz" />Every source opened</span>
}

/** One source row: the whole row opens it in the reader, the one place its text is shown. */
function Evidence({ fx, e, id, next }: { fx: Fixture; e: EvView; id: string; next?: boolean }) {
  useProofs()
  const cur = proofs.target()
  const here = cur?.fx === fx.id && cur.dec === id && cur.key === e.key
  const seen = proofs.count(fx.id, id, [e]) === 1
  return (
    <li className={`ev ${e.role}${here ? ' here' : ''}${seen ? ' seen' : ''}`} ref={here ? scrollNear : undefined}>
      <button className="evb" data-key={e.key} aria-pressed={here} aria-controls="ins" onClick={(ev) => (here ? closeInspect() : inspect(fx.id, id, e.key, ev.currentTarget))}>
        <span className="role" title={ROLE_HINT[e.role]}>{e.role === 'contradicts' && <Rune id="cross" />}{e.roleWord}</span>
        <span className="claim">{e.claim}</span>
        <span className="where mono">{sourceTitle(e)}</span>
        <span className="state">{proofs.unread(fx.id, id, [e]) ? 'not readable' : here ? 'shown' : seen ? <><Rune id="dagaz" />opened</> : <>open{next && <kbd title="Key o opens the next unopened source">o</kbd>}</>}</span>
      </button>
    </li>
  )
}

function Verdicts({ fx, d, m, judge }: { fx: Fixture; d: DecView; m: Model; judge: Judge }) {
  useProofs()
  const open = proofs.count(fx.id, d.id, d.evidence)
  const g = gate(open, d.evidence.length)
  if (fx.live) {
    const unreadable = d.evidence.filter((e) => proofs.cause({ fx: fx.id, dec: d.id, key: e.key }) !== null)
    return <VerdictWell key={d.id} id={d.id} judged={judgedOf(judge, d.id)} reviews={judge.rv} locator={fx.live.locator} head={m.head} listed={judge.listed} open={open} total={d.evidence.length} unreadable={unreadable} name={`decision ${d.index}`} again={judge.again} />
  }
  return (
    <section className="verdict" aria-label={`Verdict on decision ${d.index}`}>
      <h3 className="runhead">Verdict</h3>
      <p className={`gate${g.opened ? ' ok' : ''}`} role="status">{g.text}</p>
      {m.verdicts.map((v) => {
        const wait = open < d.evidence.length && v.id === 'accept'
        return (
          <div key={v.id} className="vcons">
            <button type="button" disabled title={v.reason} className={`btn${v.id === 'accept' ? ' primary' : ''}`}>{v.label}</button>
            <span className="t-meta">{v.consequence}{wait ? ' Waits for the evidence.' : ''}</span>
          </div>
        )
      })}
      <p className="hintl">{d.reviewWords} Read-only fixture: verdicts are disabled.</p>
    </section>
  )
}

function GuarRow({ fx, d, g, i }: { fx: Fixture; d: DecView; g: DecView['guarantees'][number]; i: number }) {
  useProofs()
  const cur = proofs.target()
  const here = cur?.fx === fx.id && cur.dec === d.id && cur.key === `g${i}`
  return (
    <li className={here ? 'here' : ''} ref={here ? scrollNear : undefined}>
      <Seal kind={g.kind} result={g.result} words={g.words} />
      <button className="btn quiet insb" aria-label={`Inspect: ${g.words}`} aria-pressed={here} onClick={(ev) => (here ? closeInspect() : inspect(fx.id, d.id, `g${i}`, ev.currentTarget))}>{here ? 'shown' : 'open'}</button>
    </li>
  )
}

/** A margin note: what the line is (reason, risk…) and its register, beside the text. */
function Arg({ role, s }: { role: string; s: StmtView }) {
  return (
    <div className={`arg stmt ${s.register}`} data-register={s.register}>
      <dt>{role}<span className="reg" title={REGISTER_HINT[s.register]}><Rune id={s.rune} />{s.word}</span></dt>
      <dd><p className="t">{s.text}</p><Quote q={s.quote} />{s.by && <span className="by">{s.by}</span>}</dd>
    </div>
  )
}

function Side({ label, s, side }: { label: string; s: StmtView; side: 'before' | 'after' }) {
  return (
    <div className={`side ${side}`} data-register={s.register}>
      <div className="lbl">{label}<span className="reg" title={REGISTER_HINT[s.register]}><Rune id={s.rune} />{s.word}</span></div>
      <p className="t">{s.text}</p><Quote q={s.quote} />
    </div>
  )
}

function Decision({ fx, d, m, judge }: { fx: Fixture; d: DecView; m: Model; judge: Judge }) {
  useProofs()
  const opened = proofs.count(fx.id, d.id, d.evidence)
  const next = d.evidence.find((e) => proofs.count(fx.id, d.id, [e]) === 0 && proofs.unread(fx.id, d.id, [e]) === 0)?.key
  // the model words an unknown reason as a statement: the report says which it is
  const reason = fx.report.decisions?.find((x) => x.id === d.id)?.rationale === 'unknown' ? null : d.rationale
  const missing = missingLine({ before: d.before, after: d.after, reason })
  const covered = coverage(judge, d.id)
  const uncited = loose(m, d)
  return (
    <article id={`dec-${d.id}`} tabIndex={-1} aria-labelledby={`dec-${d.id}-h`}>
      <h2 className="decision-title" id={`dec-${d.id}-h`}>
        <span className="runhead">Decision {d.index} of {d.of}</span>
        <span className="category">{riskWords(judge, d)} · {d.category}</span>
      </h2>
      {(d.before || d.after) && (
        <div className="ba">
          {d.before && <Side label="Before" side="before" s={d.before} />}
          {d.after && <Side label={d.before ? 'After' : 'What changes'} side="after" s={d.after} />}
        </div>
      )}
      {missing && <p className="hintl missing">{missing}</p>}
      <dl className="argue">
        {reason && <Arg role="Reason" s={reason} />}
        {d.risks.map((r) => <Arg key={r.text} role="Risk" s={r} />)}
        {d.questions.length > 0 && (
          <div className="arg stmt unknown questions" data-register="unknown">
            <dt>{d.questions.length === 1 ? 'Open question' : 'Open questions'}<span className="reg" title={REGISTER_HINT.unknown}><Rune id="perthro" />unknown</span></dt>
            <dd><ol>{d.questions.map((q, i) => <li key={i}>{q.text}</li>)}</ol></dd>
          </div>
        )}
      </dl>
      <Consequences fx={fx} d={d} m={m} />
      <section className="evd" aria-label={`Sources of decision ${d.index}`}>
        <div className="eh">
          <h3 className="runhead">Sources</h3>
          <span className="t-fine">{plural(d.counts.excerpts, 'excerpt')} · {plural(d.counts.checks, 'check')}</span>
          {d.evidence.length > 0 && <span className={`t-fine ml${opened === d.evidence.length && !proofs.unread(fx.id, d.id, d.evidence) ? ' all' : ''}`}><Pips fx={fx} d={d} />{opened} of {d.evidence.length} opened by you</span>}
        </div>
        {d.evidence.length ? <ol className="evl">{d.evidence.map((e) => <Evidence key={e.key} fx={fx} e={e} id={d.id} next={e.key === next} />)}</ol> : <p className="t-meta">No evidence attached to this decision.</p>}
        {d.guarantees.length > 0 && <ul className="guars">{d.guarantees.map((g, i) => <GuarRow key={g.words} fx={fx} d={d} g={g} i={i} />)}</ul>}
      </section>
      <Verdicts fx={fx} d={d} m={m} judge={judge} />
      <p className="hintl">{covered ? `${COVERAGE_WORDS[covered]}.` : 'Whether a rule covers it is not known.'}{uncited > 0 && ` ${plural(uncited, 'changed line')} of its files ${uncited === 1 ? 'is' : 'are'} in no decision.`}</p>
    </article>
  )
}

function Unexplained({ fx, u }: { fx: Fixture; u: UnxView }) {
  const sides = (s: string) => u.lines.filter((l) => l.side === s).map((l) => l.line)
  const side = sides('new').length ? 'new' : 'old'
  const ls = sides(side)
  return (
    <div className="unx" tabIndex={-1}>
      <p className="claim">{u.path ? visible(u.path) : 'path not in the comparison'} · <span className="mono">{u.state === 'partial' ? 'uncited lines' : 'lines'} {u.lines.map((l) => `${l.side} ${l.line}`).join(', ') || '—'}</span></p>
      {u.path && ls.length > 0 && <Code fx={fx} ev={{ side, path: u.path }} range={{ start: Math.min(...ls), end: Math.max(...ls) }} />}
    </div>
  )
}

/** One observation of an analyzer: its sources under one closed row. */
function Observation({ fx, u }: { fx: Fixture; u: ObsView }) {
  return u.evidence.length > 0
    ? <Lazy id={`${fx.id} observation:${u.id}`} data-observation={u.id} className="fold sub" summary={<><span title={REGISTER_HINT.fact}><St rune="struck-block">observed</St></span><span>{u.text}</span><span className="t-fine">{plural(u.evidence.length, 'source')}</span>{u.evidence.some((e) => e.role === 'contradicts') && <span className="xw"><Rune id="cross" />contradicts</span>}</>}>
        {() => <ol className="evl">{u.evidence.map((e) => <Evidence key={e.key} fx={fx} e={e} id={u.id} />)}</ol>}
      </Lazy>
    : <div data-observation={u.id} tabIndex={-1} className="unad"><Stmt s={{ register: 'fact', word: 'observed', rune: 'struck-block', text: u.text, quals: [] }} /></div>
}

/** What the analyzers observed about a decision; the first three, then the rest folded. */
function Consequences({ fx, d, m }: { fx: Fixture; d: DecView; m: Model }) {
  const ids = fx.report.decisions?.find((x) => x.id === d.id)?.observations ?? []
  const own = ids.flatMap((id) => m.observations.find((o) => o.id === id) ?? []).sort((a, b) => b.evidence.length - a.evidence.length)
  if (!own.length) return <p className="hintl missing">The report cites no observation for this decision.</p>
  return (
    <section className="csq" aria-label={`Consequences of decision ${d.index}`}>
      <h3 className="runhead">Consequences</h3>
      {own.slice(0, 3).map((u) => <Observation key={u.id} fx={fx} u={u} />)}
      {own.length > 3 && <Lazy id={`${fx.id} more:${d.id}`} className="fold sub" summary={<span>{own.length - 3} more observations</span>}>{() => own.slice(3).map((u) => <Observation key={u.id} fx={fx} u={u} />)}</Lazy>}
    </section>
  )
}

/** The changed lines of the files of a decision that no decision cites. */
const loose = (m: Model, d: DecView) => m.unexplained.filter((u) => d.evidence.some((e) => e.path === u.path)).reduce((n, u) => n + u.lines.length, 0)

/** The risk of the matched summary decision, else what the report itself marks. */
const riskWords = (judge: Judge, d: DecView) => {
  const item = judge.byId.get(d.id)
  return item ? RISK_WORDS[item.risk] : `${RISK_WORDS.unknown} · marked ${d.importance} in the report`
}

/** The coverage of a decision, `null` when nothing says it. */
function coverage(judge: Judge, id: string): string | null {
  if (judge.gate.kind === 'read' && judge.gate.rules?.length === 0) return 'uncovered'
  const c = judge.byId.get(id)?.coverage
  return c === undefined || c === 'unknown' ? null : c
}

/** A closed section: what it holds is built only while it is open. `id` keeps it open when the page comes back. */
function Lazy({ id, summary, children, className = 'fold', ...rest }: { id: string; summary: ReactNode; children: () => ReactNode; className?: string; 'data-fold'?: string; 'data-observation'?: string; 'data-file'?: string }) {
  const [open, setOpen] = useState(openFolds.has(id))
  const toggled = (on: boolean) => { openFolds[on ? 'add' : 'delete'](id); setOpen(on) }
  return (
    <details className={className} {...rest} open={open} onToggle={(e) => { if (e.target === e.currentTarget) toggled(e.currentTarget.open) }}>
      <summary>{summary}</summary>
      {open && children()}
    </details>
  )
}
const Head = ({ as: Tag = 'h2', title, words, warn }: { as?: 'h2' | 'h3' | 'h4'; title: string; words: string; warn?: string | null }) => <><Tag className="runhead">{title}</Tag><span className="t-fine">{words}</span>{warn && <span className="warn" data-warn><Rune id="naudiz" />{warn}</span>}</>

/** The quotes of `items`, under the headings of their roles. */
function Passages({ m, items }: { m: Model; items: { id: string }[] }) {
  const ids = new Set(items.map((x) => x.id))
  return m.declared.map((g) => {
    const xs = g.items.filter((x) => ids.has(x.id))
    return xs.length > 0 && <div key={g.role} className="declared"><h3 className="runhead">{g.title}</h3>
      {xs.map((x) => <div key={x.id} className="unad stmt"><p className="t">{x.text}</p><span className="by">{x.from}</span></div>)}</div>
  })
}

/** `only` limits the depth to the files of one decision (AC-5); `scope` keeps its folds apart. */
function Quotes({ fx, m, only }: { fx: Fixture; m: Model; only?: { files: Set<string>; scope: string } }) {
  const q = quoteFolds(only ? fx.report.declared?.filter((x) => x.source === 'comment' && only.files.has(x.path ?? '')) : fx.report.declared, fx.comparison)
  const id = `${fx.id} ${only?.scope ?? ''}`
  const group = (key: string, title: string, items: { id: string }[]) => <Lazy key={key} id={`${id} ${key}`} className="fold sub" summary={<Head as="h4" title={title} words={plural(items.length, 'passage')} />}>{() => <Passages m={m} items={items} />}</Lazy>
  return (
    <>
      {q.changed.length + q.unchanged.length > 0 && (
        <Lazy id={`${id} stories`} data-fold="stories" summary={<Head as="h3" title="Stories and specifications" words={storyWords(q)} />}>{() => <>
          {q.changed.length > 0 && <><h3 className="runhead">Changed here</h3><Passages m={m} items={q.changed} /></>}
          {q.compared && q.unchanged.length > 0 && <h3 className="runhead">Not changed here</h3>}
          {q.unchanged.map((g) => group(`story:${g.story}`, visible(g.story), g.items))}
        </>}</Lazy>
      )}
      {q.commits.length + q.comments.length + q.other.length > 0 && (
        <Lazy id={`${id} quotes`} data-fold="quotes" summary={<Head as="h3" title={only ? 'Code comments' : 'Commit messages and comments'} words={quoteWords(q)} />}>{() => <>
          {q.commits.length > 0 && group('commits', 'Commit messages', q.commits)}
          {q.comments.map((g) => group(`comment:${g.path}`, visible(g.path), g.items))}
          <Passages m={m} items={q.other} />
        </>}</Lazy>
      )}
    </>
  )
}

function Observations({ fx, m }: { fx: Fixture; m: Model }) {
  const warn = observationWarnings(m.unaddressed.map((u) => u.id), fx.comparison).join(' · ')
  return (
    <Lazy id={`${fx.id} observations`} data-fold="observations" summary={<Head title="Unaddressed observations" words={`${m.unaddressed.length} seen by an analyzer, cited by no decision`} warn={warn} />}>
      {() => m.unaddressed.map((u) => <Observation key={u.id} fx={fx} u={u} />)}
    </Lazy>
  )
}

/** One closed fold per file; the code of a file is read when it opens. */
function Unexplaineds({ fx, m, only }: { fx: Fixture; m: Model; only?: { files: Set<string>; scope: string } }) {
  const us = only ? m.unexplained.filter((u) => only.files.has(u.path ?? '')) : m.unexplained
  if (!us.length) return only ? null : <h2 className="dh"><span className="runhead">Unexplained changes</span><span className="dt">{unexplainedWords(0, m.accounting)}</span></h2>
  const id = `${fx.id} ${only?.scope ?? ''}`
  const lines = us.reduce((n, u) => n + u.lines.length, 0)
  return (
    <Lazy id={`${id} unexplained`} data-fold="unexplained" summary={<Head title="Unexplained changes" words={only ? plural(us.length, 'block') : unexplainedWords(us.length, m.accounting)} warn={only ? `${plural(lines, 'line')} no decision explains` : unexplainedWarning(m.accounting)} />}>{() => <>
      {groupBy(us, (u) => u.path ?? '').map(([path, in_]) => (
        <Lazy key={path} id={`${id} file:${path}`} data-file={path} className="fold sub" summary={<><span className="mono">{path ? visible(path) : 'path not in the comparison'}</span><span className="t-fine">{plural(in_.length, 'block')}</span></>}>
          {() => in_.map((u) => <Unexplained key={u.key} fx={fx} u={u} />)}
        </Lazy>
      ))}
      <p className="hintl">{fx.live ? 'Asking about these lines or for a correction is not available yet.' : 'Ask about these lines, ask for a correction and examine: not served by the fixture.'}</p>
    </>}</Lazy>
  )
}

function Mechanical({ m }: { m: Model }) {
  const a = m.accounting!
  const none = a.lines.mechanical === 0 && a.blocks.mechanical === 0
  return (
    <details className="fold">
      <summary><span className="runhead">Mechanical changes</span><span className="t-fine">{mechanicalWords(a)}</span></summary>
      <p className="hintl">{none
        ? 'This report classifies no change as mechanical: nothing is folded away here.'
        : 'The report counts these lines as mechanical. Their text is unavailable: only the changed ranges of the blocks are read, under File changes.'}</p>
    </details>
  )
}

const DIFF_CAP = 60
type Diff = { wins: Window[]; asked: number; total: number; failed: string | null } | 'loading'

function FullDiff({ fx, only }: { fx: Fixture; only?: { files: Set<string>; scope: string } }) {
  const { repos } = useContext(Repos)
  const id = `${fx.id} ${only?.scope ?? ''} diff`
  const [open, setOpen] = useState(openFolds.has(id))
  const [expanded, setExpanded] = useState<string | null>(null)
  const [diff, setDiff] = useState<Diff | null>(null)
  const loadDiff = async () => {
    if (!repos) return
    const all = (fx.comparison ? blockRequests(fx.comparison, Infinity) : []).filter((q) => !only || only.files.has(q.path))
    const asked = all.slice(0, DIFF_CAP)
    setDiff('loading')
    const rs = await Promise.all(asked.map((q) => readWindow(fx, repos, q.path, q.side, q, 0, q.side === 'old' ? 'del' : 'add')))
    const bad = rs.find((r) => !r.ok)
    setDiff({ wins: rs.flatMap((r) => (r.ok ? [r.w] : [])), asked: asked.length, total: all.length, failed: bad && !bad.ok ? bad.text : null })
  }
  const wins = fx.live ? (diff && diff !== 'loading' ? diff.wins : []) : fx.windows
  const files = byPath(wins).filter((f) => !only || only.files.has(f.path))
  const line = (n: number, text: string, kind: keyof typeof SIGN) => (
    <div key={kind + n} className={`ln ${kind}`}><span className="n">{n}</span><span className="sg">{SIGN[kind]}</span><span className="tx">{spelled(text)}</span></div>
  )
  return (
    <details className="fold file-diff" data-fold="diff" open={open} onToggle={(e) => { if (e.target !== e.currentTarget) return; const on = e.currentTarget.open; openFolds[on ? 'add' : 'delete'](id); setOpen(on); if (fx.live && on && !diff) void loadDiff() }}>
      <summary><span className="runhead">File changes</span><span className="t-fine">{fx.live ? (diff === 'loading' ? 'reading through diff.excerpt…' : diff ? `${files.length} files · the changed ranges of ${diff.wins.length} of ${diff.total} block sides` : 'read when opened') : files.length ? `${files.length} files · excerpts only` : 'No excerpts available'}</span></summary>
      {fx.live && !fx.comparison && <p className="hintl">The report carries no comparison, so no changed range is known to read.</p>}
      {fx.live && diff && diff !== 'loading' && <p className="hintl">Only the changed ranges of the comparison&apos;s blocks, no context{diff.total > diff.asked ? `; the first ${diff.asked} of ${diff.total} are read` : ''}{diff.failed ? `. Some could not be read: ${diff.failed}` : ''}.</p>}
      {open && files.map(({ path, windows }, i) => {
        const groups = hunks(path, windows, fx.comparison?.blocks ?? [])
        const rows = groups.flat()
        const added = rows.filter(r => r.kind === 'add').length
        const removed = rows.filter(r => r.kind === 'del').length
        const full = expanded === path
        const excerpts = (full || !groups.length) && windows.map(w => (
          <div key={`${w.side}${w.start}`} className="code">
            <div className="head"><span>{w.side === 'old' ? 'before' : 'after'} · l.{w.start}–{w.end}</span></div>
            {w.lines.map(row => line(...row))}
          </div>
        ))
        return (
          <details className="fdiff" name="file-changes" key={path} open={i === 0}
            onToggle={({ currentTarget: file }) => {
              if (file.open && file.firstElementChild === document.activeElement) file.firstElementChild?.scrollIntoView({ block: 'start' })
            }}>
            <summary>
              <span className="mono">{visible(path)}</span>
              {groups.length ? <><span className="add">+{added}</span><span className="del">−{removed}</span></> : <span className="t-fine">Context only</span>}
            </summary>
            {!full && groups.map((group, j) => (
              <div className="code" key={j}>
                {group.map(r => line(r.n, r.text, r.kind))}
              </div>
            ))}
            {!groups.length ? excerpts : windows.some(w => w.lines.some(l => l[2] === 'ctx')) && (
              <details className="windows" open={full} onToggle={e => {
                if (e.currentTarget.open) setExpanded(path)
                else setExpanded(current => current === path ? null : current)
              }}>
                <summary>Original excerpts with context</summary>
                {full && excerpts}
              </details>
            )}
          </details>
        )
      })}
    </details>
  )
}

/** True once `ref` has scrolled above the top of its scroller. */
function useGone(ref: { current: HTMLElement | null }, key: string): boolean {
  const [gone, setGone] = useState(false)
  useEffect(() => {
    const el = ref.current
    if (!el) return
    const io = new IntersectionObserver((es) => { const e = es.at(-1)!; setGone(!e.isIntersecting && e.boundingClientRect.top < 0) }) // one delivery can hold several crossings
    io.observe(el)
    return () => io.disconnect()
  }, [key])
  return gone
}

/** Checks, merge and review: one row each; the unknown ones share one line, their reasons one fold away. */
function Ledger({ rows, live }: { rows: LedgerRow[]; live: boolean }) {
  const unknown = rows.filter((l) => l.state === 'unknown')
  return (
    <div className="ledger" aria-label={live ? 'Checks, rules, verdicts and merge' : 'Checks, merge and review'}>
      {rows.filter((l) => l.state !== 'unknown').map((l) => { const [r, t] = LSTATE[l.state]; return <p key={l.label} className="lrow"><span className="lb">{l.label}</span><St rune={r} tone={t}>{l.word ?? l.state}</St><span className="dt">{l.text}</span></p> })}
      {unknown.length > 0 && (
        <details className="lrow">
          <summary><St rune="perthro" tone="calm">unknown</St><span>{unknown.map((l) => l.label).join(', ')}: {live ? 'not established' : 'not in this report'}</span></summary>
          <ul>{unknown.map((l) => <li key={l.label}><span className="lb">{l.label}</span> {l.text}</li>)}</ul>
        </details>
      )}
    </div>
  )
}

/** The pull request's decisions, ranked, with what the gate says of them: one numbering for the whole page. */
function useRanked(fx: Fixture | undefined, listed: Listed) {
  const base = fx ? modelOf(fx) : null
  const { gate: summary, again } = useGate(fx?.live, base?.head ?? '')
  const { rv, again: againReviews } = useReviews(fx?.live)
  const g = useRoute().g
  const frozen = useRef<{ fx: string; loading: boolean; rank: ReturnType<typeof rankDecisions> }>(undefined)
  if (!fx || !base) return null
  const judge: Judge = { gate: summary, ...linkDecisions(fx.report, summary), listed, rv, again: () => (again(), againReviews()) }
  const rows = (base.decisions ?? []).map((d): Ranked => {
    const item = judge.byId.get(d.id)
    const ids = fx.report.decisions?.find((x) => x.id === d.id)?.observations ?? []
    const cites = (fx.comparison?.observations ?? []).filter((o) => ids.includes(o.id))
    return {
      id: d.id, path: d.evidence[0]?.path ?? item?.files[0] ?? d.id, uses: cites.reduce((n, o) => n + usesOf(o), 0),
      risk: item?.risk === 'high' || item?.risk === 'medium' || item?.risk === 'low' ? item.risk : null,
      refused: judgedOf(judge, d.id)?.state === 'rejected', contradicted: [d, ...cites].some((x) => x.evidence.some((e) => e.role === 'contradicts')),
    }
  })
  // an open decision keeps the order it was opened in: a verdict renumbers nothing until the summary
  const open = !!g && rows.some((x) => x.id === g || judge.byId.get(x.id)?.id === g)
  if (!open || frozen.current?.fx !== fx.id || frozen.current.loading) frozen.current = { fx: fx.id, loading: summary.kind === 'loading' || (!!fx.live && rv === null), rank: rankDecisions(rows) }
  const { rank } = frozen.current
  const order = [...rank.listed, ...rank.rest]
  const ds = base.decisions && order.map((id, i) => ({ ...base.decisions!.find((d) => d.id === id)!, index: i + 1 }))
  const alert = base.alert && ds ? { ...base.alert, decision: ds.find((d) => d.id === base.alert!.decision.id)! } : base.alert
  return { m: { ...base, decisions: ds, alert }, judge, rank, rows: new Map(rows.map((x) => [x.id, x])) }
}
type Ranking = NonNullable<ReturnType<typeof useRanked>>

/** One ranked row: the sentence, then what there is to know before opening it. */
function Row({ fx, d, view }: { fx: Fixture; d: DecView; view: Ranking }) {
  useProofs()
  const r = useRoute()
  const { m, judge, rows } = view
  const row = rows.get(d.id)!
  const item = judge.byId.get(d.id)
  const judged = judgedOf(judge, d.id)
  const covered = coverage(judge, d.id)
  const uncited = loose(m, d)
  const failed = d.guarantees.filter((g) => ['fail', 'failed', 'violated'].includes(g.result)).length
  const opened = proofs.count(fx.id, d.id, d.evidence)
  const meta = [
    riskWords(judge, d), d.category,
    row.uses ? `used in ${plural(row.uses, 'place')} this change does not touch` : !!fx.comparison && !m.noAnalyzers && 'no other use observed',
    covered ? COVERAGE_WORDS[covered].toLowerCase() : 'rule coverage unknown',
    uncited > 0 && `${plural(uncited, 'line')} it does not explain`,
    row.contradicted && 'contradicted by a source',
    d.risks.length > 0 && plural(d.risks.length, 'risk'),
    d.questions.length > 0 && plural(d.questions.length, 'open question'),
    failed > 0 && `${plural(failed, 'guarantee')} failed`,
    judged && judged.state !== 'to_review' && judgedWords(judged),
    !item && judge.gate.kind === 'read' && 'not matched in the decision summary',
  ].filter(Boolean).join(' · ')
  const alert = m.alert
  return (
    <li data-state={judged?.state}>
      <a data-dec={d.id} href={hashOf({ ...r, g: d.id })} onClick={(e) => (e.preventDefault(), toDecision(r, d.id, fx, null))}>
        <span className="num">{String(d.index).padStart(2, '0')}</span><span className="hl">{d.headline}</span>
        <span className="importance">{meta} · <b>{d.evidence.length ? `${plural(d.evidence.length, 'source')}, ${opened} opened` : 'no source: refuse only'}</b></span>
      </a>
      {alert?.decision.id === d.id && (
        <div className="alert">
          <p><span className="al" title={ROLE_HINT[alert.evidence.role]}><Rune id="cross" />{alert.evidence.roleWord}</span>{alert.evidence.claim}</p>
          <button className="btn primary alert-inspect" aria-controls="ins" title={sourceTitle(alert.evidence)} onClick={(ev) => inspect(fx.id, alert.decision.id, alert.evidence.key, ev.currentTarget)}>View source <span aria-hidden>→</span></button>
          <span className="wh mono">{alert.where}</span>
        </div>
      )}
    </li>
  )
}

const NO_BLOCKER = 'No blocker reported. The decision check runs when you merge'
/** What blocks the merge, as far as the page knows; `read` is whether the decision summary is. It never says the merge is clear. */
function blockersOf(rows: LedgerRow[], read: boolean): { words: string; need: boolean }[] {
  const by = (label: string) => rows.find((l) => l.label === label)
  const merge = by('Merge')!
  // the merge row, when it blocks, already says the refusals and the rules
  const [rules, verdicts] = merge.state === 'need' ? [] : [by('Rules'), by('Verdicts')]
  const need = [merge, by('Checks'), rules?.word === 'violated' ? rules : undefined, verdicts?.word === 'refused' ? verdicts : undefined]
    .flatMap((l) => (l?.state === 'need' ? [{ words: l.text, need: true }] : []))
  const tested = merge.text.startsWith('GitHub reports no blocker')
  if (merge.state === 'need' || (need.length && tested)) return need
  return [...need, { words: tested && read ? NO_BLOCKER : merge.text, need: false }]
}

/** Where "Show it" goes: the row it is about, else its section; `null` when it has no place. */
function placeOf(x: Risk, m: Model, report: Fixture['report']): string[] | null {
  const at = x.at[0]
  if (at !== undefined) {
    if (m.unaddressed.some((u) => u.id === at)) return ['[data-fold=observations]', `[data-observation="${CSS.escape(at)}"]`]
    // a decision, or the one that cites the observation
    const d = m.decisions?.find((y) => y.id === at)?.id ?? report.decisions?.find((y) => y.observations?.includes(at))?.id
    if (d) return [`.purpose a[data-dec="${CSS.escape(d)}"]`]
  }
  if (x.fold === 'merge') return ['[data-merge]']
  if (x.fold === 'other') return ['[data-other]']
  return x.fold ? [`[data-fold=${x.fold}]`] : null
}

/** "Risks and blockers": never folded, one closed line per risk (AC-2). */
function Risks({ fx, view, list, rows }: { fx: Fixture; view: Ranking; list: Risk[]; rows: LedgerRow[] }) {
  const { m, judge } = view
  const owed = owedLines(judge.rv).length
  const blockers = blockersOf(rows, judge.gate.kind === 'read').filter((b) => b.words !== NO_BLOCKER || !owed)
  return (
    <section data-risks tabIndex={-1} aria-label="Risks and blockers">
      <h2 className="dh first"><span className="runhead">Risks and blockers</span></h2>
      <div data-blocker>
        <OwedRows reviews={judge.rv} locator={fx.live?.locator ?? ''} head={m.head} listed={judge.listed} again={judge.again} box="owed" />
        {blockers.map((b) => <p key={b.words} className="blk0"><St rune={b.need ? 'naudiz' : 'perthro'} tone={b.need ? 'need' : 'calm'}>{b.words}</St></p>)}
      </div>
      {judge.gate.kind === 'loading' && <p className="hintl" role="status">Reading the decision summary…</p>}
      <ul className="risks">
        {list.map((x) => { const place = placeOf(x, m, fx.report); return (
          <li key={x.id}>
            <details className="risk" data-risk={x.id} open={openFolds.has(`${fx.id} risk:${x.id}`)} onToggle={(e) => openFolds[e.currentTarget.open ? 'add' : 'delete'](`${fx.id} risk:${x.id}`)}>
              <summary><Rune id="naudiz" /><span className="rt">{x.words}</span></summary>
              <p className="rs">{x.names.join('; ')} {place && <button type="button" className="btn quiet" onClick={() => (place[0] === '[data-merge]' && proofs.target() && ((opener = null), proofs.inspect(null)), reveal(place))}>Show it</button>}</p>
            </details>
          </li>
        ) })}
      </ul>
    </section>
  )
}

/** Level 1 (AC-1): risks, then the ranked decisions. */
function Summary({ fx, view, list, rows }: { fx: Fixture; view: Ranking; list: Risk[]; rows: LedgerRow[] }) {
  const { m, judge, rank } = view
  const ds = m.decisions ?? []
  const ranked = (xs: DecView[]) => <ol className="purpose">{xs.map((d) => <Row key={d.id} fx={fx} d={d} view={view} />)}</ol>
  const restId = `${fx.id} rest`
  return (
    <>
      <Risks fx={fx} view={view} list={list} rows={rows} />
      {ds.length > 0 && (
        <nav className="toc" aria-label="Decisions in this pull request">
          <h2 className="dh"><span className="runhead">{ds.length === 1 ? 'One decision for you' : `${ds.length} decisions for you`}</span><span className="dt">Refused or contradicted first, then the highest risk, then the most used elsewhere</span></h2>
          {ranked(ds.slice(0, rank.listed.length))}
          {rank.rest.length > 0 && (
            <details className="fold" data-rest open={openFolds.has(restId)} onToggle={(e) => openFolds[e.currentTarget.open ? 'add' : 'delete'](restId)}>
              <summary><span className="runhead">{plural(rank.rest.length, 'more decision')}</span><span className="t-fine">highest risk inside: {rank.highest ?? 'unknown'}</span></summary>
              {ranked(ds.slice(rank.listed.length))}
            </details>
          )}
        </nav>
      )}
      {m.noDecisions && <div className="blk"><div className="m">{m.noAnalyzers
        ? <Stmt s={{ register: 'unknown', word: 'unknown', rune: 'perthro', text: 'No analyzer ran. Only change counts are available. Decisions, impact and test coverage are unknown.', quals: [] }} />
        : <Stmt s={{ register: 'unknown', word: 'unknown', rune: 'perthro', text: 'The analyzers ran and this report holds no decision.', quals: [] }} />}</div></div>}
      {m.decisions === null && <div className="blk"><div className="m"><Stmt s={{ register: 'unknown', word: 'unknown', rune: 'perthro', text: `${m.statusWords}. Anvil cannot say what changed, so nothing is listed and nothing is implied.`, quals: [] }} /></div></div>}
      {m.withdrawn.some((w) => !w.owed) && (
        <><h2 className="dh"><span className="runhead">Withdrawn decisions</span></h2>
          <ul>{m.withdrawn.filter((w) => !w.owed).map((w) => <li key={w.id}><span className="mono">{w.id}</span> · {w.reason.replaceAll('_', ' ')}</li>)}</ul></>
      )}
      {fx.live && <div data-other tabIndex={-1}><GateSection gate={judge.gate} base={fx.report.base.resolved} rest={judge.rest} locator={fx.live.locator} head={m.head} again={judge.again} /></div>}
    </>
  )
}

/** "How this report was made": what the page does not need to judge. */
function HowMade({ fx, m }: { fx: Fixture; m: Model }) {
  return (
    <Lazy id={`${fx.id} report`} data-fold="report" summary={<Head title="How this report was made" words={`${m.profile} profile · ${m.statusWords}`} />}>{() => <>
      {fx.live && <p className="t-fine">Built by diff.report from the local clone: base {short(m.base)} ({fx.report.base.requested_ref ?? 'default branch'}), head {short(m.head)}. Reading stores the derived comparison and, for the pull request’s current head, the report. A verdict is recorded in the decision summary the merge gate reads.</p>}
      {fx.live && <p className="t-fine">{runWords(fx.report.interpretation)}</p>}
      <p className="stline"><span>{m.profile} profile</span><span>{m.statusWords}</span><span><span className="mono">{short(m.base)}</span> → <span className="mono">{short(m.head)}</span></span>{m.accounting && <span>{m.accounting.lines.cited} of {m.accounting.lines.total} lines cited</span>}</p>
      {m.accounting && m.decisions !== null && <p className="counts"><b>{m.accounting.lines.total} changed lines</b> · {m.accounting.lines.cited} cited by a decision · {m.accounting.lines.uncited} not cited · blocks: {m.accounting.blocks.explained} explained, {m.accounting.blocks.partial} partial, {m.accounting.blocks.unexplained} unexplained</p>}
      {m.noAnalyzers && m.unexplained.length > 0 && <p className="callout">Unexplained because nothing was run, not because nothing was found.</p>}
      {m.limits.length > 0 && <div className="callout">{m.limits.map((l) => l.text).join(' · ')}</div>}
      {m.reviewFieldsUnavailable && <p className="t-fine">Review history is unavailable. This report does not say who reviewed this revision.</p>}
      {m.accounting && m.decisions !== null && <Mechanical m={m} />}
      {!!m.decisions?.length && (
        <details className="legend">
          <summary>New here? How to read this page</summary>
          <ol>
            <li>Each decision is one change the agent made. Read what changed (Before, After), why, and what could break.</li>
            <li>Sources are the proof. Open each one: its mark <span className="pip" aria-hidden="true" /> turns <span className="pip seen" aria-hidden="true" /> once you have looked.</li>
            <li>A red <span className="xw"><Rune id="cross" />contradicts</span> means a source disagrees with the decision. Look at it first.</li>
            <li>{fx.live ? 'You can refuse at any time, and accept once every source is open. A decision without a source cannot be accepted. Asking a question is not available yet.' : 'Accept waits for every source to be open; refuse and ask never do. Not on this sample data.'}</li>
            <li><b>Next source</b>, at the bottom, always shows the next step. Keys: <kbd>j</kbd> <kbd>k</kbd> move between decisions, <kbd>o</kbd> opens the next source, <kbd>esc</kbd> goes back.</li>
          </ol>
        </details>
      )}
    </>}</Lazy>
  )
}

/** The title of the open fold being read, `null` above the depth. */
function useReadingFold(): string | null {
  const [name, setName] = useState<string | null>(null)
  useEffect(() => {
    const [fr, main] = scrollers()
    const read = () => {
      const top = fr && getComputedStyle(fr).overflowY !== 'visible' ? fr : main // main scrolls on a phone
      const line = (top?.getBoundingClientRect().top ?? 0) + 90
      const at = [...document.querySelectorAll('[data-g3] details.fold[data-fold][open]')].find((d) => { const b = d.getBoundingClientRect(); return b.top < line && b.bottom > line })
      setName(at?.querySelector('.runhead')?.textContent ?? null)
    }
    const on = () => void requestAnimationFrame(read)
    ;[fr, main].forEach((x) => x?.addEventListener('scroll', on, { passive: true }))
    const sized = new ResizeObserver(on) // a fold opened or closed moves the others without a scroll
    const sheet = document.querySelector('[data-g3] .sheet')
    if (sheet) sized.observe(sheet)
    read()
    return () => (sized.disconnect(), [fr, main].forEach((x) => x?.removeEventListener('scroll', on)))
  }, [])
  return name
}

type GitHubRead = { label: string; error: string; refreshing: boolean; refresh: () => void } | null
/** One pull request: the summary, or one decision. `side` is the column the merge part takes on a wide screen. */
function Folio({ fx, view, shown, lost, row, github, side }: { fx: Fixture; view: Ranking; shown: string | null; lost: boolean; row?: ReviewRow; github: GitHubRead; side: HTMLElement | null }) {
  useProofs()
  const r = useRoute()
  const { m, judge } = view
  const ds = m.decisions ?? []
  const d = ds.find((x) => x.id === shown)
  const owed = owedLines(judge.rv)
  const rv = judge.rv
  // Merge waits for what the page cannot know: the base the report was read for, the verdicts, and the report the engine holds current
  const baseMoved = !!row && fx.live?.base !== undefined && row.base !== fx.live.base
  const mergeOff = mergeHereOff(judge.listed, m.head)
    ?? (baseMoved ? 'The pull request now merges into another branch than the one this report was read for: read it again before merging.' : null)
    ?? (rv === null ? 'Your verdicts are being read.' : null)
    ?? (rv?.kind === 'read' && fx.live?.report && rv.report && rv.report !== fx.live.report ? 'The report on this page is not the one the engine holds current: read it again before merging.' : null)
  const merge = fx.live ? mergeRow(judge.listed, m.head, judge.gate, owed.length) : null
  const rows = merge ? [checksRow(judge.listed, m.head), rulesRow(judge.gate), verdictsRowOf(judge.rv), merge] : m.ledger
  const list = risks(fx.report, fx.comparison, judge.gate, rows[0])
  const failed = (x: { id: string; evidence: EvView[] }) => proofs.unread(fx.id, x.id, x.evidence) > 0
  const [unread, unseen] = [ds.filter(failed), m.observations.filter(failed)]
  // the lines the page adds, before the limits
  const addRisk = (x: Risk) => { const limit = list.findIndex((y) => y.id.startsWith('limit:')); list.splice(limit < 0 ? list.length : limit, 0, x) }
  const age = judge.gate.kind === 'read' ? freshWords(judge.gate.freshness, judge.gate.staleBecause) : ''
  if (age) addRisk({ id: 'summary-age', words: judge.gate.kind === 'read' && judge.gate.freshness === 'stale' ? 'The decision summary is out of date' : 'Whether the decision summary is current is unknown', names: [age], at: [], fold: 'other' })
  if (unread.length || unseen.length) {
    const of = [unread.length && plural(unread.length, 'decision'), unseen.length && plural(unseen.length, 'observation')].filter(Boolean).join(' and ')
    addRisk({ id: 'unreadable', words: `A source of ${of} could not be read`, names: [...unread.map((x) => x.headline), ...unseen.map((x) => x.text)], at: [...unread, ...unseen].map((x) => x.id) })
  }
  const head = useRef<HTMLElement>(null)
  const gone = useGone(head, `${fx.id} ${shown}`)
  const fold = useReadingFold()

  // the merge part is moved between its two places, never recreated: a typed message survives (AC-8)
  const [node] = useState(() => Object.assign(document.createElement('div'), { className: 'mpart' }))
  const inline = useRef<HTMLDivElement>(null)
  const wide = !useMedia(DRAWER)
  useLayoutEffect(() => {
    const to = (wide && side) || inline.current
    if (to && node.parentNode !== to) to.appendChild(node)
  })
  useEffect(() => () => node.remove(), [node])

  // between the levels: the source of another decision closes; a return finds its place, folds and row (AC-6)
  const was = useRef(shown)
  useLayoutEffect(() => {
    const from = was.current
    was.current = shown
    if (from === shown) return
    const tg = proofs.target()
    if (tg && tg.dec !== shown && ds.some((x) => x.id === tg.dec)) (opener = null, proofs.inspect(null))
    if (shown !== null) {
      scrollers().forEach((x) => x && (x.scrollTop = 0))
      if (!proofs.target()) document.getElementById(`dec-${shown}`)?.focus({ preventScroll: true })
      return
    }
    const back = document.querySelector<HTMLElement>(`.purpose a[data-dec="${CSS.escape(from!)}"]`)
    const folded = back?.closest('details')
    if (folded) folded.open = true
    const at = scrolls.get(fx.id)
    scrollers().forEach((x, i) => x && (x.scrollTop = at?.[i] ?? 0))
    back?.focus({ preventScroll: true })
  }, [shown]) // eslint-disable-line react-hooks/exhaustive-deps

  // a decision of the summary matched to none of the report has no page: it is focused where it is listed
  const apart = r.g && !shown && judge.rest.some((x) => x.id === r.g) ? r.g : null
  const led = useRef<string>(undefined) // once per address: a summary read again takes no focus
  useEffect(() => {
    if (!r.g) led.current = undefined
    if (!apart || led.current === apart) return
    led.current = apart
    reveal([`#${CSS.escape(`sum-${apart}`)}`])
  }, [r.g, apart])

  const at = d ? ds.indexOf(d) : -1
  const dec = (i: number) => toDecision(r, ds[i].id, fx, shown)
  const nav = (ref?: typeof head) => d && (
    <header className="dnav" ref={ref}>
      <button type="button" className="btn quiet" onClick={() => toSummary(r)}>Back to the summary</button>
      <button type="button" className="btn" disabled={at === 0} onClick={() => dec(at - 1)}>Previous<kbd>k</kbd></button>
      <button type="button" className="btn" disabled={at === ds.length - 1} onClick={() => dec(at + 1)}>Next<kbd>j</kbd></button>
    </header>
  )
  const only = d && { files: new Set(d.evidence.map((e) => e.path)), scope: d.id }
  const toRisks = () => { if (shown !== null) toSummary(r); reveal(['[data-risks]']) }
  const blockers = blockersOf(rows, judge.gate.kind === 'read')
  const blocked = owed.length > 0 || blockers.some((b) => b.need)
  const riskLink = (
    <button type="button" className="risklink" onClick={toRisks}>
      <St rune={blocked ? 'naudiz' : 'perthro'} tone={blocked ? 'need' : 'calm'}>{blocked ? 'blocked' : blockers.some((b) => b.words === NO_BLOCKER) ? 'no blocker reported' : 'blockers unknown'} · {plural(list.length, 'risk')}</St>
    </button>
  )
  return (
    <>
    <div className="folio leaf" data-level={d ? 'decision' : 'summary'}>
      <button className="btn backb" onClick={() => go(fx.live ? { page: 'review' } : { page: 'review', m: 'examples' })}>Back to list</button>
      <div className="runner" data-on={gone} inert={!gone}>
        <span className="num">#{m.pr}</span>
        {d
          ? <><button type="button" className="rd" onClick={() => reveal([`#${CSS.escape(`dec-${d.id}`)}`])}><span className="runhead">Decision {d.index} of {ds.length}</span><span className="hl">{d.headline}</span></button><Pips fx={fx} d={d} /></>
          : <><span className="runhead">Summary</span><span className="hl">{fold ?? (ds.length ? `${plural(ds.length, 'decision')} for you` : '')}</span></>}
      </div>
      {!d && (
        <header className="hero" ref={head}>
          {lost && <p className="callout" role="status" data-lost>The decision in this address is not in this report. Here is the summary.</p>}
          <p className="crumb"><span>{m.repo}</span><span className="fixture-note">{fx.live ? 'Live' : 'Fixture · read only'}</span></p>
          <h1>Pull request <span>#{m.pr}</span></h1>
          <p className="why">{visible(fx.label)}</p>
          {fx.live && <p className="hintl">The author&apos;s description is <a href={`https://github.com/${m.repo}/pull/${m.pr}`} target="_blank" rel="noreferrer">on GitHub</a>. Anvil does not read it yet.</p>}
        </header>
      )}
      <section className="sheet" aria-label={`Review of pull request ${m.pr}`}>
        <div className="lf">
          {d
            ? <>{nav(head)}<Decision key={d.id} fx={fx} d={d} m={m} judge={judge} /></>
            : <Summary fx={fx} view={view} list={list} rows={rows} />}
          <div ref={inline} />
          {d ? (
            only && only.files.size > 0 && (
              <section aria-label="In depth on this decision" key={d.id}>
                <h2 className="dh"><span className="runhead">In depth, {only.files.size === 1 ? 'this file' : 'these files'}</span><span className="dt mono">{[...only.files].map(visible).join(', ')}</span></h2>
                <Quotes fx={fx} m={m} only={only} />
                <Unexplaineds fx={fx} m={m} only={only} />
                <FullDiff fx={fx} only={only} />
              </section>
            )
          ) : (
            <section aria-label="In depth">
              <h2 className="dh"><span className="runhead">In depth</span><span className="dt">Quoted text is the author&apos;s, not checked against the code</span></h2>
              <Quotes fx={fx} m={m} />
              {m.unaddressed.length > 0 && <Observations fx={fx} m={m} />}
              {(m.unexplained.length > 0 || m.accounting) && m.decisions !== null && <Unexplaineds fx={fx} m={m} />}
              {m.decisions !== null && <FullDiff fx={fx} />}
              <HowMade fx={fx} m={m} />
            </section>
          )}
          {nav()}
        </div>
      </section>
    </div>
    {createPortal(
      <section data-merge tabIndex={-1} hidden={!!d} aria-label="Merge">
        <h2 className="dh"><span className="runhead">Merge</span><span className="dt">For the whole pull request, apart from the verdicts</span></h2>
        <Ledger rows={rows} live={!!fx.live} />
        {github && <p className="t-fine">Checks and blockers come from the GitHub list, {github.label}. <button type="button" className="btn quiet" disabled={github.refreshing} onClick={github.refresh}>{github.refreshing ? 'Refreshing…' : 'Refresh'}</button>{github.error && <span role="alert"> {github.error}</span>}</p>}
        {baseMoved && row && <p><button type="button" className="btn" onClick={() => void loadReport(fx.live!.locator, row.head, row.title, row.base)}>Read again</button></p>}
        {fx.live && row?.state === 'open' && (
          <MergeBox key={row.head} pr={row} off={mergeOff} blocked={owed} seen={judge.rv?.kind === 'read' && judge.rv.head && fx.live?.report ? { head: judge.rv.head, report: fx.live.report, version: judge.rv.version } : null} note={unsettledLine(judge.gate)} onRefused={() => (judge.again(), github?.refresh())} />
        )}
      </section>, node)}
    <div className="mnext"><NextStep fx={fx} ds={ds} shown={shown} />{riskLink}</div>
    <div className="dock">
      {ds.length > 0 && <p className="keys"><kbd>j</kbd><kbd>k</kbd>decisions<kbd>esc</kbd>back</p>}
      <NextStep fx={fx} ds={ds} shown={shown} />
      <div className="mline" title={merge?.text}><span className="runhead">Merge</span>{riskLink}</div>
    </div>
    </>
  )
}

type Proof = { key: string; label: string; ev?: EvView; g?: DecView['guarantees'][number] }
/** The proofs the Inspect panel can step through for one decision (or unaddressed observation), in reading order. */
function proofList(m: Model, dec: string): { index: number | null; of: number; says?: string; proofs: Proof[] } {
  const d = m.decisions?.find((x) => x.id === dec)
  if (d) return { index: d.index, of: d.of, says: d.headline, proofs: [...d.evidence.map((e) => ({ key: e.key, label: e.claim, ev: e })), ...d.guarantees.map((g, i) => ({ key: `g${i}`, label: g.words, g }))] }
  const u = m.observations.find((x) => x.id === dec) ?? m.unaddressed.find((x) => x.id === dec)
  return { index: null, of: 0, proofs: (u?.evidence ?? []).map((e) => ({ key: e.key, label: e.claim, ev: e })) }
}

function Inspector({ fx, m }: { fx: Fixture; m: Model }) {
  const t = proofs.target()
  if (!t || t.fx !== fx.id) return null
  const { index, says, proofs: ps } = proofList(m, t.dec)
  const i = ps.findIndex((p) => p.key === t.key)
  const p = ps[i]
  if (!p) return null
  const to = (key: string, dir: number) => { stepDir = dir; proofs.inspect({ fx: fx.id, dec: t.dec, key }) }
  return (
    <aside className="ins" aria-label={p.ev ? sourceTitle(p.ev) : 'Inspect'} id="ins" tabIndex={-1} ref={(el) => { if (el && el.dataset.f !== '1') (el.dataset.f = '1', el.focus({ preventScroll: true })) }}>
      <div className="itabs">
        <span className="tt1">{index ? `Decision ${index}` : 'Observation'}</span>
        <span className="t-fine">{p.ev ? `source ${i + 1} of ${ps.filter((x) => x.ev).length}` : `check ${i + 1 - ps.filter((x) => x.ev).length} of ${ps.filter((x) => x.g).length}`}</span>
        <div className="istep">
          <button className="btn" disabled={i === 0} onClick={() => to(step(ps.map((x) => x.key), t.key, -1), -1)} title="Previous proof  [" aria-label="Previous proof">←<kbd>[</kbd></button>
          <button className="btn" disabled={i === ps.length - 1} onClick={() => to(step(ps.map((x) => x.key), t.key, 1), 1)} title="Next proof  ]" aria-label="Next proof"><kbd>]</kbd>→</button>
        </div>
        <button className="wx" aria-label="Close the Inspect panel (Escape)" onClick={() => closeInspect()}><Rune id="cross" /></button>
      </div>
      <div className="ib" key={`${t.dec}|${t.key}`} data-dir={stepDir}>
        {says && <p className="idec">{says}</p>}
        {p.ev ? (
          <>
            <h2 className="stitle mono">{sourceTitle(p.ev)}</h2>
            <p className={`roleh ${p.ev.role}`}>{p.ev.role === 'contradicts' && <Rune id="cross" />}{p.ev.roleWord}</p>
            <p className="iclaim">{p.ev.claim}</p>
            <p className="imeta">
              <span>{p.ev.mark ? p.ev.mark.word : 'resolved reference, not a fact'}</span>
              {p.ev.quals.map((q) => <span key={q}>{q}</span>)}
              <span>revision <span className="mono" title={p.ev.revision}>{short(p.ev.revision)}</span></span>
            </p>
            <Code key={t.key} fx={fx} ev={p.ev} range={p.ev.range} ctx={4} at={t} />
          </>
        ) : p.g && (
          <>
            <p className="roleh">Guarantee</p>
            <Seal kind={p.g.kind} result={p.g.result} words={p.g.words} />
            <p className="hintl" style={{ marginTop: 10 }}>The report includes the result only. The test or law is unavailable.</p>
          </>
        )}
        <div className="istep"><button className="btn quiet" onClick={() => closeInspect()}>Back to {index ? `decision ${index}` : 'the observation'}</button></div>
        <h3 className="sh plh"><span className="runhead">{index ? `Proofs of decision ${index}` : 'Proofs of this observation'}</span></h3>
        <ol className="plist">
          {ps.map((x, j) => <li key={x.key}><button title={x.ev && sourceTitle(x.ev)} aria-current={j === i ? 'true' : undefined} onClick={() => to(x.key, Math.sign(j - i))}><span className="cn">{j + 1}</span><span>{x.label}</span></button></li>)}
        </ol>
      </div>
    </aside>
  )
}

type LiveRow = { head: string; title: string; base?: string } | undefined
/** The seconds since `since`, ticking; nothing before 1 s. */
function Elapsed({ since }: { since: number }) {
  const [now, setNow] = useState(() => Date.now())
  useEffect(() => {
    const t = setInterval(() => setNow(Date.now()), 1000)
    return () => clearInterval(t)
  }, [])
  const s = Math.floor((now - since) / 1000)
  return s >= 1 ? <p className="t-fine">{s} s so far.</p> : null
}

/** What stands in for the page of a live pull request until (or unless) its report exists, and the "read again" gesture. */
function LiveNote({ loc, row, ls, answered }: { loc: string; row: LiveRow; ls: ReturnType<typeof live.get>; answered: boolean }) {
  const again = row && <button type="button" className="btn" onClick={() => void loadReport(loc, row.head, row.title, row.base)}>Read again</button>
  const block = (word: string, text: string, extra?: ReactNode) => (
    <div className="folio leaf">
      <button className="btn backb" onClick={() => go({ page: 'review' })}>Back to list</button>
      <header className="hero">
        <p className="crumb"><span>{loc.slice(0, loc.indexOf('#'))}</span><span className="fixture-note">Live</span></p>
        <h1>Pull request <span>#{loc.slice(loc.indexOf('#') + 1)}</span></h1>
        <div className="blk"><div className="m"><Stmt s={{ register: 'unknown', word: 'unknown', rune: 'perthro', text, quals: [] }} label={word} />{extra}</div></div>
      </header>
    </div>
  )
  if (!row) return block('not listed', answered ? 'This pull request is not in the current list or scope, so its head is not known. Nothing is read.' : 'Waiting for the pull request list. Nothing is read yet.')
  if (!ls) return block('reading', 'Reading the report through diff.report from the local clone. Nothing is fetched.')
  if (ls.kind === 'loading') return block('reading', 'The report is being computed from the local clone. Nothing is fetched. You can use the rest of Anvil meanwhile.', <Elapsed since={ls.since} />)
  if (ls.kind === 'down') return block('no answer', 'No readable answer came back, so whether the report was built is unknown. The page does not ask again by itself: use Read again.', <p>{again}</p>)
  if (ls.kind === 'refused') return block('refused', ls.text, <>
    {ls.id === 'head_unavailable' && <><p>Compute the decision summary to fetch this head into the clone, then the report is read again.</p><ComputeSummary pr={loc} head={row.head} onDone={() => { if (locatorIn([{ locator: loc }], parseRoute(location.hash).sel) === loc) void loadReport(loc, row.head, row.title) }} /></>}
    <p>{again}</p>
  </>)
  return ls.head === row.head ? null : (
    <p className="callout" role="status">The head moved since this report was built ({ls.head.slice(0, 8)} → {row.head.slice(0, 8)}). Read it again to follow it. {again}</p>
  )
}

/** One foldable header of the list (ST-231); `current` marks it while folded over the open pull request. */
function Fold({ name, level, rows, open, current, onFold, children }: { name: string; level: 'project' | 'repo'; rows: ReviewRow[]; open: boolean; current: boolean; onFold: (open: boolean) => void; children: ReactNode }): ReactNode {
  return (
    <details {...{ [`data-${level}`]: name }} open={open} onToggle={(e) => {
      if (e.currentTarget.open !== open) onFold(e.currentTarget.open)
    }}>
      <summary aria-current={current && !open ? 'true' : undefined}><ChevronRight size={14} aria-hidden="true" /><span className="nm">{name}</span><span className="ct">{countWords(rows)}</span></summary>
      {children}
    </details>
  )
}

export function ReviewG3(): ReactNode {
  const r = useRoute()
  const { envs, now, answered, refused } = usePrSnapshots()
  const projects = useProjects()
  const [scope] = useScope()
  const opens = ENVIRONMENTS.map((e) => envs.find((x) => x.environment === e)?.open)
  useEffect(() => opens.forEach((open) => void open?.()), opens) // eslint-disable-line react-hooks/exhaustive-deps
  const rows = reviewRows(envs.flatMap((x) => x.state.list ?? []), scope, (p) => projects.data?.projects.find((q) => q.name === p)?.repos ?? [])
  useLive()
  const loc = locatorIn(rows, r.sel)
  const row = loc ? rows.find((p) => p.locator === loc) : undefined
  const ls = loc ? live.get(loc) : undefined
  const env = row && envs.find((x) => x.environment === row.environment)
  const listed: Listed = row ? { pr: row, old: !!env?.state.old } : null
  const github: GitHubRead = env?.state.meta ? { label: snapshotLabel(env.state.meta, now), error: env.state.refreshError, refreshing: env.state.refreshing, refresh: () => void env.refresh() } : null
  // explicit selection only: one diff.report per selected pull request, never repeated by a list refresh
  useEffect(() => { if (loc && row && !live.get(loc)) void loadReport(loc, row.head, row.title, row.base) }, [loc, row?.head, !ls]) // eslint-disable-line react-hooks/exhaustive-deps
  const fx = loc ? (ls?.kind === 'ok' ? ls.fx : undefined) : FIXTURES.find((f) => f.id === r.sel)
  const picked = !!r.sel
  const examples = r.m === 'examples' || (!!r.sel && !loc && !!fx)
  const [closed, setClosed] = useState(() => readClosed())
  const fold = (key: string) => (open: boolean) => setClosed((c) => writeClosed(c, key, open))
  const prRow = (p: ReviewRow) => {
    const st = live.get(p.locator)
    const lm = st?.kind === 'ok' ? modelOf(st.fx) : null
    const n = lm?.decisions?.length
    const to = hashOf({ page: 'review', sel: selOf(p.locator) })
    return (
      <a key={`${p.environment}:${p.locator}`} className="li" href={to} title={p.title} onClick={(e) => morphTo(e, to)} aria-current={loc === p.locator ? 'true' : undefined}>
        <span className="num">#{p.locator.slice(p.locator.indexOf('#') + 1)}</span><span className="t">{p.title}</span>
        <span className="r">{n === undefined ? '' : plural(n, 'decision')}</span>
        <span className="sub"><span>{!st ? 'not read' : st.kind === 'ok' ? readWords(lm!.status) : st.kind === 'loading' ? 'reading…' : 'refused'}</span>{p.draft && <span>draft</span>}{p.reviewRequested && <span>your review</span>}</span>
        {loc === p.locator && <i className="bar" aria-hidden="true" />}
      </a>
    )
  }
  const repoFold = (repo: RepoGroup) => (
    <Fold key={repo.key} level="repo" name={repo.repo} rows={repo.rows} open={!closed.has(repo.key)} current={repo.rows.some((p) => p.locator === loc)} onFold={fold(repo.key)}>
      {repo.rows.map(prRow)}
    </Fold>
  )
  // a selected project holds its rows itself, whatever folder name another one shares
  const groups = groupPrs(rows, (projects.data?.projects ?? []).filter((p) => scope.project === null || p.name === scope.project))
  // what is not read, failed or cut is said, never counted as none (ST-231)
  const inScope = envs.filter((x) => scope.env === 'all' || x.environment === scope.env)
  const reading = !answered || inScope.some((x) => unread(x.state)) || (rows.length === 0 && (inScope.some((x) => x.state.refreshing) || (scope.project !== null && projects.pending)))
  const failed = inScope.flatMap((x) => { const why = problemsOf(x.state); return why.length ? [{ environment: x.environment, why: why.join(' ') }] : [] })
  const cut = inScope.filter((x) => x.state.list?.truncated)
  const partial = failed.length > 0 || cut.length > 0
  const total = refused || reading || (partial && rows.length === 0) ? null : `${partial ? 'at least ' : ''}${countWords(rows)}`
  useProofs()
  const t = proofs.target()
  const insOpen = !!fx && t?.fx === fx.id
  const view = useRanked(fx, listed)
  // `g` names a decision of the report, or the one of the summary matched to it
  const dec = r.g ? view?.m.decisions?.find((d) => d.id === r.g) ?? view?.m.decisions?.find((d) => view.judge.byId.get(d.id)?.id === r.g) : undefined
  const shown = dec?.id ?? null
  const lost = !!r.g && !!view && !dec && view.judge.gate.kind !== 'loading' && !view.judge.rest.some((x) => x.id === r.g)
  const [side, setSide] = useState<HTMLElement | null>(null)
  const covered = useMedia(DRAWER) && insOpen // the panel lies over the page: nothing under it is reached (ST-235 R-1)
  // restores the reading position once per pull request; a fresh callback each render would reset it on every state change
  const restore = useCallback((el: HTMLDivElement | null) => { if (el && fx) el.scrollTop = shown === null ? scrolls.get(fx.id)?.[0] ?? 0 : 0 }, [fx?.id]) // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => {
    if (!fx || !view) return
    const ds = view.m.decisions ?? []
    const onKey = (e: KeyboardEvent) => {
      if (e.defaultPrevented || e.metaKey || e.ctrlKey || e.altKey || (e.target as HTMLElement).closest?.('input, textarea, select, [contenteditable=true], [role=menu]') || document.querySelector('dialog[open]')) return
      const tg = proofs.target()
      if (tg && e.key === 'Escape') { e.preventDefault(); return closeInspect() }
      if (tg && (e.key === '[' || e.key === ']')) {
        const keys = proofList(view.m, tg.dec).proofs.map((x) => x.key)
        const k = step(keys, tg.key, e.key === ']' ? 1 : -1)
        if (k !== tg.key) (stepDir = e.key === ']' ? 1 : -1, proofs.inspect({ ...tg, key: k }))
        return
      }
      if (e.key === 'Escape' && shown !== null) { e.preventDefault(); return toSummary(r) }
      if ((e.key !== 'j' && e.key !== 'k' && e.key !== 'o') || !ds.length) return
      e.preventDefault()
      const at = ds.findIndex((d) => d.id === shown) // -1 on the summary
      if (e.key === 'o') return openNext(fx, ds, Math.max(0, at), r, shown)
      const to = at < 0 ? (e.key === 'j' ? ds[0] : undefined) : ds[at + (e.key === 'j' ? 1 : -1)]
      if (to) toDecision(r, to.id, fx, shown)
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  })
  useEffect(() => { const tg = proofs.target(); if (tg && tg.fx !== fx?.id) (opener = null, proofs.inspect(null)) }, [fx])
  return (
    <Repos value={{ repos: projects.data ? [...new Set(projects.data.projects.flatMap((p) => p.repos))] : null, refused: projects.refused, answer: projects.answer }}>
    <div data-g3 data-sel={picked} data-col={!!fx}>
      <nav className="lp" aria-label="Review list">
        <div className="lh"><h2>{examples ? 'Examples' : 'Review'}</h2>{!examples && total && <span className="t-fine">{total}</span>}</div>
        <nav className="views" aria-label="Work views"><a aria-current="page" href={hashOf({ page: 'review' })}>Review</a><a href={hashOf({ page: 'agents' })}>Agents</a><a href={hashOf({ page: 'roadmap' })}>Roadmap</a></nav>
        <div className="lb2">
          {examples ? (
            <p className="lnote">Made-up reports to learn the page. Nothing here is live. <a href={hashOf({ page: 'review' })}>Back to your pull requests</a></p>
          ) : (
            <>
              {refused && <p className="lnote warn" role="alert">The GitHub accounts could not be read. {refused}</p>}
              {reading && <p className="lnote" role="status">Reading the pull requests…</p>}
              {failed.map((x) => <p key={x.environment} className="lnote warn" role="alert">{x.environment}: {x.why}</p>)}
              {cut.map((x) => <p key={x.environment} className="lnote warn">The {x.environment} list is truncated: some pull requests are missing.</p>)}
              {!projects.pending && !projects.data && <p className="lnote warn" role="alert">The projects could not be read. {projects.refused}</p>}
              {!projects.data ? (
                <>
                  {projects.pending && rows.length > 0 && <p className="lph" role="status">Reading the projects…</p>}
                  {groups.flatMap((g) => g.repos).map(repoFold)}
                </>
              ) : groups.map((g) => (
                <Fold key={g.key} level="project" name={g.project} rows={g.rows} open={!closed.has(g.key)} current={g.rows.some((p) => p.locator === loc)} onFold={fold(g.key)}>
                  {g.project === NO_PROJECT && <p className="lnote">No declared project holds this repository. <a href={hashOf({ page: 'projects' })}>Declare it in Projects</a></p>}
                  {g.repos.map(repoFold)}
                </Fold>
              ))}
              {rows.length === 0 && !refused && !reading && !partial && <p className="lnote">{envs.length === 0 ? 'No GitHub account is set (Environments), or the prs module is off: no live pull request to list.' : 'No pull request matches the scope.'}</p>}
            </>
          )}
          {examples && FIXTURES.map((f) => {
            const m = modelOf(f)
            const ds = m.decisions ?? []
            const total = ds.reduce((n, d) => n + d.evidence.length, 0)
            const opened = ds.reduce((n, d) => n + proofs.count(f.id, d.id, d.evidence), 0)
            return (
              <a key={f.id} className="li" href={hashOf({ page: 'review', m: 'examples', sel: f.id })} onClick={(e) => morphTo(e, hashOf({ page: 'review', m: 'examples', sel: f.id }))} aria-current={fx?.id === f.id ? 'true' : undefined}>
                <span className="num">#{m.pr}</span><span className="t">{f.label}</span>
                <span className="r">{m.decisions ? plural(ds.length, 'decision') : '—'}</span>
                <span className="sub"><span>{m.repo}</span>{m.alert && <span className="xm"><Rune id="cross" />contradicted</span>}</span>
                {fx?.id === f.id && <i className="bar" aria-hidden="true" />}
                {total > 0 && <span className="meter" role="img" aria-label={`${opened} of ${total} sources opened`}><i style={{ width: `${100 * opened / total}%` }} /></span>}
              </a>
            )
          })}
          <p className="lfoot">
            {!examples && <a href={hashOf({ page: 'review', m: 'examples' })}>Examples ({FIXTURES.length})</a>}
            <a href={hashOf({ page: 'review', m: 'live', sel: loc ? r.sel : undefined })}>Open the old list</a>
          </p>
        </div>
      </nav>
      <div className="fr" inert={covered} ref={restore} onScroll={() => fx && shown === null && scrolls.set(fx.id, positions())} key={fx?.id}>
        {loc && <LiveNote loc={loc} row={row} ls={ls} answered={answered} />}
        {fx && view ? <Folio fx={fx} view={view} shown={shown} lost={lost} row={row} github={github} side={side} /> : !picked && (
          <div className="folio leaf empty">
            <img src="/anvil-emblem.png" alt="" width="132" height="132" />
            <p className="et">Pick a pull request</p>
            <p>Each one opens as a page of decisions. Open their sources, then judge.</p>
          </div>
        )}
      </div>
      {/* the merge part on a wide screen: under an opened source, hidden on a decision, never unmounted (AC-8) */}
      {fx && <aside className="pane" aria-label="Merge state" ref={setSide} hidden={shown !== null} inert={insOpen} />}
      {fx && view && (insOpen ? <Inspector fx={fx} m={view.m} /> : shown !== null && <div className="nosource"><p>Open a source to read it here.</p></div>)}
    </div>
    </Repos>
  )
}
