// The request panel (frames 01c, 03b, 07a): what it asks, the action bar, the detail. Real data, greyed where the API has none.
import { AlertTriangle, ArrowUpRight, BookOpen, Check, ExternalLink, MessageSquare, X } from 'lucide-react'
import { useEffect, useState } from 'react'
import { canReread, clearIf, closeAsk, closeLabel, deferChoices, deferredLine, DISMISS_NOTE, effectWords, folder, goAgain, isDeferred, outcomeLine, prOf, SUB_MAX, SUBS_MAX, subsCount, subsOpen, whereWords, type Card as RequestCard } from '../card.ts'
import { askCheck } from '../askCheck.ts'
import { toSession } from '../model.ts'
import { needsWindow, SEND } from '../orchestrator.ts'
import { go, parseRoute } from '../route.ts'
import { list, str } from '../api.ts'
import { scopesOf } from '../projects.ts'
import { blockerWords } from '../prs.ts'
import { snapshotLabel } from '../snapshot.ts'
import { usePrSnapshots, useProjects, useRead, useStore } from '../store.tsx'
import { ago, Button, cx, GreyButton, LevelBadge, NotYet, Sheet, UNSERVED } from '../ui.tsx'

const Section = ({ title, children }: { title: string; children: React.ReactNode }) => (
  <section className="border-t border-line px-6 py-4">
    <h3 className="mb-2 text-xs font-medium tracking-wider text-soft uppercase">{title}</h3>
    {children}
  </section>
)

const Head = ({ sha }: { sha: string }) => <code className="font-mono text-xs" title={sha}>{sha.slice(0, 7)}</code>

/** Before a merge go: why it is locked, what GitHub last said, and a refresh of the pull requests (ST-208). */
function Reread({ c }: { c: RequestCard }) {
  const { reload } = useStore()
  const { envs, now } = usePrSnapshots()
  const locator = c.objects.find((o) => o.kind === 'code_review')?.locator.toLowerCase()
  const said = envs.flatMap(({ state: { list, meta } }) => {
    const pr = list?.prs.find((p) => p.locator.toLowerCase() === locator)
    const words = pr && blockerWords(pr)
    return words && meta?.fetchedAt ? [`GitHub, ${snapshotLabel(meta, now)}: ${words}`] : []
  })[0]
  const busy = envs.some((e) => e.state.refreshing)
  const failed = envs.map((e) => e.state.refreshError).filter(Boolean).join(' ')
  return (
    <div className="space-y-2">
      {c.goLocked && <p id="go-locked" className="rounded-lg bg-attention/10 px-3 py-2.5 text-sm text-attention ring-1 ring-attention/40">{c.goLocked}</p>}
      {envs.length > 0 ? (
        <Button size="sm" disabled={busy} onClick={() => void Promise.all(envs.map((e) => e.refresh())).then(reload)}>Refresh the pull requests</Button>
      ) : (
        <a className="text-sm text-action hover:underline" href="#/review">Open the pull requests</a>
      )}
      {failed && <p role="status" className="text-sm text-error">{failed}</p>}
      {said && <p className="text-sm text-soft">{said}</p>}
    </div>
  )
}

function What({ c }: { c: RequestCard }) {
  const pr = prOf(c)
  const where = whereWords(c.scope, c.targetBranch)
  const what =
    c.kind === 'authorize'
      ? pr && c.scope === 'merge'
        ? <>Anvil merges PR #{pr.n} of {pr.repo}{c.head && <> at <Head sha={c.head} /></>}{c.targetBranch && ` into ${c.targetBranch}`}</>
        : `Run ${c.command ?? 'a command'}${where ? ` on ${where}` : ''}`
      : c.kind === 'decision'
        ? 'Answer a question from the agent'
        : 'Steps only you can do'
  const effect = c.state === 'stale' && !goAgain(c) ? 'None as is: its source changed.' : c.kind === 'authorize' ? effectWords(c.scope, c.targetBranch) : undefined
  return (
    <div className="mx-6 mb-3 space-y-0.5 rounded-lg bg-page px-3 py-2 text-sm ring-1 ring-line-strong">
      <p><b className="font-medium">What:</b> {what}</p>
      {(effect || c.critical) && (
        <p className={cx(c.critical && 'text-error')}>
          <b className="font-medium">Effect:</b> {effect}
          {c.critical && ` Critical target “${c.target ?? c.confirmText}”: Touch ID before the order.`}
        </p>
      )}
    </div>
  )
}

/** Closes after the confirmation owed while sub-steps are not ticked (frame 10b). */
const confirmed = (c: RequestCard) => {
  const q = closeAsk(c)
  return q === null || window.confirm(q)
}

const SUBS = ['agents.gesture.tick', 'agents.gesture.sub-add']

/** The checklist of a request: the pilot ticks and adds, the session reads (frame 10b). */
function SubSteps({ c, close }: { c: RequestCard; close: () => void }) {
  const s = useStore()
  const [text, setText] = useState('')
  const [busy, setBusy] = useState(false)
  const can = s.can(SUBS)
  const open = subsOpen(c)
  const { done, total } = subsCount(c)
  if (total === 0) return null
  const add = async () => {
    const v = text.trim()
    if (!v || busy) return
    setBusy(true)
    if (await s.act(c, { t: 'subAdd', text: v })) setText(clearIf(text))
    setBusy(false)
  }
  return (
    <Section title={`Sub-steps ${done}/${total}`}>
      <div className="mb-2 h-1.5 overflow-hidden rounded-full bg-hover" role="progressbar" aria-valuemin={0} aria-valuemax={total} aria-valuenow={done}>
        <div className="h-full bg-action" style={{ width: `${(done / total) * 100}%` }} />
      </div>
      <ul className="space-y-1.5">
        {c.subs.map((st, i) => (
          <li key={i} className="flex items-center gap-2.5 text-sm">
            <input type="checkbox" id={`sub-${i}`} checked={st.done} disabled={!can.real || !open} onChange={() => void s.act(c, { t: 'tick', index: i, on: !st.done })} className="size-4 cursor-pointer" />
            <label htmlFor={`sub-${i}`} className={cx(st.done && 'text-soft line-through')}>{st.text}</label>
          </li>
        ))}
      </ul>
      {!can.real && <p className="mt-2 text-xs text-soft" title={`Needs ${can.missing.join(', ')}`}>{UNSERVED}</p>}
      {can.real && open && (
        <>
          <form className="mt-3 flex gap-2" onSubmit={(e) => { e.preventDefault(); void add() }}>
            <input aria-label="Add a sub-step" placeholder="Add a sub-step" maxLength={SUB_MAX} value={text} onChange={(e) => setText(e.target.value)} className="h-8 min-w-0 flex-1 rounded-md border border-line-strong px-2.5 text-sm" />
            <Button size="sm" disabled={busy || !text.trim() || total >= SUBS_MAX} title={total >= SUBS_MAX ? `${SUBS_MAX} sub-steps at most` : undefined}>Add</Button>
          </form>
          {c.actions.some((a) => a.t === 'done') && (
            <div className="mt-3">
              <Button size="sm" v="primary" onClick={() => confirmed(c) && void s.act(c, { t: 'done' }).then((ok) => ok && close())}>{closeLabel(c)}</Button>
            </div>
          )}
        </>
      )}
    </Section>
  )
}

const KNOWLEDGE = 'anvil.kg.search'

/** The nodes whose statements share words with this request's title; `scope` is a project, else every readable one. */
function Notes({ scope, title }: { scope: string; title: string }) {
  const r = useRead(KNOWLEDGE, { words: title, ...(scope ? { project: scope } : {}) })
  const [all, setAll] = useState(false)
  const [open, setOpen] = useState<string | null>(null)
  const notes = r?.ok ? list(r.data, 'results') : []
  if (notes.length === 0) return null
  return (
    <Section title={scope ? `What ${scope} knows about this` : 'What is known about this'}>
      <ul className="space-y-1.5">
        {(all ? notes : notes.slice(0, 2)).map((n) => {
          const nid = str(n, 'id') ?? ''
          const shown = all || open === nid
          return (
            <li key={nid} className="rounded-lg border border-line px-3 py-2">
              <button className="flex w-full cursor-pointer items-center gap-2 text-left text-sm font-medium" aria-expanded={shown} onClick={() => setOpen(open === nid ? null : nid)}>
                <BookOpen className="size-4 shrink-0 text-soft" aria-hidden />
                <span className={cx('min-w-0 flex-1', !shown && 'truncate')}>{str(n, 'statement')}</span>
              </button>
              {shown && <p className="mt-1 pl-6 text-xs text-soft">{str(n, 'class')}</p>}
            </li>
          )
        })}
      </ul>
      {notes.length > 2 && <button className="mt-2 cursor-pointer text-sm text-action hover:underline" onClick={() => setAll(!all)}>{all ? 'Fold the summaries' : `Show the summaries (${notes.length})`}</button>}
    </Section>
  )
}

/** What the project (or every readable scope) knows about this request; greyed when the server has no knowledge search. */
function Knows({ id, title }: { id: string; title: string }) {
  const s = useStore()
  const { data } = useProjects()
  if (!s.can([KNOWLEDGE]).real) return <Section title="What is known"><NotYet part="knowledge" inline /></Section>
  const scopes = scopesOf(data, id).filter((sc) => !sc.startsWith('global:'))
  return <>{(scopes.length ? scopes : ['']).map((sc) => <Notes key={sc} scope={sc} title={title} />)}</>
}

/** "Ask the session to check": a pilot message to the session that ran it; grey with the reason when it cannot go (needs the open window, like every message). */
function AskCheckButton({ c }: { c: RequestCard }) {
  const { can, presence, run, setSay } = useStore()
  const r = useRead('agents.session.list')
  const sessions = r?.ok ? list(r.data, 'sessions').flatMap((o) => toSession(o) ?? []) : []
  const plan = askCheck(c, sessions)
  const why = plan.t === 'grey' ? plan.why : !can([SEND]).real ? UNSERVED : needsWindow(presence?.open)
  return (
    <Button
      size="sm"
      disabled={!!why || plan.t === 'grey'}
      title={why ?? undefined}
      onClick={() => {
        if (plan.t !== 'send') return
        void run(SEND, { id: plan.session, text: plan.text }).then((x) => x && setSay(x.ok ? { ok: true, text: 'Asked the session to check.' } : outcomeLine(x)))
      }}
    >
      Ask the session to check
    </Button>
  )
}

function Bar({ c, close }: { c: RequestCard; close: () => void }) {
  const s = useStore()
  const [refusing, setRefusing] = useState(false)
  const [note, setNote] = useState('')
  const [busy, setBusy] = useState(false)
  useEffect(() => {
    setRefusing(false)
    setNote('')
  }, [c.id])
  const has = (t: string) => c.actions.some((a) => a.t === t)
  const refuse = async () => {
    setBusy(true)
    const ok = await s.act(c, { t: 'sendBack' }, note.trim())
    setBusy(false)
    if (ok) close()
  }
  const win = s.presence
  const canDefer = s.can(['agents.gesture.defer']).real
  const unknown = (
    <>
      <p className="flex items-start gap-2 rounded-lg bg-attention/10 px-3 py-2.5 text-sm text-attention ring-1 ring-attention/40">
        <AlertTriangle className="mt-0.5 size-4 shrink-0" aria-hidden />
        {c.status}
      </p>
      <div className="flex flex-wrap items-center gap-2">
        <Button v="primary" onClick={() => void s.checkLive()}>Check live state</Button>
        <AskCheckButton c={c} />
      </div>
    </>
  )
  // A go that stands is withdrawn here; once it is withdrawn (waiting) the request can be authorized again, below the same notice.
  if (c.run === 'unknown' && c.state !== 'waiting')
    return (
      <div className="space-y-2">
        {unknown}
        <div className="flex flex-wrap items-center gap-2">
          {has('withdraw') && <Button size="sm" onClick={() => void s.act(c, { t: 'withdraw' })}>Withdraw the go</Button>}
          {has('sendBack') && <Button size="sm" onClick={() => void s.act(c, { t: 'sendBack' })}>Send back</Button>}
        </div>
      </div>
    )
  const again = goAgain(c)
  if (c.state === 'stale' && !again)
    return (
      <div className="space-y-2">
        <p className="flex items-start gap-2 rounded-lg bg-attention/10 px-3 py-2.5 text-sm text-attention ring-1 ring-attention/40">
          <AlertTriangle className="mt-0.5 size-4 shrink-0" aria-hidden />
          {c.status} It cannot be authorized as is.
        </p>
        <div className="flex gap-2">
          <Button v="primary" onClick={() => void s.recheck()}>Re-check</Button>
          <Button onClick={() => void s.act(c, { t: 'sendBack' }, DISMISS_NOTE)}>Dismiss</Button>
        </div>
      </div>
    )
  if (c.state !== 'waiting' && !again)
    return (
      <div aria-live="polite" className="space-y-2 rounded-lg bg-page px-3 py-2.5">
        <p className="text-sm font-medium text-ink">{c.status}</p>
        <div className="flex gap-2">
          {has('withdraw') && <Button size="sm" onClick={() => void s.act(c, { t: 'withdraw' })}>Withdraw the go</Button>}
          {has('sendBack') && <Button size="sm" onClick={() => void s.act(c, { t: 'sendBack' })}>Send back</Button>}
        </div>
      </div>
    )
  if (refusing)
    return (
      <div>
        <label className="block text-sm text-soft">
          Why you refuse (optional, one line, the agent reads it)
          <input autoFocus maxLength={200} value={note} onChange={(e) => setNote(e.target.value.replace(/\n/g, ' '))} className="mt-1 h-9 w-full rounded-lg border border-line-strong px-3 text-sm" />
        </label>
        <div className="mt-2 flex justify-end gap-2">
          <Button v="ghost" onClick={() => setRefusing(false)}>Cancel</Button>
          <Button v="danger" disabled={busy} onClick={() => void refuse()}>Refuse</Button>
        </div>
      </div>
    )
  const crit = c.critical
  return (
    <div className="space-y-3">
      {c.run === 'unknown' && unknown}
      {again && <p role="status" className="rounded-lg bg-attention/10 px-3 py-2.5 text-sm text-attention ring-1 ring-attention/40">{c.status}</p>}
      {canReread(c) && <Reread c={c} />}
      {c.run === 'failed' && <p role="status" className="rounded-lg bg-error/10 px-3 py-2 text-sm text-error ring-1 ring-error/40">{c.status}</p>}
      <div className="flex flex-wrap items-center gap-2">
        {c.kind === 'decision' && <span className="text-sm text-soft">Choose an option below, or:</span>}
        {c.kind === 'by_hand' && (
          <Button v="primary" onClick={() => confirmed(c) && void s.act(c, { t: 'done' })}>
            <Check className="size-4" aria-hidden />Mark done
          </Button>
        )}
        {c.kind === 'authorize' && (
          <Button v={crit || c.scope === 'production' ? 'risky' : 'primary'} disabled={!!c.goLocked} aria-describedby={c.goLocked ? 'go-locked' : undefined} onClick={() => void s.act(c, { t: 'go' })}>
            {crit ? 'Authorize (Touch ID)' : c.scope === 'merge' ? 'Authorize merge' : 'Authorize'}
          </Button>
        )}
        <Button v="danger" onClick={() => setRefusing(true)}>
          <X className="size-4" aria-hidden />Refuse
        </Button>
        <GreyButton part="answerText"><MessageSquare className="size-3.5" aria-hidden />Answer</GreyButton>
      </div>
      <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-sm">
        {isDeferred(c, Date.now()) && (
          <>
            <span className="text-soft">{deferredLine(c)}.</span>
            {canDefer && <Button size="sm" onClick={() => void s.act(c, { t: 'defer', minutes: 0 }).then((ok) => ok && close())}>Show now</Button>}
          </>
        )}
        <span className="text-soft">Remind me:</span>
        {canDefer ? (
          deferChoices(new Date()).map((d) => (
            <Button key={d.label} size="sm" onClick={() => void s.act(c, { t: 'defer', minutes: d.minutes }).then((ok) => ok && close())}>{d.label}</Button>
          ))
        ) : (
          <>
            <GreyButton part="remind">in 1 hour</GreyButton>
            <GreyButton part="remind">tomorrow</GreyButton>
          </>
        )}
      </div>
      {crit ? (
        <p className="text-sm text-error">Critical target “{c.target ?? c.confirmText}” (<a className="underline" href="#/settings">Settings › Safety</a>): Touch ID before the order, every time, even with the window open.</p>
      ) : (
        c.kind === 'authorize' && (
          <p className="text-xs text-soft">
            {win?.open ? `Touch ID window open (${Math.ceil(win.remainingS / 60)} min left): no touch needed.` : `Touch ID is asked once, then the window stays open ${win?.minutes ?? 15} min.`}
          </p>
        )
      )}
    </div>
  )
}

export function Panel({ id }: { id?: string }) {
  const s = useStore()
  const c = id ? [...s.cards, ...s.recent].find((x) => x.id === id) : undefined
  /** A late answer must not close the request opened since. */
  const close = () => { if (parseRoute(location.hash).g === id) go({ page: 'cockpit' }) }
  // a request that left the list (answered, withdrawn) closes its panel once the list is read
  useEffect(() => {
    if (id && s.loaded && !c) close()
  }, [id, s.loaded, c])
  if (!c) return null
  const pr = prOf(c)
  return (
    <Sheet open onClose={close} title="Request from an agent">
      <div className="px-6 pt-5 pb-4">
        <div className="mb-2 flex items-center gap-2">
          <LevelBadge c={c} full />
          {c.state === 'stale' && <span className="rounded-md bg-attention/15 px-1.5 py-0.5 text-sm font-medium text-attention">{goAgain(c) ? 'Pull request moved' : 'Source changed'}</span>}
          {!c.verified && <span className="text-xs text-soft">unverified depositor</span>}
        </div>
        <h2 className="text-xl font-medium tracking-tight text-ink">{c.title}</h2>
        <p className="mt-1 text-sm text-soft">
          {folder(c.copy) && <span title={c.copy}>Working copy {folder(c.copy)} · </span>}asked {ago(c.modifiedAt)}
        </p>
      </div>
      <NotYet part="sameObject" inline />
      <div className="h-3" />
      <What c={c} />
      <div className="sticky top-0 z-10 border-y border-line bg-surface/95 px-6 py-3 backdrop-blur">
        <Bar c={c} close={close} />
      </div>
      <Section title="What will happen">
        {c.kind === 'authorize' && (
          <>
            {c.state === 'stale' && !goAgain(c) && <p className="mb-1 text-sm font-medium text-attention">Obsolete: its source changed, this command will not run.</p>}
            {c.command && <pre className={cx('overflow-x-auto rounded-lg px-3.5 py-2.5 font-mono text-xs', c.state === 'stale' && !goAgain(c) ? 'bg-hover text-soft line-through' : 'bg-term text-term-text')}>$ {c.command}</pre>}
            <dl className="mt-3 grid grid-cols-[120px_1fr] gap-y-1.5 text-sm">
              {whereWords(c.scope, c.targetBranch) && (<><dt className="text-soft">Where</dt><dd>{whereWords(c.scope, c.targetBranch)}</dd></>)}
              {effectWords(c.scope, c.targetBranch) && (<><dt className="text-soft">Effect</dt><dd>{effectWords(c.scope, c.targetBranch)}</dd></>)}
              {c.critical && (<><dt className="text-soft">Critical target</dt><dd className="font-medium text-error">{c.target ?? c.confirmText}</dd></>)}
              {c.copy && (<><dt className="text-soft">Working copy</dt><dd className="font-mono text-xs break-all">{c.copy}</dd></>)}
              {pr && (
                <>
                  <dt className="text-soft">Pull request</dt>
                  <dd><a className="inline-flex items-center gap-1 text-action hover:underline" href={`https://github.com/${pr.repo}/pull/${pr.n}`} target="_blank" rel="noopener noreferrer">{pr.repo} #{pr.n}<ArrowUpRight className="size-3" aria-hidden /></a></dd>
                </>
              )}
              {c.scope === 'merge' && c.head && (<><dt className="text-soft">Head commit</dt><dd><Head sha={c.head} /></dd></>)}
              {c.scope === 'merge' && c.targetBranch && (<><dt className="text-soft">Target branch</dt><dd className="font-mono text-xs break-all">{c.targetBranch}</dd></>)}
            </dl>
          </>
        )}
        {c.kind === 'decision' && (
          <>
            <p className="text-base font-medium">{c.question ?? c.title}</p>
            {c.state === 'waiting' && (
              <div className="mt-3 space-y-2">
                {c.options.map((o) => (
                  <div key={o.key} className="flex items-center gap-3 rounded-lg border border-line px-3 py-2">
                    <span className="flex-1 text-sm font-medium">{o.label}</span>
                    <Button size="sm" v="primary" onClick={() => void s.act(c, { t: 'choose', key: o.key, label: o.label })}>Choose</Button>
                  </div>
                ))}
              </div>
            )}
          </>
        )}
        {c.kind === 'by_hand' && (
          <>
            <p className="mb-2 text-sm text-soft">Follow these steps, then mark it done.</p>
            <ol className="space-y-1.5">
              {c.steps.map((st, i) => (
                <li key={st} className="flex gap-2.5 text-sm">
                  <span className="grid size-5 shrink-0 place-items-center rounded-full bg-hover text-xs font-medium">{i + 1}</span>
                  {st}
                </li>
              ))}
            </ol>
            {c.address &&
              (c.address.startsWith('https://') ? (
                <a href={c.address} target="_blank" rel="noopener noreferrer" className="mt-3 inline-flex items-center gap-1 text-sm text-action hover:underline">
                  Open the console<ExternalLink className="size-3" aria-hidden />
                </a>
              ) : (
                <p className="mt-3 text-sm">{c.address}</p>
              ))}
          </>
        )}
        {c.category && <p className="mt-3 text-xs text-soft">Category: {c.category.replace('_', ' ')}</p>}
      </Section>
      <SubSteps c={c} close={close} />
      <Section title="Why it asks">
        {c.why ? <p className="text-sm whitespace-pre-wrap">{c.why}</p> : <p className="text-sm text-soft">The agent gave no reason.</p>}
      </Section>
      <Section title="More context"><div className="space-y-2"><NotYet part="messages" inline /></div></Section>
      <Knows id={c.id} title={c.title} />
    </Sheet>
  )
}
