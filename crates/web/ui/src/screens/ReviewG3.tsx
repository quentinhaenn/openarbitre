// Review by decision on B's fixtures (C.3, G3 Lamp-lit desk): list, one leaf per pull request, evidence in place, verdict dock. Fixtures only: nothing is sent.
import { useState, type ReactNode } from 'react'
import '../g3.css'
import { expand, pick, windowOf, type Excerpt } from '../excerpt.ts'
import { FIXTURES, type Fixture } from '../fixtures/index.ts'
import { hallmarkOf } from '../hallmark.ts'
import { Rune } from '../marks.tsx'
import { buildModel, type DecView, type EvView, type Model, type StmtView, type UnxView } from '../renderDecision.ts'
import { go, hashOf, useRoute } from '../route.ts'

const short = (h: string) => h.slice(0, 8)
const opened = new Map<string, boolean>() // evidence opened, kept while the page lives (return without losing context)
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

function Code({ fx, ev, range }: { fx: Fixture; ev: { side: string; path: string }; range: { start: number; end: number } }) {
  const [x, setX] = useState<Excerpt | null>(() => pick(fx.windows, ev.side, ev.path, range, 2))
  if (!x) return <p className="hintl">The text of this excerpt is not in the fixture (lines {range.start}–{range.end} of {ev.path}, {ev.side} side). Reading it live needs diff.excerpt (B.1 wiring).</p>
  const w = windowOf(fx.windows, x)
  const sign = { add: '+', del: '−', ctx: ' ' }
  return (
    <div className="code" role="group" aria-label={`${x.path} lines ${x.range.start} to ${x.range.end}, ${x.side} side`}>
      <div className="head"><span>{x.path} · {x.side === 'old' ? 'before' : 'after'} · l.{x.range.start}–{x.range.end}</span><span>fixture text from git</span></div>
      <button className="more" disabled={!x.canUp} onClick={() => setX(expand(x, w, 'up'))}>↑ 5 more lines</button>
      {x.rows.map((r) => <div key={r.n} className={`ln ${r.kind}${r.hit ? ' hit' : ''}`}><span className="n">{r.n}</span><span className="sg">{sign[r.kind]}</span><span className="tx">{r.text}</span></div>)}
      <button className="more" disabled={!x.canDown} onClick={() => setX(expand(x, w, 'down'))}>↓ 5 more lines</button>
    </div>
  )
}

function Evidence({ fx, e, id }: { fx: Fixture; e: EvView; id: string }) {
  const key = `${fx.id}|${id}|${e.key}`
  const [open, setOpen] = useState(() => opened.get(key) ?? e.role === 'contradicts')
  const toggle = () => (opened.set(key, !open), setOpen(!open))
  return (
    <div className={`ev ${e.role}`}>
      <button className="evb" aria-expanded={open} onClick={toggle}>
        <span className="st calm">{e.role === 'contradicts' ? <Rune id="cross" /> : null}{e.roleWord}</span>
        <span>
          <span className="claim">{e.claim}</span>
          <span className="q">{e.mark ? e.mark.word : 'resolved reference, not a fact'} · {e.quals.join(' · ')} · {e.path} l.{e.range.start}–{e.range.end}</span>
        </span>
      </button>
      {open && <Code fx={fx} ev={e} range={e.range} />}
    </div>
  )
}

function Decision({ fx, d, m }: { fx: Fixture; d: DecView; m: Model }) {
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
        <div className="eh"><span className="runhead">Evidence</span><span className="t-fine">{d.counts.excerpts} excerpts{d.counts.contradicts ? `, ${d.counts.contradicts} contradicts` : ''} · {d.counts.checks} check{d.counts.checks === 1 ? '' : 's'}</span></div>
        {d.evidence.length ? d.evidence.map((e) => <Evidence key={e.key} fx={fx} e={e} id={d.id} />) : <p className="t-meta">No evidence attached to this decision.</p>}
        {d.guarantees.length > 0 && <ul style={{ listStyle: 'none', padding: 0, margin: '10px 0 0', display: 'grid', gap: 6 }}>{d.guarantees.map((g) => <li key={g.words}><Seal kind={g.kind} result={g.result} words={g.words} /></li>)}</ul>}
        <p className="t-fine" style={{ marginTop: 8 }}>{d.reviewWords}</p>
      </div>
      <div className="evd">
        <div className="eh"><span className="runhead">Verdict on this decision</span><span className="t-fine">decision {d.index} of {d.of} · not wired</span></div>
        {m.verdicts.map((v) => <div key={v.id} className="vcons"><b>{v.label}</b><span className="t-meta">{v.consequence}</span></div>)}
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
      <p className="claim" style={{ margin: 0, font: '16px/1.4 var(--read)' }}>{u.path ?? 'path not in this fixture'} · <span className="mono">{u.state === 'partial' ? 'uncited lines' : 'lines'} {u.lines.map((l) => `${l.side} ${l.line}`).join(', ') || '—'}</span></p>
      {u.path && ls.length > 0 && <Code fx={fx} ev={{ side, path: u.path }} range={{ start: Math.min(...ls), end: Math.max(...ls) }} />}
    </div>
  )
}

function Leaf({ fx, m }: { fx: Fixture; m: Model }) {
  const go1 = (id: string) => { const el = document.getElementById(`dec-${id}`); el?.scrollIntoView({ block: 'start' }); el?.focus({ preventScroll: true }) }
  return (
    <section className="leaf" aria-label={`Review of pull request ${m.pr}`}>
      <div className="rh"><span className="runhead">PR #{m.pr} · {m.repo}</span><span className="rr">head <span className="mono">{short(m.head)}</span></span></div>
      <div className="lf">
        <p className="scnb"><b>Fixture</b><span>{fx.file}.json, written by B for tests. Not live data. Nothing you press here is sent or saved.</span></p>
        {m.alert && (
          <div className="blk"><div className="m alert"><div className="al"><span className="runhead">Alert</span><span className="t-fine">why this reached you</span><St rune="cross" tone="bad">contradicts</St></div>
            <p>{m.alert.text}</p><div className="wh">{m.alert.where}</div>
            <p className="prov"><span className="pk">Raised by</span>{m.alert.raisedBy}<span className="pk">Result from</span>no verdict of yours is read yet (review fields: B.3)</p></div></div>
        )}
        {m.decisions && m.decisions.length > 0 && (
          <><h2 className="sh"><span className="runhead">What this change decides</span></h2>
            <ol className="purpose" style={{ listStyle: 'none' }}>{m.decisions.map((d) => (
              <li key={d.id}><a href={hashOf({ page: 'review', sel: fx.id })} onClick={(e) => (e.preventDefault(), go1(d.id))}><span className="cn">{d.index}</span><span>{d.headline}</span><span className="t-fine">{d.importance}{d.counts.contradicts ? ' · contradicted' : ''}</span></a></li>))}</ol></>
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
            {m.unexplained.length > 0 && <p className="hintl" style={{ marginTop: 8 }}>Ask about these lines, ask for a correction and examine: not served by the fixture.</p>}</>
        )}
        {m.limits.length > 0 && <div className="callout">{m.limits.map((l) => l.text).join(' · ')}</div>}
        {m.reviewFieldsUnavailable && <p className="t-fine" style={{ marginTop: 18 }}>Review state (who decided, when, on which revision) is unavailable until B.3; absence here never means “not reviewed”.</p>}
      </div>
    </section>
  )
}

function Folio({ fx }: { fx: Fixture }) {
  const m = buildModel(fx.report, fx.comparison)
  const n = m.decisions?.length ?? 0
  return (
    <div className="folio">
      <div className="hero">
        <div className="crumb"><span className="runhead"><Rune id="work" />Work</span><span className="t-meta">/ Review · fixture</span></div>
        <h1>Pull request #{m.pr}</h1>
        <p className="stline"><span>{m.repo}</span><span>{m.statusWords}</span><span>{m.profile} profile</span><span>base <span className="mono">{short(m.base)}</span> → head <span className="mono">{short(m.head)}</span></span></p>
        <div className="ledger" aria-label="Checks, merge and review, apart">
          {m.ledger.map((l) => { const [r, t] = LSTATE[l.state]; return <div key={l.label} className="lrow"><span className="lb">{l.label}</span><span><St rune={r} tone={t}>{l.state === 'unknown' ? 'unknown' : l.state}</St></span><span className="dt">{l.text}</span></div> })}
        </div>
      </div>
      <Leaf fx={fx} m={m} />
      <div className="dock">
        {n > 0 && (
          <div className="leaf vbar" role="group" aria-label="Verdict, not wired">
            {m.decisions!.length === 1 ? m.decisions!.map((d) => (
              <div key={d.id} className="vd">
                <span className="vt">Decision 1 of 1 · {d.headline.length > 60 ? `${d.headline.slice(0, 59)}…` : d.headline}</span>
                <span className="vrow">{m.verdicts.map((v) => <button key={v.id} type="button" disabled title={v.reason} className="btn">{v.label}</button>)}</span>
              </div>
            )) : <div className="vd"><span className="vt">{n} decisions · one verdict each, under its evidence</span><span className="vrow">{m.decisions!.map((d) => <button key={d.id} type="button" className="btn" onClick={() => { const el = document.getElementById(`dec-${d.id}`); el?.scrollIntoView({ block: 'start' }); el?.focus({ preventScroll: true }) }}>Go to decision {d.index}</button>)}</span></div>}
            <p className="hintl vhint">Not wired: a fixture serves no allowed_actions. The consequence of each verdict is written above.</p>
          </div>
        )}
        <div className="mline"><span className="runhead">Merge authorisation</span><St rune="perthro" tone="calm">unknown</St><span className="dt">·</span><span>No merge verdict in the fixture</span><span className="dt">· from the common A × B verdict · never a verdict</span></div>
      </div>
    </div>
  )
}

export function ReviewG3(): ReactNode {
  const r = useRoute()
  const fx = FIXTURES.find((f) => f.id === r.sel)
  const model = (f: Fixture) => buildModel(f.report, f.comparison)
  return (
    <div data-g3 data-sel={!!fx}>
      <nav className="lp" aria-label="Review list">
        <div className="lh"><span className="runhead"><span>Review</span><span className="t-fine">fixtures</span></span><span className="t-fine">Reports written by B for tests. Not live pull requests.</span></div>
        <div className="lb2">
          <div className="gh"><span className="runhead">Fixtures</span></div>
          {FIXTURES.map((f) => {
            const m = model(f)
            return (
              <a key={f.id} className="li" href={hashOf({ page: 'review', sel: f.id })} aria-current={fx?.id === f.id ? 'true' : undefined}>
                <span className="t">#{m.pr} · {f.label}</span>
                <span className="r">{m.decisions ? `${m.decisions.length} dec.` : '—'}</span>
                <span className="sub"><span>{m.repo}</span><span>{m.status}</span></span>
              </a>
            )
          })}
          <div className="gh"><span className="runhead">Live</span></div>
          <p className="t-fine" style={{ padding: '0 14px' }}>Live pull requests are not read by decision yet (wiring: B.3). <a className="underline" href={hashOf({ page: 'review', m: 'live' })}>Open the old list</a>.</p>
        </div>
      </nav>
      <div className="fr" ref={(el) => { if (el && fx) el.scrollTop = scrolls.get(fx.id) ?? 0 }} onScroll={(e) => fx && scrolls.set(fx.id, e.currentTarget.scrollTop)} key={fx?.id}>
        {fx ? (
          <>
            <button className="btn backb" onClick={() => go({ page: 'review' })}>Back to list</button>
            <Folio fx={fx} />
          </>
        ) : <p className="empty">Pick a fixture on the left to read its report by decision.</p>}
      </div>
    </div>
  )
}
