// Pull requests for you (frames 05a to 05c): one list per environment, the panel, Merge now and Merge anyway.
import { AlertTriangle, Bot, CheckCircle2, CircleDashed, ExternalLink, GitMerge, GitPullRequest, XCircle } from 'lucide-react'
import { useCallback, useEffect, useState } from 'react'
import { list, read, str } from '../api.ts'
import { outcomeLine } from '../card.ts'
import { toSession, type Session } from '../model.ts'
import { NO_PROJECT, placement } from '../projects.ts'
import {
  agentRequest, checksWords, confirmText, defaultTitle, ENVIRONMENTS, footerText, githubUrl, holder, locatorText, mergeAnywayOffered, mergedText, mergeInput, mergeOff, projectOf, roleWords, toAccounts, toDecisions, toPrList, prsOfProject, COVERAGE_WORDS, decisionsNote, RISK_WORDS, type CheckState, type Decisions, type Pr, type PrList,
} from '../prs.ts'
import { go, useRoute } from '../route.ts'
import { useProjects, useRead, useStore } from '../store.tsx'
import { ago, Badge, Button, Card, Empty, GreyButton, Loading, NotYet, Sheet } from '../ui.tsx'

const CHECK_ICON: Record<CheckState, [typeof CheckCircle2, string]> = {
  success: [CheckCircle2, 'text-emerald-700'],
  failure: [XCircle, 'text-rose-700'],
  pending: [CircleDashed, 'text-zinc-600'],
  none: [CircleDashed, 'text-zinc-600'],
}
const Check = ({ state }: { state: CheckState }) => {
  const [I, tone] = CHECK_ICON[state]
  return (
    <span className={`inline-flex items-center gap-1.5 ${tone}`}>
      <I className="size-4" aria-hidden />
      {checksWords(state)}
    </span>
  )
}

/** The list of one environment: read on open and every 60 s, the last good list kept (and marked old) when a read fails. */
function useEnvList(environment: string, enabled: boolean) {
  const [s, setS] = useState<{ list: PrList | null; old: boolean; error: string; readAt: number }>({ list: null, old: false, error: '', readAt: 0 })
  const [n, setN] = useState(0)
  useEffect(() => {
    const t = setInterval(() => setN((x) => x + 1), 60_000)
    return () => clearInterval(t)
  }, [])
  useEffect(() => {
    if (!enabled) return
    let alive = true
    read('prs.list', { environment })
      .then((r) => {
        if (!alive) return
        const l = r.ok ? toPrList(r.data) : null
        if (l) setS({ list: l, old: false, error: '', readAt: Date.now() })
        else setS((o) => ({ ...o, old: true, error: r.ok ? 'The server answered something this page does not understand.' : outcomeLine(r).text }))
      })
      .catch(() => alive && setS((o) => ({ ...o, old: true, error: 'The server cannot be reached.' })))
    return () => {
      alive = false
    }
  }, [environment, enabled, n])
  return { ...s, refresh: useCallback(() => setN((x) => x + 1), []) }
}

export function Prs() {
  const st = useStore()
  const needs = ['prs.list', 'prs.account.list', 'prs.account.set', 'prs.merge']
  const real = st.can(needs).real
  const accounts = useRead('prs.account.list')
  const sess = useRead('agents.session.list')
  const pr = useProjects()
  const project = useRoute().project
  const repos = project ? (pr.data?.projects.find((p) => p.name === project)?.repos ?? []) : null
  const [open, setOpen] = useState<{ environment: string; locator: string } | null>(null)
  const sessions = sess?.ok ? list(sess.data, 'sessions').flatMap((o) => toSession(o) ?? []) : null
  const logins = accounts?.ok ? toAccounts(accounts.data) : {}
  return (
    <div className="space-y-5">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">Pull requests for you</h1>
        <p className="text-zinc-600">Where you are author, reviewer or assignee{project ? `, in ${project}` : ''}. Merging yourself is one click while you are present.</p>
      </div>
      {!real ? (
        <Card className="px-5 py-5">
          <p className="font-medium">The module prs is not enabled.</p>
          <p className="mt-1 text-[13px] text-zinc-700">
            Enable it with <code className="font-mono">arbitre module enable prs</code>, then reload this page.
          </p>
        </Card>
      ) : (
        ENVIRONMENTS.map((e) => (
          <Environment key={e} environment={e} login={logins[e]} loaded={!!accounts} sessions={sessions} projects={pr.data} repos={repos} onOpen={(locator) => setOpen({ environment: e, locator })} open={open?.environment === e ? open.locator : null} onClose={() => setOpen(null)} />
        ))
      )}
      {real && !sessions && <p className="text-xs text-zinc-600">Sessions unavailable: every row says “No session”.</p>}
      <p className="text-[13px] text-zinc-600">To let an agent merge instead, open its request and pick “Hand the merge to an agent”.</p>
    </div>
  )
}

function Environment({ environment, login, loaded, sessions, projects, repos, onOpen, open, onClose }: { environment: string; login?: string; loaded: boolean; sessions: Session[] | null; projects: ReturnType<typeof useProjects>['data']; repos: string[] | null; onOpen: (l: string) => void; open: string | null; onClose: () => void }) {
  const st = useStore()
  const l = useEnvList(environment, !!login)
  const [editing, setEditing] = useState(false)
  const [v, setV] = useState('')
  const at = placement(projects)
  const set = async () => {
    const r = await st.runInWindow('prs.account.set', { environment, login: v.trim() }, `Open the Touch ID window to set the ${environment} GitHub account.`)
    if (!r) return
    st.setSay(r.ok ? { ok: true, text: `The ${environment} account is ${v.trim()}.` } : outcomeLine(r))
    if (r.ok) {
      setEditing(false)
      st.reload()
    }
  }
  const form = (!login && loaded) || editing
  const shown = l.list ? (repos ? prsOfProject(l.list.prs, repos) : l.list.prs) : []
  const selected = shown.find((p) => p.locator === open) ?? null
  return (
    <section aria-label={`${environment} pull requests`} className="space-y-2">
      <div className="flex items-center gap-3">
        <h2 className="text-sm font-semibold capitalize">{environment}</h2>
        {login && <span className="text-[13px] text-zinc-600">Reading as {l.list?.viewer || login}</span>}
        {login && !editing && <button className="cursor-pointer text-xs text-indigo-800 underline" onClick={() => (setV(login), setEditing(true))}>Change account</button>}
        {login && <Button size="sm" v="ghost" onClick={l.refresh}>Refresh</Button>}
      </div>
      {form && (
        <Card className="flex flex-wrap items-center gap-2 px-4 py-3">
          <label className="text-[13px] text-zinc-700">
            GitHub login for {environment}
            <input value={v} onChange={(e) => setV(e.target.value)} className="ml-2 h-8 w-56 rounded-md border border-zinc-300 px-2 font-mono text-[13px]" />
          </label>
          <Button v="primary" disabled={!v.trim()} onClick={() => void set()}>Set account</Button>
          {editing && <Button v="ghost" onClick={() => setEditing(false)}>Cancel</Button>}
          <p className="w-full text-xs text-zinc-600">Never the account this machine happens to use: each environment reads and merges with its own.</p>
        </Card>
      )}
      {login && l.old && (
        <p role="alert" className="flex items-center gap-2 rounded-lg border border-amber-300 bg-amber-50 px-3 py-2 text-[13px] text-amber-900">
          <AlertTriangle className="size-4" aria-hidden />
          {l.error} This list is old (read {l.readAt ? ago(l.readAt) : 'never'}): Merge now is off until a read succeeds.
        </p>
      )}
      {login && !l.list && !l.old && <Card><Loading /></Card>}
      {l.list && (
        <Card>
          {shown.length === 0 ? (
            <Empty icon={GitPullRequest} title="Nothing waits for you here" sub="No open pull request is assigned to you or asks for your review." />
          ) : (
            <ul className="divide-y divide-zinc-100">
              {shown.map((p) => {
                const s = holder(p, sessions)
                const req = agentRequest(p, st.cards)
                return (
                  <li key={p.locator}>
                    <button onClick={() => onOpen(p.locator)} className="grid w-full cursor-pointer grid-cols-[1fr_140px_180px_140px] items-center gap-3 px-4 py-3 text-left hover:bg-zinc-50">
                      <span className="min-w-0">
                        <span className="block truncate font-medium">{p.title}</span>
                        <span className="block truncate text-xs text-zinc-600">{locatorText(p.locator)} · +{p.additions} -{p.deletions} · {roleWords(p.roles)}{p.draft && ' · Draft'}</span>
                      </span>
                      <span className="truncate text-[13px]">{projectOf(s, req, at, NO_PROJECT)}</span>
                      <span className="truncate text-[13px]">{s ? <Badge className="bg-indigo-50 text-indigo-900"><Bot className="size-3" aria-hidden />{s.role || s.id}</Badge> : <span className="text-zinc-600">No session</span>}</span>
                      <span className="text-[13px]"><Check state={p.checks} /></span>
                    </button>
                  </li>
                )
              })}
            </ul>
          )}
        </Card>
      )}
      {l.list?.truncated && <p className="text-xs text-zinc-600">More than 50 pull requests match: only the first 50 are shown.</p>}
      {selected && <PanelOf environment={environment} pr={selected} list={l} sessions={sessions} at={at} onClose={onClose} />}
    </section>
  )
}

/** "What it decides": the `decisions` of `diff.summary` for the head shown (read only once the action exists). */
function DecisionList({ locator, head, available }: { locator: string; head: string; available: boolean }) {
  const [d, setD] = useState<Decisions | null>(null)
  useEffect(() => {
    setD(null)
    if (!available) return
    let alive = true
    read('diff.summary', { pr: locator, head })
      .then((r) => alive && setD(r.ok ? toDecisions(r.data) : { kind: 'absent' }))
      .catch(() => alive && setD({ kind: 'absent' }))
    return () => {
      alive = false
    }
  }, [locator, head, available])
  if (!available || !d) return null
  const note = decisionsNote(d)
  return (
    <div className="mt-3">
      {note && <p className="text-[13px] text-zinc-700">{note}</p>}
      {d.kind === 'list' && (
        <ul className="space-y-2">
          {d.items.map((x) => (
            <li key={x.id} className="text-[13px]">
              <p>{x.summary}</p>
              <p className="flex flex-wrap gap-x-3 text-xs text-zinc-600">
                <span>{RISK_WORDS[x.risk]}</span>
                <span>{COVERAGE_WORDS[x.coverage]}</span>
              </p>
              {x.files.length > 0 && <p className="truncate text-xs text-zinc-600">{x.files.join(', ')}</p>}
            </li>
          ))}
        </ul>
      )}
    </div>
  )
}

function PanelOf({ environment, pr, list: l, sessions, at, onClose }: { environment: string; pr: Pr; list: ReturnType<typeof useEnvList>; sessions: Session[] | null; at: ReturnType<typeof placement>; onClose: () => void }) {
  const st = useStore()
  const s = holder(pr, sessions)
  const req = agentRequest(pr, st.cards)
  const [phase, setPhase] = useState('')
  const [title, setTitle] = useState(defaultTitle(pr))
  const [message, setMessage] = useState('')
  const [asking, setAsking] = useState(false)
  const [refusal, setRefusal] = useState<{ id: string; text: string } | null>(null)
  const [reason, setReason] = useState('')
  useEffect(() => {
    setPhase('')
    if (!s?.chantier) return
    let alive = true
    read('agents.chantier.show', { chantier: s.chantier })
      .then((r) => alive && r.ok && setPhase(str(r.data, 'current') ?? ''))
      .catch(() => undefined)
    return () => {
      alive = false
    }
  }, [s?.chantier])
  useEffect(() => {
    setTitle(defaultTitle(pr))
    setMessage('')
    setAsking(false)
    setRefusal(null)
    setReason('')
  }, [pr.locator, pr.head])
  const ask = confirmText(s, phase)
  const off = mergeOff(pr, l.old)
  const url = githubUrl(pr.locator)
  const open = st.presence?.open === true
  const merge = async (why = '') => {
    setAsking(false)
    const r = await st.runInWindow('prs.merge', mergeInput(environment, pr, title, message, why), `Open the Touch ID window to merge ${locatorText(pr.locator)}.`)
    if (!r) return
    if (r.ok) {
      const text = mergedText(pr.locator, str(r.data, 'decision_check') ?? '')
      st.setSay({ ok: true, text: r.data.recorded === false ? `${text} The merge record could not be written.` : text })
      l.refresh()
      st.reload()
      return onClose()
    }
    const o = outcomeLine(r)
    if (mergeAnywayOffered(r.id) || r.id === 'pr_override_reason_invalid') return setRefusal({ id: r.id === 'pr_override_reason_invalid' ? 'pr_decision_failed' : r.id, text: o.text })
    st.setSay(o)
    l.refresh()
  }
  return (
    <Sheet open onClose={onClose} title="Pull request">
      <div className="px-6 pt-5 pb-4">
        <p className="flex flex-wrap items-center gap-x-2 text-xs text-zinc-600">
          <b className="font-medium text-zinc-800">{projectOf(s, req, at, NO_PROJECT)}</b>
          <span>{locatorText(pr.locator)} · +{pr.additions} -{pr.deletions} · {roleWords(pr.roles)}</span>
        </p>
        <h3 className="mt-2 text-xl font-semibold">{pr.title}</h3>
        <p className="mt-1 text-[13px] text-zinc-600">
          {s ? <>Worked on by the session <b className="font-medium text-indigo-800">{s.role || s.id}</b></> : 'No session'}
          {pr.updatedAt && Date.parse(pr.updatedAt) ? ` · updated ${ago(Date.parse(pr.updatedAt))}` : ''}
        </p>
      </div>
      <section className="border-t border-zinc-100 px-6 py-4">
        <NotYet part="prsSummary" inline />
        {!st.can(['diff.summary']).real && <p className="mt-2 text-xs text-zinc-700">Decision check not available yet: the merge is not checked against the rules.</p>}
        <DecisionList locator={pr.locator} head={pr.head} available={st.can(['diff.summary']).real} />
      </section>
      <section className="border-t border-zinc-100 px-6 py-4">
        <h3 className="mb-2 text-[11px] font-medium tracking-wider text-zinc-600 uppercase">Checks</h3>
        {pr.items.length === 0 ? <p className="text-[13px] text-zinc-600">{checksWords(pr.checks)}</p> : (
          <ul className="space-y-1.5">
            {pr.items.map((c, i) => (
              <li key={`${c.name}-${i}`} className="flex items-center gap-2 text-[13px]">
                <Check state={(['success', 'failure', 'pending'] as const).find((x) => x === c.state) ?? 'none'} />
                <span>{c.name}</span>
              </li>
            ))}
          </ul>
        )}
      </section>
      <section className="border-t border-zinc-100 px-6 py-4">
        <p className="mb-3 flex items-center gap-2 text-[13px] text-zinc-700">
          Merge state:
          {req ? <Badge className="bg-indigo-50 text-indigo-900 ring-1 ring-indigo-200"><Bot className="size-3" aria-hidden />Agent merge requested · #{req.id.slice(0, 4)}</Badge> : <Badge className="bg-white ring-1 ring-zinc-300"><GitMerge className="size-3" aria-hidden />Direct merge (by you)</Badge>}
        </p>
        {!req && off && <p className="mb-3 text-[13px] text-amber-900">{off}</p>}
        {!req && (
          <details className="mb-3 text-[13px]">
            <summary className="cursor-pointer text-zinc-700">Merge commit message</summary>
            <label className="mt-2 block">Title<input value={title} onChange={(e) => setTitle(e.target.value)} className="mt-1 h-8 w-full rounded-md border border-zinc-300 px-2 text-[13px]" /></label>
            <label className="mt-2 block">Message<textarea value={message} onChange={(e) => setMessage(e.target.value)} rows={3} className="mt-1 w-full rounded-md border border-zinc-300 px-2 py-1 text-[13px]" /></label>
          </details>
        )}
        {asking && ask && (
          <div role="alert" className="mb-3 rounded-lg bg-amber-50 px-3 py-2.5 text-[13px] text-amber-900 ring-1 ring-amber-300">
            <p>{ask}</p>
            <div className="mt-2 flex gap-2"><Button v="risky" size="sm" onClick={() => void merge()}>Yes, merge</Button><Button size="sm" onClick={() => setAsking(false)}>Cancel</Button></div>
          </div>
        )}
        {refusal && (
          <div role="alert" className="mb-3 rounded-lg bg-rose-50 px-3 py-2.5 text-[13px] text-rose-900 ring-1 ring-rose-200">
            <p>{refusal.text}</p>
            <label className="mt-2 block">Reason (one line, it goes in the commit and the journal)
              <input value={reason} onChange={(e) => setReason(e.target.value)} maxLength={500} className="mt-1 h-8 w-full rounded-md border border-rose-300 bg-white px-2 text-[13px]" />
            </label>
            <div className="mt-2 flex gap-2"><Button v="risky" size="sm" disabled={!reason.trim()} onClick={() => void merge(reason)}>Merge anyway</Button><Button size="sm" onClick={() => setRefusal(null)}>Cancel</Button></div>
          </div>
        )}
        <div className="flex flex-wrap items-center gap-2">
          {req ? (
            <Button v="primary" onClick={() => go({ page: 'cockpit', g: req.id })}><Bot className="size-4" aria-hidden />Open the agent’s request</Button>
          ) : (
            <>
              <Button v="primary" disabled={!!off} title={off ?? undefined} onClick={() => (ask ? setAsking(true) : void merge())}><GitMerge className="size-4" aria-hidden />Merge now</Button>
              <GreyButton part="prsHand"><Bot className="size-4" aria-hidden />Hand to an agent</GreyButton>
            </>
          )}
          {url && <a href={url} target="_blank" rel="noreferrer" className="inline-flex h-8 items-center gap-1.5 px-3 text-sm text-zinc-700 hover:underline"><ExternalLink className="size-4" aria-hidden />GitHub</a>}
        </div>
        <p className="mt-3 text-xs text-zinc-600">{footerText(open)}</p>
      </section>
    </Sheet>
  )
}
