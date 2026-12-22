// Laws tab (ST-205): one page per rule, G3 Lamp-lit desk. Logic: ../laws.ts and ../lawMode.ts.
import { useCallback, useEffect, useReducer, useRef, useState } from 'react'
import '../g3.css'
import { isUnknown, strings, type Result } from '../api.ts'
import { clockText } from '../card.ts'
import { linesOf, rulesOf, segments, shown } from '../lawMode.ts'
import { bindResults, COMPILE, compileInput, dayOf, findingsLine, findingsOf, lockLine, pickOf, resolutionTable, resultOf, STATUS, statusInput, toDomains, VERIFY, verdictBadge, verifyInput, verifyReduce, type Diag, type Domain, type Verdict } from '../laws.ts'
import { Rune } from '../marks.tsx'
import { hashOf, useRoute } from '../route.ts'
import { inScope, useScope } from '../scope.ts'
import { useProjects, useRead, useStore } from '../store.tsx'
import { Badge, Card, Empty, Loading, PageHead, Unoffered } from '../ui.tsx'

const TONE = { ok: 'bg-success/10 text-success ring-1 ring-success/40', bad: 'bg-error/10 text-error ring-1 ring-error/40', warn: 'bg-attention/10 text-attention ring-1 ring-attention/40' }

function Verdicts({ rows }: { rows: Verdict[] }) {
  if (!rows.length) return <p className="text-xs text-soft">No verdict yet.</p>
  return (
    <div className="flex flex-wrap items-center gap-1.5">
      {rows.map((v) => { const b = verdictBadge(v); return <span key={v.id} title={v.detail || undefined}><Badge className={TONE[b.tone]}>{v.id} {b.label}</Badge></span> })}
      <span className="text-xs text-soft">{dayOf(rows[0].at)}{rows[0].head && ` at ${rows[0].head.slice(0, 7)}`}</span>
    </div>
  )
}

/** The rules and verdicts of a repo on the story and project pages. */
export function RulesCard({ repo }: { repo: string }) {
  const { can } = useStore()
  const real = can([STATUS]).real
  const r = useRead(STATUS, statusInput(repo), real)
  const domains = real && r?.ok ? toDomains(r.data) : null
  if (!domains || !domains.length) return null
  return (
    <Card className="space-y-2 p-4">
      <h2 className="font-medium">Rules and verdicts</h2>
      {domains.map((d) => (
        <div key={d.domain} className="space-y-1">
          <p className="text-[13px] font-medium">{shown(d.domain)} <span className="font-normal text-soft">{lockLine(d)}</span></p>
          <Verdicts rows={d.verdicts} />
        </div>
      ))}
    </Card>
  )
}

const CLOSED = 'Open the Touch ID window first.'
const BUSY = 'Another action is running: try again when it ends.'
/** An answer is dated: the laws may change after it. A lost one is not an answer. */
const dated = (x: Result, lines: string[]) => [`${isUnknown(x) ? 'Stopped waiting at' : 'Answer of'} ${clockText(Date.now())}`, ...lines]

/** Compile (check) and Verify of one repo; Verify runs in the background (one at a time). */
function Actions({ repo }: { repo: string }) {
  const { run, presence } = useStore()
  const [v, dispatch] = useReducer(verifyReduce, { s: 'idle' })
  const [said, setSaid] = useState<string[]>([])
  const open = !!presence?.open
  const compile = () =>
    void run(COMPILE, compileInput(repo)).then((x) => {
      const says = x?.ok ? strings(x.data, 'diagnostics') : []
      setSaid(x === null ? [BUSY] : dated(x, !x.ok ? x.message.split('\n') : says.length ? ['Compiled. The compiler says:', ...says] : ['Compiled, no finding.']))
    })
  const verify = () => {
    if (v.s === 'running') return
    dispatch({ t: 'start' })
    void run(VERIFY, verifyInput(repo)).then((x) => dispatch(x === null ? { t: 'finish', ok: false, lines: [BUSY] } : { t: 'finish', ok: x.ok, lines: dated(x, x.ok ? [...strings(x.data, 'verdicts'), ...strings(x.data, 'diagnostics')] : x.message.split('\n')) }))
  }
  return (
    <div className="acts">
      <p>
        <button type="button" className="btn" disabled={!open} onClick={compile}>Compile (check)</button>
        <button type="button" className="btn" disabled={!open || v.s === 'running'} onClick={verify}>Verify</button>
      </p>
      <p className="t-fine">Both act on the main checkout of this repository.</p>
      {!open && <p className="t-fine">{CLOSED}</p>}
      {said.length > 0 && <ul role="status" className="t-fine">{said.map((l, i) => <li key={i}>{shown(l)}</li>)}</ul>}
      {v.s === 'running' && <p role="status" className="t-fine">Verify running in the background</p>}
      {(v.s === 'done' || v.s === 'failed') && (
        <div role="status">
          <ul>{v.lines.map((l, i) => <li key={i} className="t-fine">{shown(l)}</li>)}</ul>
          <button type="button" className="btn quiet" onClick={() => dispatch({ t: 'reset' })}>Clear</button>
        </div>
      )}
    </div>
  )
}

type Open = { repo: string; domain: string; id: string }

/** The rules of one repository in the list; reads its laws and hands the answer up. */
function RepoLaws({ repo, open, onRead }: { repo: string; open: Open | null; onRead: (repo: string, r: Result) => void }) {
  const r = useRead(STATUS, statusInput(repo))
  useEffect(() => {
    if (r) onRead(repo, r)
  }, [repo, r, onRead])
  const domains = r?.ok ? toDomains(r.data) : []
  const current = (domain: string, id: string) => (open?.repo === repo && open.domain === domain && open.id === id ? 'true' : undefined)
  const link = (domain: string, id: string) => hashOf({ page: 'laws', g: repo, sel: `${domain}/${id}` })
  return (
    <section aria-label={`Laws of ${repo}`}>
      <div className="gh">
        <h3 className="runhead">{shown(repo.split('/').filter(Boolean).pop() ?? repo)}</h3>
        <p className="t-fine">{shown(repo)}</p>
      </div>
      <Actions repo={repo} />
      {!r ? <p className="note">Reading the laws of this repository…</p> : !r.ok ? <p className="note">{shown(r.message)}</p> : !domains.length && <p className="note">No law in this repository.</p>}
      {domains.map((d) => {
        const lines = linesOf(d.law)
        const rules = rulesOf(lines)
        const bound = bindResults(rules, d.verdicts)
        const n = findingsOf(d, lines).all.length
        return (
          <div key={d.domain}>
            <a className="file" href={link(d.domain, '')} aria-current={current(d.domain, '')}>
              <span className="mono">{shown(d.domain)}.law</span>
              <span className="t-fine">{n} {n === 1 ? 'finding' : 'findings'}</span>
              {!rules.length && <span className="t-fine">No rule in this law.</span>}
            </a>
            {rules.map((x) => {
              const v = bound.of(x.id)
              const { mark } = resultOf(v)
              return (
                <a key={x.start} className="li" href={link(d.domain, x.id)} aria-current={current(d.domain, x.id)}>
                  {current(d.domain, x.id) && <i className="bar" />}
                  <span className="num">{x.id}</span>
                  <span className="t">{shown(x.title)}</span>
                  <span className="sub"><span className={`st ${mark.shape === 'broken' ? 'bad' : 'calm'}`}><Rune id={mark.shape} />{bound.why(x.id) || (v ? verdictBadge(v).label.toLowerCase() : 'no result')}</span></span>
                </a>
              )
            })}
          </div>
        )
      })}
    </section>
  )
}

const Head = ({ children }: { children: string }) => <h2 className="sh"><span className="runhead">{children}</span></h2>
const where = (x: Diag) => `line ${x.line}, column ${x.col}`

/** The rule (or whole file) asked, and the source beside it. */
function Rule({ repo, d, id }: { repo: string; d: Domain; id: string }) {
  const lines = linesOf(d.law)
  const rules = rulesOf(lines)
  const mine = rules.filter((x) => x.id === id)
  const bound = bindResults(rules, d.verdicts)
  const v = id ? bound.of(id) : null
  const result = resultOf(v)
  const found = findingsOf(d, lines)
  const names = resolutionTable(d)
  const file = `laws/${shown(d.domain)}.law`
  const why = bound.why(id)
  const code = useRef<HTMLDivElement>(null)
  const title = useRef<HTMLHeadingElement>(null)
  useEffect(() => { // wide: the source shows the rule; narrow: the page replaces the list and starts at its title
    const box = code.current
    const first = box?.querySelector('.hit')
    if (!matchMedia('(min-width: 901px)').matches) {
      title.current?.closest('main')?.scrollTo(0, 0)
      title.current?.focus({ preventScroll: true })
    } else if (box && first) box.scrollTop += first.getBoundingClientRect().top - box.getBoundingClientRect().top - 48
  }, [])
  const toLine = (n: number) => code.current?.querySelector<HTMLElement>(`[data-line="${n}"]`)?.focus()
  return (
    <>
      <div className="fr">
        <div className="folio leaf">
          <a className="btn backb" href={hashOf({ page: 'laws' })}>All rules</a>
          <header className="hero">
            <p className="crumb"><span>{shown(repo)}</span><span>{file}</span></p>
            <h1 ref={title} tabIndex={-1}>{id ? <><span>{id}</span> {shown(mine[0]?.title ?? '')}</> : shown(d.domain)}</h1>
            <p className="stline"><span>{lockLine(d)}</span></p>
          </header>
          {why && <p className="warn">{why === 'id used twice' ? 'This id is used twice in this law: no result can be attached to it.' : 'Several results carry this id: none can be attached to it.'}</p>}
          {id && !why && (
            <div className="blk">
              <p className={`seal ${result.mark.shape}`}><span className="stamp"><Rune id={result.mark.shape} /></span><span>{result.words}</span></p>
              {v?.detail && <p className="detail">{v.detail}</p>}
            </div>
          )}
          {found.oldSpec && <p className="warn">The compiled spec is older than this law</p>}
          <div className="blk finds">
            <Head>Findings in the whole file</Head>
            <p className="t-meta">{findingsLine(found.all)}</p>
            <ul>
              {[...found.on].flatMap(([n, ds]) => ds.map((x, i) => (
                <li key={`${n}.${i}`}>
                  <button type="button" onClick={() => toLine(n)}><Rune id="cross" /><span><b>{where(x)}</b> · <span className="mono">{x.code}</span> · {x.message}</span></button>
                </li>
              )))}
              {found.outside.map(({ d: x, why }, i) => (
                <li key={i} className="out"><Rune id="cross" /><span><span className="mono">{x.code}</span> · {x.message} ({why})</span></li>
              ))}
            </ul>
          </div>
          {names.length > 0 && (
            <div className="blk">
              <Head>Names the compiler could not resolve</Head>
              <ul>{names.map((x, i) => <li key={i} className="entry"><span className="t-fine">{where(x)}</span> · <span className="mono">{x.code}</span> · {x.message}</li>)}</ul>
            </div>
          )}
          {bound.loose.length > 0 && (
            <div className="blk">
              <Head>Results attached to no rule</Head>
              <ul>{bound.loose.map((x, i) => <li key={i} className="entry"><span className="mono">{x.id}</span> {resultOf(x).words} <span className="t-fine">{x.detail}</span></li>)}</ul>
            </div>
          )}
          {d.spec ? (
            <details className="blk">
              <summary>Compiled spec</summary>
              <p className="t-fine">Generated by the compiler</p>
              <pre className="code spec">{linesOf(d.spec).map(shown).join('\n')}</pre>
            </details>
          ) : <p className="t-meta">No spec is generated yet.</p>}
        </div>
      </div>
      <section className="src" aria-label={file}>
        <h2 className="runhead">{file}</h2>
        <div className="code" ref={code} tabIndex={0}>
          {lines.map((text, i) => {
            const n = i + 1
            const here = found.on.get(n)
            return (
              <div key={n} className="row">
                <div className={`ln${mine.some((x) => n >= x.start && n <= x.end) ? ' hit' : ''}${here ? ' flagged' : ''}`} data-line={n} tabIndex={-1}>
                  <span className="n">{n}</span>
                  <span className="sg">{here && <Rune id="cross" />}</span>
                  <span className="tx">{segments(text).map((s, j) => (s.cls ? <span key={j} className={`k-${s.cls}`}>{s.text}</span> : s.text))}</span>
                </div>
                {here && <div className="fnd">{here.map((x, j) => <p key={j}><Rune id="cross" /><span><span className="mono">{x.code}</span> · {x.message}</span></p>)}</div>}
              </div>
            )
          })}
        </div>
      </section>
    </>
  )
}

/** The Laws tab: every repo of the projects in the global scope. */
export function Laws() {
  const [scope] = useScope()
  const pr = useProjects()
  const { can } = useStore()
  const route = useRoute()
  const left = useRef<string | null>(null)
  useEffect(() => { // back from a rule: the list is where it was
    if (!route.sel && left.current) document.querySelector<HTMLElement>(`.lp a[href="${CSS.escape(left.current)}"]`)?.focus()
    left.current = route.sel ? hashOf({ page: 'laws', g: route.g, sel: route.sel }) : null
  }, [route.g, route.sel])
  const [answers, setAnswers] = useState<Record<string, Result>>({})
  const onRead = useCallback((repo: string, r: Result) => setAnswers((a) => ({ ...a, [repo]: r })), [])
  const repos = [...new Set((pr.data?.projects ?? []).filter((p) => inScope(scope, { env: p.environment, project: p.name })).flatMap((p) => p.repos).filter((r) => r.startsWith('/')))]
  const offered = can([STATUS]).real
  if (!offered || !pr.data || !repos.length)
    return (
      <div className="space-y-6">
        <PageHead title="Laws" sub="The laws of the repositories in scope, and the results recorded for them." />
        {!offered ? <Unoffered what="Laws cannot be read" action={STATUS} /> : !pr.data ? <Loading /> : <Empty title="No repository in this scope" />}
      </div>
    )
  const reads = repos.flatMap((repo) => (answers[repo]?.ok ? [{ repo, domains: toDomains(answers[repo].data) }] : []))
  const picked = pickOf(route.g, route.sel, reads, repos.filter((r) => answers[r]?.ok === false))
  const pending = repos.some((r) => (!route.g || r === route.g) && !answers[r])
  const open = !pending && picked && !('say' in picked) ? picked : null
  const d = open && reads.find((x) => x.repo === open.repo)?.domains.find((x) => x.domain === open.domain)
  return (
    <div data-g3 data-sel={!!d} className="laws">
      <div className="lp">
        <div className="lh"><h2>Laws</h2></div>
        <div className="lb2">
          {picked && 'say' in picked && !pending && <p role="status" className="say">{shown(picked.say)}</p>}
          {repos.map((r) => <RepoLaws key={r} repo={r} open={open} onRead={onRead} />)}
        </div>
      </div>
      {open && d ? <Rule key={`${open.repo} ${open.domain}/${open.id}`} repo={open.repo} d={d} id={open.id} />
        : <div className="fr none"><div className="empty"><p className="et">{route.sel && pending ? 'Reading the laws…' : 'Choose a rule'}</p></div></div>}
    </div>
  )
}
