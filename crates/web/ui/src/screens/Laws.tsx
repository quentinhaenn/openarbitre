// Laws tab (ST-174): per repo and domain, the `.law` with its diagnostics, name table, model check, lock and verdicts. Logic: ../laws.ts.
import { useReducer, useState } from 'react'
import { strings } from '../api.ts'
import { COMPILE, compileInput, lawLines, lockLine, modelCheck, resolutionTable, STATUS, statusInput, toDomains, VERIFY, verdictBadge, verifyInput, verifyLines, verifyReduce, type Diag, type Domain, type Verdict, type VerifyBadge } from '../laws.ts'
import { inScope, useScope } from '../scope.ts'
import { useProjects, useRead, useStore } from '../store.tsx'
import { Badge, Button, Card, CardHead, Empty, Loading, PageHead, Unoffered } from '../ui.tsx'

const TONE = { ok: 'bg-success/10 text-success ring-1 ring-success/40', bad: 'bg-error/10 text-error ring-1 ring-error/40', warn: 'bg-attention/10 text-attention ring-1 ring-attention/40' }

/** The domains of `law.status` for one repo; `null` until read or when the server lacks the action. */
function useDomains(repo: string): Domain[] | null {
  const { can } = useStore()
  const real = can([STATUS]).real
  const r = useRead(STATUS, statusInput(repo), real)
  return real && r?.ok ? toDomains(r.data) : null
}

const VerdictBadge = ({ id, verdict, detail, stale }: { id: string; verdict: string; detail?: string; stale?: boolean }) => {
  const b = verdictBadge(verdict, stale)
  return <span title={detail || undefined}><Badge className={TONE[b.tone]}>{id} {b.label}</Badge></span>
}

const day = (secs: number) => new Date(secs * 1000).toISOString().slice(0, 10)

function Verdicts({ rows }: { rows: Verdict[] }) {
  if (!rows.length) return <p className="text-xs text-soft">No verdict yet.</p>
  return (
    <div className="flex flex-wrap items-center gap-1.5">
      {rows.map((v) => <VerdictBadge key={v.id} id={v.id} verdict={v.verdict} detail={v.detail} stale={v.stale} />)}
      <span className="text-xs text-soft">{day(rows[0].at)}{rows[0].head && ` at ${rows[0].head.slice(0, 7)}`}</span>
    </div>
  )
}

/** The rules and verdicts of a repo on the story page. */
export function RulesCard({ repo }: { repo: string }) {
  const domains = useDomains(repo)
  if (!domains || !domains.length) return null
  return (
    <Card className="space-y-2 p-4">
      <h2 className="font-medium">Rules and verdicts</h2>
      {domains.map((d) => (
        <div key={d.domain} className="space-y-1">
          <p className="text-[13px] font-medium">{d.domain} <span className="font-normal text-soft">{lockLine(d)}</span></p>
          <Verdicts rows={d.verdicts} />
        </div>
      ))}
    </Card>
  )
}

const DiagLine = ({ d }: { d: Diag }) => <span className="text-error">{d.file.endsWith('.spec') && `${d.file}:`}{d.line}:{d.col} {d.code}: {d.message}</span>

function LawText({ d }: { d: Domain }) {
  const { lines, unplaced } = lawLines(d)
  return (
    <div className="space-y-1">
      <pre className="overflow-auto rounded bg-page p-2 font-mono text-xs">
        {lines.map((l) => (
          <span key={l.n} className="block">
            <span className="mr-3 inline-block w-6 text-right text-soft">{l.n}</span>{l.text}
            {l.diags.map((x, i) => <span key={i} className="block pl-9"><DiagLine d={x} /></span>)}
          </span>
        ))}
      </pre>
      {unplaced.length > 0 && <ul className="text-xs">{unplaced.map((x, i) => <li key={i}><DiagLine d={x} /></li>)}</ul>}
    </div>
  )
}

function DomainCard({ d }: { d: Domain }) {
  const names = resolutionTable(d)
  const mc = modelCheck(d)
  return (
    <Card className="space-y-3 p-4">
      <div className="flex items-center justify-between gap-3">
        <h3 className="font-medium">{d.domain}</h3>
        <span className="text-xs text-soft">{lockLine(d)}</span>
      </div>
      <LawText d={d} />
      <div>
        <p className="text-xs font-medium text-ink">Name resolution</p>
        {names.length ? (
          <table className="w-full text-left text-xs">
            <thead><tr>{['Line', 'Code', 'Message'].map((h) => <th key={h} scope="col" className="py-1 pr-3 font-medium">{h}</th>)}</tr></thead>
            <tbody>{names.map((x, i) => <tr key={i} className="border-t border-line"><td className="py-1 pr-3">{x.line}:{x.col}</td><td className="py-1 pr-3">{x.code}</td><td className="py-1">{x.message}</td></tr>)}</tbody>
          </table>
        ) : <p className="text-xs text-soft">Every name resolves.</p>}
      </div>
      <div>
        <p className="text-xs font-medium text-ink">Model check: {mc.state}</p>
        {mc.diags.map((x, i) => <p key={i} className="text-xs"><DiagLine d={x} /></p>)}
      </div>
      <Verdicts rows={d.verdicts} />
    </Card>
  )
}

const CLOSED = 'Open the Touch ID window first.'

/** Compile (check) and Verify of one repo; Verify runs in the background (one at a time). */
function Actions({ repo }: { repo: string }) {
  const { run, presence } = useStore()
  const [v, dispatch] = useReducer(verifyReduce, { s: 'idle' })
  const [said, setSaid] = useState<string[]>([])
  const [badges, setBadges] = useState<VerifyBadge[]>([])
  const open = !!presence?.open
  const compile = () =>
    void run(COMPILE, compileInput(repo)).then((x) => setSaid(x === null ? [CLOSED] : x.ok ? ['Compiled, no problem found.', ...strings(x.data, 'diagnostics')] : x.message.split('\n')))
  const verify = () => {
    if (v.s === 'running') return
    dispatch({ t: 'start' })
    void run(VERIFY, verifyInput(repo)).then((x) => {
      const said = x === null ? { badges: [], lines: [CLOSED] } : verifyLines(x)
      setBadges(said.badges)
      dispatch({ t: 'finish', ok: !!x?.ok, lines: said.lines })
    })
  }
  return (
    <div className="space-y-2">
      <div className="flex items-center gap-2">
        <Button disabled={!open} onClick={compile}>Compile (check)</Button>
        <Button disabled={!open || v.s === 'running'} onClick={verify}>Verify</Button>
        {!open && <span className="text-xs text-attention">{CLOSED}</span>}
        {v.s === 'running' && <span role="status" className="text-xs text-soft">Verify running in the background</span>}
      </div>
      {said.length > 0 && <ul role="status" className="text-xs text-ink">{said.map((l, i) => <li key={i}>{l}</li>)}</ul>}
      {(v.s === 'done' || v.s === 'failed') && (
        <div className="flex flex-wrap gap-1.5" role="status">
          {badges.map((b) => <VerdictBadge key={b.id} {...b} />)}
          {v.lines.map((l, i) => <span key={i} className="w-full text-xs text-error">{l}</span>)}
          <Button size="sm" v="ghost" onClick={() => dispatch({ t: 'reset' })}>Clear</Button>
        </div>
      )}
    </div>
  )
}

function RepoLaws({ repo }: { repo: string }) {
  const domains = useDomains(repo)
  return (
    <section aria-label={`Laws of ${repo}`} className="space-y-3">
      <CardHead title={repo} right={<Actions repo={repo} />} />
      {!domains ? <Loading /> : domains.length ? domains.map((d) => <DomainCard key={d.domain} d={d} />) : <Empty title="No law in this repository" />}
    </section>
  )
}

/** The Laws tab: every repo of the projects in the global scope. */
export function Laws() {
  const [scope] = useScope()
  const pr = useProjects()
  const { can } = useStore()
  const repos = [...new Set((pr.data?.projects ?? []).filter((p) => inScope(scope, { env: p.environment, project: p.name })).flatMap((p) => p.repos).filter((r) => r.startsWith('/')))]
  return (
    <div className="space-y-6">
      <PageHead title="Laws" sub="The laws of the repositories in scope, and whether they hold." />
      {!can([STATUS]).real ? <Unoffered what="Laws cannot be read" action={STATUS} /> : !pr.data ? <Loading /> : !repos.length ? <Empty title="No repository in this scope" /> : repos.map((r) => <RepoLaws key={r} repo={r} />)}
    </div>
  )
}
