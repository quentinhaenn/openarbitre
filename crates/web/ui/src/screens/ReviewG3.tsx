// Review by decision (C.3, G3 Lamp-lit desk): list, one leaf per pull request, evidence in place, verdict dock. Live pull requests are read through diff.report and diff.excerpt; B's fixtures stay beside them. No verdict is sent.
import { useEffect, useState, useSyncExternalStore, type ReactNode } from 'react'
import '../g3.css'
import { byPath, expand, pick, windowOf, type Excerpt, type Window } from '../excerpt.ts'
import { FIXTURES, type Fixture } from '../fixtures/index.ts'
import { hallmarkOf } from '../hallmark.ts'
import { Rune } from '../marks.tsx'
import { buildModel, type DecView, type EvView, type Model, type StmtView, type UnxView } from '../renderDecision.ts'
import { gate, proofs, step } from '../proofs.ts'
import { mechanicalWords } from '../reportWords.ts'
import { blockRequests, excerptRef, live, loadReport, locatorOfSel, readWindow, selOf } from '../live.ts'
import { reviewRows } from '../review.ts'
import { go, hashOf, useRoute } from '../route.ts'
import { ENVIRONMENTS } from '../prs.ts'
import { useScope } from '../scope.ts'
import { usePrSnapshots, useProjects } from '../store.tsx'

const short = (h: string) => h.slice(0, 8)
const models = new WeakMap<object, Model>()
const modelOf = (f: Fixture) => models.get(f.report) ?? (models.set(f.report, buildModel(f.report, f.comparison, { live: !!f.live })), models.get(f.report)!)
const src = (f: Fixture) => (f.live ? 'this report' : 'the fixture')
/** The declared repositories, `null` until the project list is read. */
const useRepos = (): string[] | null => { const d = useProjects().data; return d ? [...new Set(d.projects.flatMap((p) => p.repos))] : null }
const useLive = () => useSyncExternalStore(live.subscribe, live.snapshot)
const useProofs = () => useSyncExternalStore(proofs.subscribe, proofs.snapshot)
let opener: HTMLElement | null = null // where focus returns when the Inspect panel closes
const inspect = (fx: string, dec: string, key: string, from?: HTMLElement) => { opener = from ?? (document.activeElement as HTMLElement | null); proofs.inspect({ fx, dec, key }) }
const closeInspect = () => { proofs.inspect(null); const o = opener; opener = null; if (o?.isConnected) o.focus({ preventScroll: true }) }
const focusDec = (id: string) => { const el = document.getElementById(`dec-${id}`); el?.scrollIntoView({ block: 'start' }); el?.focus({ preventScroll: true }) }
const SIGN = { add: '+', del: '−', ctx: ' ' }
const scrolls = new Map<string, number>()

const St = ({ rune, tone, children }: { rune: string; tone?: string; children: ReactNode }) => <span className={`st ${tone ?? ''}`}><Rune id={rune} />{children}</span>
const LSTATE = { unknown: ['perthro', 'calm'], need: ['naudiz', 'need'], pass: ['dagaz', 'good'] } as const

function Stmt({ s, label }: { s: StmtView; label?: string }) {
  return (
    <div className={`stmt ${s.register}`} data-register={s.register}>
      <span className="reg"><Rune id={s.rune} />{label ?? s.word}</span>
      <p className="t">{s.text}</p>
      {s.by && <span className="by">{s.by}</span>}
    </div>
  )
}

function Seal({ kind, result, words }: { kind?: string; result: string; words: string }) {
  const h = hallmarkOf(kind, result)
  return <span className={`seal ${h.shape}`} data-hallmark={h.shape}><span className="stamp"><Rune id={h.shape} /></span><span>{words}</span></span>
}

function Code({ fx, ev, range, ctx = 2 }: { fx: Fixture; ev: { side: string; path: string }; range: { start: number; end: number }; ctx?: number }) {
  const repos = useRepos()
  const [x, setX] = useState<Excerpt | null>(() => pick(fx.windows, ev.side, ev.path, range, ctx))
  const [err, setErr] = useState<string | null>(null)
  const ref = excerptRef(ev.side, fx.comparison)
  const key = repos?.join('|')
  useEffect(() => {
    if (x || !fx.live || err || !repos) return
    if (!ref) return setErr('the report carries no comparison to name the commit')
    let off = false
    void readWindow(fx, repos, ref, ev.path, ev.side, range, 12).then((r) => {
      if (off) return
      if (!r.ok) return setErr(r.text)
      if (!fx.windows.includes(r.w)) fx.windows.push(r.w)
      const got = pick(fx.windows, ev.side, ev.path, range, ctx)
      got ? setX(got) : setErr('the excerpt does not cover the cited lines')
    })
    return () => { off = true }
  }, [x, err, ref, key]) // eslint-disable-line react-hooks/exhaustive-deps
  if (!x) {
    if (!fx.live) return <p className="hintl">The text of this excerpt is not in the fixture (lines {range.start}–{range.end} of {ev.path}, {ev.side} side). Reading it live needs diff.excerpt (B.1 wiring).</p>
    return <p className="hintl" role="status">{err ? `The text of lines ${range.start}–${range.end} of ${ev.path} (${ev.side} side) could not be read: ${err}.` : `Reading lines ${range.start}–${range.end} of ${ev.path} through diff.excerpt…`}</p>
  }
  const w = windowOf(fx.windows, x)
  return (
    <div className="code" role="group" aria-label={`${x.path} lines ${x.range.start} to ${x.range.end}, ${x.side} side`}>
      <div className="head"><span>{x.path} · {x.side === 'old' ? 'before' : 'after'} · l.{x.range.start}–{x.range.end}</span><span>{fx.live ? `read through diff.excerpt at ${short(ref ?? '')}` : 'fixture text from git'}</span></div>
      <button className="more" disabled={!x.canUp} onClick={() => setX(expand(x, w, 'up'))}>↑ 5 more lines</button>
      {x.rows.map((r) => <div key={r.n} className={`ln ${r.kind}${r.hit ? ' hit' : ''}`}><span className="n">{r.n}</span><span className="sg">{SIGN[r.kind]}</span><span className="tx">{r.text}</span></div>)}
      <button className="more" disabled={!x.canDown} onClick={() => setX(expand(x, w, 'down'))}>↓ 5 more lines</button>
    </div>
  )
}

function Evidence({ fx, e, id }: { fx: Fixture; e: EvView; id: string }) {
  useProofs()
  const open = proofs.isOpen(fx.id, id, e)
  const cur = proofs.target()
  const here = cur?.fx === fx.id && cur.dec === id && cur.key === e.key
  return (
    <div className={`ev ${e.role}${here ? ' here' : ''}`}>
      <button className="evb" aria-expanded={open} onClick={() => proofs.setOpen(fx.id, id, e.key, !open)}>
        <span className="st calm">{e.role === 'contradicts' ? <Rune id="cross" /> : null}{e.roleWord}</span>
        <span>
          <span className="claim">{e.claim}</span>
          <span className="q">{e.mark ? e.mark.word : 'resolved reference, not a fact'} · {e.quals.join(' · ')} · {e.path} l.{e.range.start}–{e.range.end}</span>
        </span>
      </button>
      <button className="btn quiet insb" aria-label={`Inspect: ${e.claim}`} aria-pressed={here} onClick={(ev) => (here ? closeInspect() : inspect(fx.id, id, e.key, ev.currentTarget))}>Inspect</button>
      {open && <Code fx={fx} ev={e} range={e.range} />}
    </div>
  )
}

function Verdicts({ fx, d, m }: { fx: Fixture; d: DecView; m: Model }) {
  useProofs()
  const g = gate(proofs.count(fx.id, d.id, d.evidence), d.evidence.length, src(fx))
  return (
    <div className="vg">
      <p className={`gate${g.opened ? ' ok' : ''}`} role="status">{g.text}</p>
      {m.verdicts.map((v) => {
        const wait = !g.opened && v.id !== 'ask'
        return (
          <div key={v.id} className="vcons">
            <button type="button" disabled title={v.reason} className={`btn${v.id === 'accept' ? ' primary' : ''}`}>{v.label}</button>
            <span className="t-meta">{v.consequence}{wait ? ' Waits for the evidence.' : ''}</span>
          </div>
        )
      })}
      <p className="hintl">Not wired: {src(fx)} serves no allowed_actions, so nothing here is sent.</p>
    </div>
  )
}

function GuarRow({ fx, d, g, i }: { fx: Fixture; d: DecView; g: DecView['guarantees'][number]; i: number }) {
  useProofs()
  const cur = proofs.target()
  const here = cur?.fx === fx.id && cur.dec === d.id && cur.key === `g${i}`
  return (
    <li className={here ? 'here' : ''}>
      <Seal kind={g.kind} result={g.result} words={g.words} />
      <button className="btn quiet insb" aria-label={`Inspect: ${g.words}`} aria-pressed={here} onClick={(ev) => (here ? closeInspect() : inspect(fx.id, d.id, `g${i}`, ev.currentTarget))}>Inspect</button>
    </li>
  )
}

function Decision({ fx, d, m }: { fx: Fixture; d: DecView; m: Model }) {
  useProofs()
  const all = proofs.count(fx.id, d.id, d.evidence) === d.evidence.length
  return (
    <article id={`dec-${d.id}`} tabIndex={-1}>
      <h2 className="dh"><span className="runhead">Decision under review</span><span className="dt">Decision {d.index} of {d.of} · {d.headline}</span></h2>
      <div className="blk"><div className="m">
        <div className="ba">
          <div><div className="lbl">Before</div>{d.before ? <Stmt s={d.before} /> : <p className="hintl">Nothing before: the report gives no earlier text.</p>}</div>
          <div><div className="lbl">After</div>{d.after && <Stmt s={d.after} />}</div>
        </div>
        <div className="stmts">
          <Stmt s={d.rationale} label={d.rationale.register === 'unknown' ? 'unknown · rationale' : `${d.rationale.word} · rationale`} />
          {d.risks.map((r) => <Stmt key={r.text} s={r} label={`${r.word} · risk`} />)}
          {d.questions.map((q) => <Stmt key={q.text} s={q} label="unknown · open question" />)}
        </div>
      </div></div>
      <div className="evd">
        <div className="eh"><span className="runhead">Evidence</span><span className="t-fine">{d.counts.excerpts} excerpt{d.counts.excerpts === 1 ? '' : 's'}{d.counts.contradicts ? `, ${d.counts.contradicts} contradicts` : ''} · {d.counts.checks} check{d.counts.checks === 1 ? '' : 's'}</span>
          {d.evidence.length > 0 && (all ? <span className="st good ml"><Rune id="dagaz" />opened by you</span> : <button className="btn quiet ml" onClick={() => proofs.openAll(fx.id, d.id, d.evidence)}>Open the evidence of decision {d.index}</button>)}</div>
        {d.evidence.length ? d.evidence.map((e) => <Evidence key={e.key} fx={fx} e={e} id={d.id} />) : <p className="t-meta">No evidence attached to this decision.</p>}
        {d.guarantees.length > 0 && <ul className="guars">{d.guarantees.map((g, i) => <GuarRow key={g.words} fx={fx} d={d} g={g} i={i} />)}</ul>}
        <p className="t-fine" style={{ marginTop: 8 }}>{d.reviewWords}</p>
      </div>
      <div className="evd">
        <div className="eh"><span className="runhead">Verdict on this decision</span><span className="t-fine">decision {d.index} of {d.of} · not wired</span></div>
        <Verdicts fx={fx} d={d} m={m} />
      </div>
    </article>
  )
}

function Unexplained({ fx, u }: { fx: Fixture; u: UnxView }) {
  const sides = (s: string) => u.lines.filter((l) => l.side === s).map((l) => l.line)
  const side = sides('new').length ? 'new' : 'old'
  const ls = sides(side)
  return (
    <div className="ev">
      <p className="claim" style={{ margin: 0, font: '16px/1.4 var(--read)' }}>{u.path ?? 'path not in the comparison'} · <span className="mono">{u.state === 'partial' ? 'uncited lines' : 'lines'} {u.lines.map((l) => `${l.side} ${l.line}`).join(', ') || '—'}</span></p>
      {u.path && ls.length > 0 && <Code fx={fx} ev={{ side, path: u.path }} range={{ start: Math.min(...ls), end: Math.max(...ls) }} />}
    </div>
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
        : 'The report counts these lines as mechanical. Their text is not shown here: only the changed ranges of the blocks are read, in Full diff.'}</p>
    </details>
  )
}

const DIFF_CAP = 60
const DOCK_MAX = 3 // more rows would cover the screen
type Diff = { wins: Window[]; asked: number; total: number; failed: string | null } | 'loading'

function FullDiff({ fx }: { fx: Fixture }) {
  const repos = useRepos()
  const [open, setOpen] = useState(false)
  const [diff, setDiff] = useState<Diff | null>(null)
  const loadDiff = async () => {
    if (!repos) return
    const all = fx.comparison ? blockRequests(fx.comparison, Infinity) : []
    const asked = all.slice(0, DIFF_CAP)
    setDiff('loading')
    const rs = await Promise.all(asked.map((q) => { const ref = excerptRef(q.side, fx.comparison); return ref ? readWindow(fx, repos, ref, q.path, q.side, q, 0, q.side === 'old' ? 'del' : 'add') : Promise.resolve({ ok: false as const, text: 'no commit named by the comparison' }) }))
    const bad = rs.find((r) => !r.ok)
    setDiff({ wins: rs.flatMap((r) => (r.ok ? [r.w] : [])), asked: asked.length, total: all.length, failed: bad && !bad.ok ? bad.text : null })
  }
  const wins = fx.live ? (diff && diff !== 'loading' ? diff.wins : []) : fx.windows
  const files = open ? byPath(wins) : []
  const summary = !fx.live
    ? fx.windows.length ? `${byPath(fx.windows).length} files · only the windows around cited lines` : 'text not in this fixture'
    : diff === 'loading' ? 'reading through diff.excerpt…' : diff ? `${byPath(diff.wins).length} files · the changed ranges of ${diff.wins.length} of ${diff.total} block sides` : 'read when opened'
  return (
    <details className="fold" onToggle={(e) => { setOpen(e.currentTarget.open); if (fx.live && e.currentTarget.open && !diff) void loadDiff() }}>
      <summary><span className="runhead">Full diff</span><span className="t-fine">{summary}</span></summary>
      {!fx.live && fx.windows.length === 0 && <p className="hintl">The fixture holds no diff text for this report. Reading the whole diff needs diff.excerpt (B.1 wiring).</p>}
      {!fx.live && files.length > 0 && <p className="hintl">These are the windows of text the fixture holds around the cited lines, not the complete diff of the pull request.</p>}
      {fx.live && !fx.comparison && <p className="hintl">The report carries no comparison, so no changed range is known to read.</p>}
      {fx.live && diff && diff !== 'loading' && <p className="hintl">Only the changed ranges of the comparison&apos;s blocks, no context{diff.total > diff.asked ? `; the first ${diff.asked} of ${diff.total} are read` : ''}{diff.failed ? `. Some could not be read: ${diff.failed}` : ''}.</p>}
      {files.map((f) => (
        <div key={f.path} className="fdiff"><h3 className="mono">{f.path}</h3>
          {f.windows.map((w) => (
            <div key={`${w.side}${w.start}`} className="code" role="group" aria-label={`${f.path}, ${w.side} side, lines ${w.start} to ${w.end}`}>
              <div className="head"><span>{w.side === 'old' ? 'before' : 'after'} · l.{w.start}–{w.end}</span></div>
              {w.lines.map(([n, text, kind]) => <div key={n} className={`ln ${kind}`}><span className="n">{n}</span><span className="sg">{SIGN[kind]}</span><span className="tx">{text}</span></div>)}
            </div>
          ))}
        </div>
      ))}
    </details>
  )
}

function Leaf({ fx, m }: { fx: Fixture; m: Model }) {
  return (
    <section className="leaf" aria-label={`Review of pull request ${m.pr}`}>
      <div className="rh"><span className="runhead">PR #{m.pr} · {m.repo}</span><span className="rr">head <span className="mono">{short(m.head)}</span></span></div>
      <div className="lf">
        {fx.live
          ? <p className="scnb"><b>Live</b><span>Built by diff.report from the local clone: base {m.base ? short(m.base) : '?'} ({fx.report.base.requested_ref ?? 'default branch'}), head {short(m.head)}. Reading it (and reading it again) stores the derived comparison and nothing else; no verdict you press here is sent.</span></p>
          : <p className="scnb"><b>Fixture</b><span>{fx.file}.json, written by B for tests. Not live data. Nothing you press here is sent or saved.</span></p>}
        {m.alert && (
          <div className="blk"><div className="m alert"><div className="al"><span className="runhead">Alert</span><span className="t-fine">why this reached you</span><St rune="cross" tone="bad">contradicts</St></div>
            <p>{m.alert.text}</p><div className="wh">{m.alert.where}</div>
            <p className="prov"><span className="pk">Raised by</span>{m.alert.raisedBy}<span className="pk">Result from</span>no verdict of yours is read yet (review fields: B.3)</p></div></div>
        )}
        {m.decisions && m.decisions.length > 0 && (
          <><h2 className="sh"><span className="runhead">What this change decides</span></h2>
            <ol className="purpose" style={{ listStyle: 'none' }}>{m.decisions.map((d) => (
              <li key={d.id}><a href={hashOf({ page: 'review', sel: fx.live ? selOf(fx.live.locator) : fx.id })} onClick={(e) => (e.preventDefault(), focusDec(d.id))}><span className="cn">{d.index}</span><span>{d.headline}</span><span className="t-fine">{d.importance}{d.counts.contradicts ? ' · contradicted' : ''}</span></a></li>))}</ol></>
        )}
        {m.noDecisions && <div className="blk"><div className="m">{m.noAnalyzers
          ? <Stmt s={{ register: 'unknown', word: 'unknown', rune: 'perthro', text: 'No decision is listed because no analyzer ran for this change yet, not because none was found. What follows is the raw accounting only. Missing: observations, impact, symbols, the decision and its test guarantee (B.2 and the analyzers of PR 3a).', quals: [] }} />
          : <Stmt s={{ register: 'unknown', word: 'unknown', rune: 'perthro', text: 'The analyzers ran and this report holds no decision.', quals: [] }} />}</div></div>}
        {m.decisions === null && <div className="blk"><div className="m"><Stmt s={{ register: 'unknown', word: 'unknown', rune: 'perthro', text: `${m.statusWords}. Anvil cannot say what changed, so nothing is listed and nothing is implied.`, quals: [] }} /></div></div>}
        {m.owed.length > 0 && (
          <div className="owed" role="group" aria-label="Refusals, independent of the current report">
            {m.withdrawn.filter((w) => w.owed).map((w) => <div key={w.id} style={{ padding: '6px 0' }}><St rune="ehwaz" tone="need">{w.id} · still owed</St><p style={{ margin: '4px 0 0', font: '15px/1.4 var(--ui)' }}>Refused by you ({w.owed?.actor}) · {w.owed?.at} · {w.owed?.reason}. The decision is withdrawn from the report (last state: {w.lastState}, {w.reason}). The refusal stays owed until you acknowledge the withdrawal. <span className="t-fine">Acknowledge: not served by the fixture.</span></p></div>)}
          </div>
        )}
        {m.decisions?.map((d) => <Decision key={d.id} fx={fx} d={d} m={m} />)}
        {m.unaddressed.length > 0 && (
          <><h2 className="dh"><span className="runhead">Unaddressed observations</span><span className="dt">Seen by an analyzer, cited by no decision</span></h2>
            {m.unaddressed.map((u) => <div key={u.id}><Stmt s={{ register: 'fact', word: 'observed', rune: 'struck-block', text: u.text, quals: [] }} />{u.evidence.map((e) => <Evidence key={e.key} fx={fx} e={e} id={u.id} />)}</div>)}</>
        )}
        {(m.unexplained.length > 0 || m.accounting) && m.decisions !== null && (
          <><h2 className="dh"><span className="runhead">Unexplained changes</span><span className="dt">{m.unexplained.length ? `${m.unexplained.length} block${m.unexplained.length > 1 ? 's' : ''} no decision explains in full` : 'Every changed block is cited'}</span></h2>
            {m.accounting && <p className="counts"><b>{m.accounting.lines.total} changed lines</b> · {m.accounting.lines.cited} cited by a decision · {m.accounting.lines.uncited} not cited · blocks: {m.accounting.blocks.explained} explained, {m.accounting.blocks.partial} partial, {m.accounting.blocks.unexplained} unexplained</p>}
            {m.noAnalyzers && m.unexplained.length > 0 && <p className="callout">Unexplained because nothing was run, not because nothing was found.</p>}
            {m.unexplained.map((u) => <Unexplained key={u.key} fx={fx} u={u} />)}
            {m.unexplained.length > 0 && <p className="hintl" style={{ marginTop: 8 }}>Ask about these lines, ask for a correction and examine: not served by {src(fx)}.</p>}</>
        )}
        {m.accounting && m.decisions !== null && <Mechanical m={m} />}
        {m.decisions !== null && <FullDiff fx={fx} />}
        {m.limits.length > 0 && <div className="callout">{m.limits.map((l) => l.text).join(' · ')}</div>}
        {m.reviewFieldsUnavailable && <p className="t-fine" style={{ marginTop: 18 }}>Review state (who decided, when, on which revision) is unavailable until B.3; absence here never means “not reviewed”.</p>}
      </div>
    </section>
  )
}

function DockRow({ fx, d, m }: { fx: Fixture; d: DecView; m: Model }) {
  useProofs()
  const open = proofs.count(fx.id, d.id, d.evidence)
  const g = gate(open, d.evidence.length, src(fx))
  const state = `${d.evidence.length ? `Evidence ${open} of ${d.evidence.length} open` : 'No evidence to open'}${g.opened ? '' : ' · Accept and Refuse wait for it'}`
  return (
    <div className="vd">
      <span className="vcell">
        <button type="button" className="vt" title={`${d.headline} (go to decision ${d.index})`} onClick={() => focusDec(d.id)}>Decision {d.index} of {d.of} · {d.headline}</button>
        <span className={`gate${g.opened ? ' ok' : ''}`}>{state}</span>
      </span>
      <span className="vrow">
        {m.verdicts.map((v) => <button key={v.id} type="button" disabled title={v.reason} className={`btn vbtn${v.id === 'accept' ? ' primary' : ''}`}>{v.label}</button>)}
        <button type="button" className="btn go" onClick={() => focusDec(d.id)}>Go to decision {d.index}</button>
      </span>
    </div>
  )
}

function Folio({ fx }: { fx: Fixture }) {
  const m = modelOf(fx)
  const n = m.decisions?.length ?? 0
  return (
    <div className="folio">
      <div className="hero">
        <div className="crumb"><span className="runhead"><Rune id="work" />Work</span><span className="t-meta">/ Review · {fx.live ? 'live' : 'fixture'}</span></div>
        <h1>Pull request #{m.pr}</h1>
        {fx.live && <p className="t-meta">{fx.label}</p>}
        <p className="stline"><span>{m.repo}</span><span>{m.statusWords}</span><span>{m.profile} profile</span><span>base <span className="mono">{short(m.base)}</span> → head <span className="mono">{short(m.head)}</span></span></p>
        <div className="ledger" aria-label="Checks, merge and review, apart">
          {m.ledger.map((l) => { const [r, t] = LSTATE[l.state]; return <div key={l.label} className="lrow"><span className="lb">{l.label}</span><span><St rune={r} tone={t}>{l.state === 'unknown' ? 'unknown' : l.state}</St></span><span className="dt">{l.text}</span></div> })}
        </div>
      </div>
      <Leaf fx={fx} m={m} />
      <div className="dock">
        {n > 0 && (
          <div className="leaf vbar" role="group" aria-label="Verdict, not wired">
            {n > DOCK_MAX
              ? <p className="hintl vhint">{n} decisions: Accept, Refuse and Ask are not wired ({src(fx)} serves no allowed_actions). Each decision keeps its verdict controls and their consequence under its evidence.</p>
              : m.decisions!.map((d) => <DockRow key={d.id} fx={fx} d={d} m={m} />)}
            {n === 1 && <p className="hintl vhint">Not wired: {src(fx)} serves no allowed_actions. The consequence of each verdict is written under its evidence.</p>}
          </div>
        )}
        <div className="mline"><span className="runhead">Merge authorisation</span><St rune="perthro" tone="calm">unknown</St><span className="dt">·</span><span>No merge verdict in {src(fx)}</span><span className="dt">· from the common A × B verdict · never a verdict</span></div>
      </div>
    </div>
  )
}

type Proof = { key: string; label: string; ev?: EvView; g?: DecView['guarantees'][number] }
/** The proofs the Inspect panel can step through for one decision (or unaddressed observation), in reading order. */
function proofList(m: Model, dec: string): { index: number | null; of: number; proofs: Proof[] } {
  const d = m.decisions?.find((x) => x.id === dec)
  if (d) return { index: d.index, of: d.of, proofs: [...d.evidence.map((e) => ({ key: e.key, label: e.claim, ev: e })), ...d.guarantees.map((g, i) => ({ key: `g${i}`, label: g.words, g }))] }
  const u = m.unaddressed.find((x) => x.id === dec)
  return { index: null, of: 0, proofs: (u?.evidence ?? []).map((e) => ({ key: e.key, label: e.claim, ev: e })) }
}

function Inspector({ fx, m }: { fx: Fixture; m: Model }) {
  const t = proofs.target()
  if (!t || t.fx !== fx.id) return null
  const { index, of, proofs: ps } = proofList(m, t.dec)
  const i = ps.findIndex((p) => p.key === t.key)
  const p = ps[i]
  if (!p) return null
  const to = (key: string) => proofs.inspect({ fx: fx.id, dec: t.dec, key })
  return (
    <aside className="ins" aria-label="Inspect" id="ins" tabIndex={-1} ref={(el) => { if (el && el.dataset.f !== '1') (el.dataset.f = '1', el.focus({ preventScroll: true })) }}>
      <div className="itabs">
        <span className="tt1">Inspect</span>
        <span className="t-fine">{index ? `decision ${index} of ${of} · ` : ''}proof {i + 1} of {ps.length}</span>
        <button className="wx" aria-label="Close the Inspect panel (Escape)" onClick={closeInspect}><Rune id="cross" /></button>
      </div>
      <div className="ib" key={`${t.dec}|${t.key}`}>
        {p.ev ? (
          <>
            <p className="runhead roleh">{p.ev.roleWord}</p>
            <p className="iclaim">{p.ev.claim}</p>
            <dl className="cite">
              <dt>File</dt><dd className="mono">{p.ev.path}</dd>
              <dt>Lines</dt><dd>{p.ev.range.start}–{p.ev.range.end}, {p.ev.side === 'old' ? 'before' : 'after'} side</dd>
              <dt>Revision</dt><dd className="mono">{short(p.ev.revision)}</dd>
              <dt>Standing</dt><dd>{p.ev.mark ? p.ev.mark.word : 'resolved reference, not a fact'}{p.ev.quals.length ? ` · ${p.ev.quals.join(' · ')}` : ''}</dd>
            </dl>
            <Code key={t.key} fx={fx} ev={p.ev} range={p.ev.range} ctx={6} />
          </>
        ) : p.g && (
          <>
            <p className="runhead roleh">Guarantee</p>
            <Seal kind={p.g.kind} result={p.g.result} words={p.g.words} />
            <p className="hintl" style={{ marginTop: 10 }}>The test or law itself is not shown; reading it needs the analyzers (B.2). Only the report&apos;s own words are shown.</p>
          </>
        )}
        <div className="istep">
          <button className="btn" disabled={i === 0} onClick={() => to(step(ps.map((x) => x.key), t.key, -1))}>← Previous<kbd>[</kbd></button>
          <button className="btn" disabled={i === ps.length - 1} onClick={() => to(step(ps.map((x) => x.key), t.key, 1))}>Next →<kbd>]</kbd></button>
          {index && <button className="btn quiet" onClick={() => { closeInspect(); focusDec(t.dec) }}>Back to decision {index}</button>}
        </div>
        <h3 className="sh"><span className="runhead">{index ? `Proofs of decision ${index}` : 'Proofs of this observation'}</span></h3>
        <ol className="plist">
          {ps.map((x, j) => <li key={x.key}><button aria-current={j === i ? 'true' : undefined} onClick={() => to(x.key)}><span className="cn">{j + 1}</span><span>{x.label}</span></button></li>)}
        </ol>
      </div>
    </aside>
  )
}

type LiveRow = { head: string; title: string } | undefined
/** What stands in for the leaf of a live pull request until (or unless) its report exists, and the "read again" gesture. */
function LiveNote({ loc, row, ls, answered }: { loc: string; row: LiveRow; ls: ReturnType<typeof live.get>; answered: boolean }) {
  const again = row && <button type="button" className="btn" onClick={() => void loadReport(loc, row.head, row.title)}>Read again</button>
  const block = (word: string, text: string, extra?: ReactNode) => (
    <div className="folio"><div className="hero">
      <div className="crumb"><span className="runhead"><Rune id="work" />Work</span><span className="t-meta">/ Review · live</span></div>
      <h1>{loc.replace('#', ' #')}</h1>
      <div className="blk"><div className="m"><Stmt s={{ register: 'unknown', word: 'unknown', rune: 'perthro', text, quals: [] }} label={word} />{extra}</div></div>
    </div></div>
  )
  if (!row) return block('not listed', answered ? 'This pull request is not in the current list or scope, so its head is not known. Nothing is read.' : 'Waiting for the pull request list. Nothing is read yet.')
  if (!ls || ls.kind === 'loading') return block('reading', 'Reading the report through diff.report from the local clone. Nothing is fetched.')
  if (ls.kind === 'down') return block('server', 'The server does not answer, so the report could not be read.', <p>{again}</p>)
  if (ls.kind === 'refused') return block('refused', ls.text, <p>{again}</p>)
  return ls.head === row.head ? null : (
    <p className="callout" role="status">The head moved since this report was built ({ls.head.slice(0, 8)} → {row.head.slice(0, 8)}). Read it again to follow it. {again}</p>
  )
}

export function ReviewG3(): ReactNode {
  const r = useRoute()
  const { envs, answered } = usePrSnapshots()
  const projects = useProjects()
  const [scope] = useScope()
  const opens = ENVIRONMENTS.map((e) => envs.find((x) => x.environment === e)?.open)
  useEffect(() => opens.forEach((open) => void open?.()), opens) // eslint-disable-line react-hooks/exhaustive-deps
  const rows = reviewRows(envs.flatMap((x) => x.state.list ?? []), scope, (p) => projects.data?.projects.find((q) => q.name === p)?.repos ?? [])
  useLive()
  const loc = locatorOfSel(r.sel)
  const row = loc ? rows.find((p) => p.locator === loc) : undefined
  const ls = loc ? live.get(loc) : undefined
  // explicit selection only: one diff.report per selected pull request, never repeated by a refresh
  useEffect(() => { if (loc && row && !live.get(loc)) void loadReport(loc, row.head, row.title) }, [loc, row?.head]) // eslint-disable-line react-hooks/exhaustive-deps
  const fx = loc ? (ls?.kind === 'ok' ? ls.fx : undefined) : FIXTURES.find((f) => f.id === r.sel)
  const picked = !!r.sel
  useProofs()
  const t = proofs.target()
  const insOpen = !!fx && t?.fx === fx.id
  useEffect(() => {
    if (!insOpen) return
    const onKey = (e: KeyboardEvent) => {
      if (e.defaultPrevented || e.metaKey || e.ctrlKey || e.altKey || (e.target as HTMLElement).closest?.('input, textarea, select, [contenteditable=true]')) return
      const tg = proofs.target()
      if (e.key === 'Escape') { e.preventDefault(); return closeInspect() }
      if ((e.key === '[' || e.key === ']') && tg && fx) {
        const keys = proofList(modelOf(fx), tg.dec).proofs.map((x) => x.key)
        const k = step(keys, tg.key, e.key === ']' ? 1 : -1)
        if (k !== tg.key) proofs.inspect({ ...tg, key: k })
      }
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [insOpen, fx])
  useEffect(() => { const tg = proofs.target(); if (tg && tg.fx !== fx?.id) (opener = null, proofs.inspect(null)) }, [fx])
  return (
    <div data-g3 data-sel={picked} data-ins={insOpen}>
      <nav className="lp" aria-label="Review list">
        <div className="lh"><span className="runhead"><span>Review</span><span className="t-fine">live and fixtures</span></span><span className="t-fine">A live pull request is read when you select it. Fixtures are reports written by B for tests.</span></div>
        <div className="lb2">
          <div className="gh"><span className="runhead">Live</span></div>
          {rows.map((p) => {
            const st = live.get(p.locator)
            const m = st?.kind === 'ok' ? modelOf(st.fx) : null
            return (
              <a key={`${p.environment}:${p.locator}`} className="li" href={hashOf({ page: 'review', sel: selOf(p.locator) })} aria-current={loc === p.locator ? 'true' : undefined}>
                <span className="t">{p.title}</span>
                <span className="r">{m ? (m.decisions ? `${m.decisions.length} dec.` : '—') : ''}</span>
                <span className="sub"><span>{p.locator.replace('#', ' #')}</span><span>{!st ? 'not read' : st.kind === 'ok' ? m!.status : st.kind === 'loading' ? 'reading…' : 'refused'}</span></span>
              </a>
            )
          })}
          {rows.length === 0 && <p className="t-fine" style={{ padding: '0 14px' }}>{!answered ? 'Reading the pull request list…' : envs.length === 0 ? 'No GitHub account is set (Environments), or the prs module is off: no live pull request to list.' : 'No pull request matches the scope.'} <a className="underline" href={hashOf({ page: 'review', m: 'live' })}>Open the old list</a>.</p>}
          <div className="gh"><span className="runhead">Fixtures</span></div>
          {FIXTURES.map((f) => {
            const m = modelOf(f)
            return (
              <a key={f.id} className="li" href={hashOf({ page: 'review', sel: f.id })} aria-current={fx?.id === f.id ? 'true' : undefined}>
                <span className="t">#{m.pr} · {f.label}</span>
                <span className="r">{m.decisions ? `${m.decisions.length} dec.` : '—'}</span>
                <span className="sub"><span>{m.repo}</span><span>{m.status}</span></span>
              </a>
            )
          })}
          <p className="t-fine" style={{ padding: '0 14px' }}><a className="underline" href={hashOf({ page: 'review', m: 'live' })}>Open the old list</a> (merge and checks).</p>
        </div>
      </nav>
      <div className="fr" ref={(el) => { if (el && fx) el.scrollTop = scrolls.get(fx.id) ?? 0 }} onScroll={(e) => fx && scrolls.set(fx.id, e.currentTarget.scrollTop)} key={fx?.id}>
        {picked && <button className="btn backb" onClick={() => go({ page: 'review' })}>Back to list</button>}
        {loc && <LiveNote loc={loc} row={row} ls={ls} answered={answered} />}
        {fx ? <Folio fx={fx} /> : !picked && <p className="empty">Pick a pull request or a fixture on the left to read its report by decision.</p>}
      </div>
      {fx && insOpen && <Inspector fx={fx} m={modelOf(fx)} />}
    </div>
  )
}
