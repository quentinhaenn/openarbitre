import { Fingerprint, AlertTriangle, ArrowUpRight, SquareTerminal as TermIcon, Bot, BookOpen, CalendarClock, Check, ExternalLink, MessageSquare, TerminalSquare, X } from 'lucide-react'
import { useEffect, useState } from 'react'
import { notesOf, sessionOf, whyOf } from '../data'
import { useStore } from '../store'
import { ago, Button, cx, ProjectTag, Sheet, StateBadge } from '../ui'
import { askedBy, RunLine } from './GestureRow'
import { NoteLink } from './NoteCard'
import { GestureLevel, useAlso } from './Levels'

const IMPACT: Record<string, string> = {
  production: 'Changes the live product that customers use.',
  merge: 'Changes the main branch; it ships with the next release.',
  preprod: 'Test environment only. Customers see nothing.',
  draft: 'A draft: nothing is published or visible to others.',
}

const Section = ({ title, children, ann }: { title: string; children: React.ReactNode; ann?: string }) => (
  <section data-ann={ann} className="border-t border-zinc-100 px-6 py-4"><h4 className="mb-2 text-[11px] font-medium uppercase tracking-wider text-zinc-500">{title}</h4>{children}</section>
)

export function GestureDrawer() {
  const s = useStore()
  const alsoOf = useAlso()
  const g = s.gesture
  const [mode, setMode] = useState<'none' | 'answer' | 'refuse'>('none')
  const [text, setText] = useState('')
  const [step, setStep] = useState('')
  const [confirmClose, setConfirmClose] = useState(false)
  const [allNotes, setAllNotes] = useState(false)
  useEffect(() => { setMode('none'); setText(''); setConfirmClose(false); setAllNotes(false) }, [g?.id])
  if (!g) return <Sheet open={false} onClose={() => {}} title="">{null}</Sheet>
  const r = s.runs[g.id]
  const ses = sessionOf(g)
  const notes = notesOf(g)
  const pr = g.object?.kind === 'code_review' ? g.object.locator.split('#') : null
  const isMerge = pr && g.scope === 'merge'
  const crit = s.criticalOf(g)
  const also = alsoOf(g)
  const cl = s.checklistOf(g)
  const close = () => s.openGesture(null)
  const where = g.scope === 'production' ? 'the live product' : g.scope === 'preprod' ? 'the test environment' : g.scope === 'merge' ? 'the main branch' : 'a draft'
  const what = g.mine ? 'Your own task' : g.form === 'authorize' ? (isMerge ? `The agent merges PR #${pr![1]} into main of ${pr![0]}` : `Run ${g.command} on ${where}`) : g.form === 'decision' ? 'Answer a question from the agent' : g.form === 'checklist' ? `Tick ${cl?.length ?? 0} sub-steps by hand` : 'Steps only you can do (a secret is involved)'
  const effect = g.stale ? 'None as is: its source changed.' : g.form === 'authorize' ? `${IMPACT[g.scope] ?? ''}${crit ? ` Critical target “${crit}”: Touch ID before the order.` : ''}` : `Unblocks ${sessionOf(g)?.name ?? 'the session that asked'}.`
  const openTerm = () => s.openTerminal({
    title: g.title.split(' ').slice(0, 4).join(' '), cwd: `~/work/${g.project}`, project: g.project, gestureId: g.id,
    intro: g.steps.map((x, i) => `${i + 1}. ${x}`).concat(g.address ? [`then: vault kv put secret/${g.project}/payment api_key=<paste>`] : []),
    prefill: g.address ? `open ${g.address}` : g.command,
  })

  return (
    <Sheet open onClose={close} title={g.mine ? 'Your task' : g.orch ? 'Request from the orchestrator' : 'Request from an agent'} width="w-[620px]">
      <div className="px-6 pt-5 pb-4">
        <div className="mb-2 flex items-center gap-2" data-ann="risk"><ProjectTag p={g.project} /><GestureLevel g={g} full />{g.stale && <span className="rounded-md bg-amber-100 px-1.5 py-0.5 text-[11px] font-medium text-amber-900">Source changed</span>}</div>
        <h2 className="text-xl font-semibold tracking-tight text-zinc-900">{g.title}</h2>
        <p className="mt-1 text-[13px] text-zinc-500">
          {g.orch ? <>Decision asked by the <b className="font-medium text-zinc-700">orchestrator</b> for story {g.orch} · {ago(g.age)} · <button className="text-indigo-600 hover:underline cursor-pointer" onClick={() => s.openStory(g.project!, g.orch!)}>Open story {g.orch}</button></>
            : g.mine ? `Your own task${g.due ? `, due ${g.due}` : ''} · about ${g.minutes} min` : <>Asked by {askedBy(g)}{ses && <> in the session <b className="font-medium text-zinc-700">{ses.name}</b></>} · {ago(g.age)}</>}
        </p>
      </div>

      {also.length > 0 && <div data-ann="also" className="mx-6 mb-3 rounded-lg bg-amber-50 px-3 py-2 text-[13px] text-amber-900 ring-1 ring-amber-300">
        <p className="flex items-start gap-2"><AlertTriangle className="mt-0.5 size-4 shrink-0" /><span>Also requested on the same object: {also.map((x, i) => <span key={x.id}>{i > 0 && ', '}<button onClick={() => s.openGesture(x.id)} className="font-medium underline cursor-pointer">“{x.title}”</button> by {askedBy(x)}</span>)}. Authorizing one marks the others out of date.</span></p>
      </div>}
      <div data-ann="impact" className="mx-6 mb-3 space-y-0.5 rounded-lg bg-zinc-50 px-3 py-2 text-[13px] ring-1 ring-zinc-200">
        <p className="truncate"><b className="font-medium">What:</b> {what}</p>
        <p className={cx(crit && 'text-rose-800')}><b className="font-medium">Effect:</b> {effect}</p>
      </div>
      <div data-ann="actions" className="sticky top-0 z-10 border-y border-zinc-200 bg-white/95 px-6 py-3 backdrop-blur">
        {r ? <div data-ann="outcome" aria-live="polite" className={cx('rounded-lg px-3 py-2.5', r.state === 'failed' ? 'bg-rose-50' : r.state === 'unknown' ? 'bg-amber-50 ring-1 ring-amber-300' : r.state === 'running' ? 'bg-indigo-50' : 'bg-zinc-50')}><RunLine r={r} />
          {r.state === 'unknown' && <>
            <p className="mt-1.5 text-xs text-amber-900">No retry from here: running it again could deploy twice. Check the live state first.</p>
            <div className="mt-2 flex gap-2"><Button size="sm" v="primary" onClick={() => s.checkLive(g)}>Check live state</Button>{ses && <Button size="sm" v="ghost" onClick={() => s.openSessions(ses.id)}>Ask the session to check</Button>}</div></>}
          {r.state === 'failed' && <div className="mt-2 flex gap-2">{ses && <Button size="sm" onClick={() => s.openSessions(ses.id)}>Ask the session what happened</Button>}</div>}
        </div> : g.stale ? (
          <div data-ann="stale" className="space-y-2">
            <p className="flex items-start gap-2 rounded-lg bg-amber-50 px-3 py-2.5 text-[13px] text-amber-900 ring-1 ring-amber-300"><AlertTriangle className="mt-0.5 size-4 shrink-0" />{g.staleWhy ?? 'Its source changed since the request was made.'} It cannot be authorized as is.</p>
            <div className="flex gap-2"><Button v="primary" onClick={() => s.recheck(g)}>Re-check</Button><Button onClick={() => s.dismiss(g)}>Dismiss</Button></div>
          </div>
        ) : mode !== 'none' ? (
          <div>
            <textarea autoFocus rows={3} value={text} onChange={(e) => setText(e.target.value)} placeholder={mode === 'answer' ? 'Your answer to the agent, e.g. “Do it after 18:00”' : 'Why you refuse (optional, the agent reads it)'}
              className="w-full resize-none rounded-lg border border-zinc-200 px-3 py-2 text-[13px] outline-none focus:border-indigo-400 focus:ring-2 focus:ring-indigo-100" />
            <div className="mt-2 flex justify-end gap-2"><Button v="ghost" onClick={() => setMode('none')}>Cancel</Button>
              {mode === 'answer' ? <Button v="primary" disabled={!text} onClick={() => s.act(g, 'answer', text)}>Send answer</Button> : <Button v="danger" onClick={() => s.act(g, 'refuse', text)}>Refuse</Button>}</div>
          </div>
        ) : (
          <div className="space-y-3">
            <div className="flex flex-wrap items-center gap-2">
              {g.form === 'decision' ? <span className="text-[13px] text-zinc-600">Choose an option below, or:</span>
                : cl ? (confirmClose ? <span className="flex items-center gap-2 text-[13px] text-amber-900">{cl.filter((c) => !c.done).length} sub-steps not ticked. Close anyway?
                    <Button size="sm" v="primary" onClick={() => s.act(g, 'done')}>Close anyway</Button><Button size="sm" v="ghost" onClick={() => setConfirmClose(false)}>Cancel</Button></span>
                  : cl.every((c) => c.done) ? <Button v="primary" onClick={() => s.act(g, 'done')}><Check className="size-4" />Complete and close</Button>
                  : <Button onClick={() => setConfirmClose(true)}><Check className="size-4" />Close</Button>)
                : g.form === 'by_hand' || g.mine ? <><Button v="primary" onClick={() => s.act(g, 'done')}><Check className="size-4" />Mark done</Button>{g.form === 'by_hand' && <Button data-open-term onClick={openTerm}><TermIcon className="size-4" />Terminal</Button>}</>
                : <Button data-go data-ann="go" v={g.risk === 'high' || crit ? 'risky' : 'primary'} onClick={() => s.act(g, 'authorize')}>{crit ? <Fingerprint className="size-4" /> : <Check className="size-4" />}{crit ? 'Authorize (Touch ID)' : isMerge ? 'Authorize merge' : 'Authorize'}</Button>}
              {!g.mine && !cl && g.form !== 'by_hand' && <Button data-ann="refuse" v="danger" onClick={() => setMode('refuse')}><X className="size-4" />Refuse</Button>}
              {!g.mine && <Button onClick={() => setMode('answer')}><MessageSquare className="size-4" />Answer</Button>}
            </div>
            <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-[13px]">
              <span className="flex items-center gap-1 text-zinc-500" title="Moves it down your list; the agent keeps waiting"><CalendarClock className="size-3.5" />Remind me:</span>
              {['in 1 hour', 'this afternoon', 'tomorrow'].map((d) => <button key={d} className="text-zinc-600 underline-offset-2 hover:text-zinc-900 hover:underline cursor-pointer" onClick={() => s.act(g, 'defer', d)}>{d}</button>)}
              {pr && <a className="ml-auto inline-flex items-center gap-1 text-zinc-600 hover:text-zinc-900" href={`https://github.com/${pr[0]}/pull/${pr[1]}`} target="_blank"><ExternalLink className="size-3.5" />Open on GitHub</a>}
            </div>
            {crit ? <p className="text-xs text-rose-700">Critical target “{crit}” (<button className="underline cursor-pointer" onClick={() => { close(); s.go('settings', null) }}>Settings › Safety</button>): Touch ID before the order, every time, even with the window open.</p>
              : !g.mine && g.form === 'authorize' && <p className="text-xs text-zinc-500">{s.presence ? `Touch ID window open (${s.presence} min left): no touch needed.` : 'Touch ID is asked once, then the window stays open 15 min.'}</p>}
          </div>
        )}
      </div>

      {!g.mine && (
        <Section title="What will happen">
          {g.form === 'authorize' && <>
            {g.stale && <p className="mb-1 text-xs font-medium text-amber-800">Obsolete: its source changed, this command will not run.</p>}
            <pre data-ann="command" className={cx('overflow-x-auto rounded-lg px-3.5 py-2.5 font-mono text-[12.5px]', g.stale ? 'bg-zinc-100 text-zinc-500 line-through' : 'bg-[#18181b] text-[#f4f4f5]')}>$ {g.command}</pre>
            <dl className="mt-3 grid grid-cols-[120px_1fr] gap-y-1.5 text-[13px]">
              <dt className="text-zinc-500">Where</dt><dd>{g.project}{g.scope && <> · {g.scope === 'production' ? 'live product' : g.scope === 'preprod' ? 'test environment' : g.scope === 'merge' ? 'main branch' : 'draft'}</>}</dd>
              {g.scope && <><dt className="text-zinc-500">Effect</dt><dd>{IMPACT[g.scope]}</dd></>}
              {crit && <><dt className="text-zinc-500">Critical target</dt><dd className="font-medium text-rose-700">{crit}</dd></>}
              {g.handed && <><dt className="text-zinc-500">Origin</dt><dd>You handed this merge to an agent from the PR panel</dd></>}
              {pr && <><dt className="text-zinc-500">Pull request</dt><dd><a className="inline-flex items-center gap-1 text-indigo-600 hover:underline" href={`https://github.com/${pr[0]}/pull/${pr[1]}`} target="_blank">{pr[0]} #{pr[1]}<ArrowUpRight className="size-3" /></a></dd></>}
            </dl>
          </>}
          {(g.form === 'decision' || g.form === 'checklist') && <p className="text-[15px] font-medium">{g.command}</p>}
          {g.form === 'decision' && !r && <div data-ann="options" className="mt-3 space-y-2">{g.options.map((o) => (
            <div key={o.key} className="flex items-center gap-3 rounded-lg border border-zinc-200 px-3 py-2">
              <span className="flex-1 text-[13px] font-medium">{o.label}</span>
              <Button size="sm" v="primary" onClick={() => s.act(g, 'answer', o.label)}>Choose</Button>
            </div>))}</div>}
          {g.form === 'by_hand' && <>
            <p className="mb-2 text-[13px] text-zinc-600">Agents cannot do this: it involves a secret. Follow these steps, then mark it done.</p>
            <ol className="space-y-1.5">{g.steps.map((st, i) => <li key={st} className="flex gap-2.5 text-[13px]"><span className="grid size-5 shrink-0 place-items-center rounded-full bg-zinc-100 text-[11px] font-medium">{i + 1}</span>{st}</li>)}</ol>
            <div className="mt-3 flex items-center gap-3">
              <Button size="sm" onClick={openTerm}><TermIcon className="size-3.5" />Open a terminal here</Button>
              {g.address && <a href={g.address} target="_blank" className="inline-flex items-center gap-1 text-[13px] text-indigo-600 hover:underline">Open the console<ArrowUpRight className="size-3" /></a>}
            </div>
          </>}
        </Section>
      )}

      {cl && (
        <Section ann="checklist" title={`Sub-steps · ${cl.filter((c) => c.done).length}/${cl.length} done`}>
          <ul className="space-y-1">{cl.map((c) => (
            <li key={c.id}><label className="flex cursor-pointer items-center gap-3 rounded-md px-2 py-1.5 hover:bg-zinc-50">
              <input type="checkbox" checked={c.done} onChange={() => s.tick(c.id)} className="size-4 accent-violet-600" />
              <span className={cx('text-[13px]', c.done && 'text-zinc-500 line-through')}>{c.text}</span>
            </label></li>))}</ul>
          <form className="mt-2 flex gap-2" onSubmit={(e) => { e.preventDefault(); if (step.trim()) { s.addStep(g.id, step.trim()); setStep('') } }}>
            <input value={step} onChange={(e) => setStep(e.target.value)} placeholder="Add a sub-step" className="h-8 flex-1 rounded-md border border-zinc-200 bg-white px-2.5 text-[13px] outline-none focus:border-indigo-400" />
            <Button size="sm" type="submit" disabled={!step.trim()}>Add</Button>
          </form>
          <p className="mt-2 text-xs text-zinc-500">Ticks and added sub-steps are shared with the session that asked.</p>
        </Section>
      )}

      {whyOf(g) && <Section ann="why" title="Why it asks"><p className="text-[13px] leading-relaxed text-zinc-700">{whyOf(g)}</p></Section>}

      {ses && (
        <Section ann="session" title={g.orch ? 'The orchestrator that asked' : 'The session that asked'}>
          <div className="rounded-lg border border-zinc-200 p-3">
            <div className="flex items-center justify-between"><span className="flex items-center gap-2 font-medium"><Bot className="size-4 text-zinc-500" />{ses.name}</span><StateBadge s={ses.state} /></div>
            <ol className="mt-2 space-y-1 border-l border-zinc-200 pl-3">{ses.log.map((l) => <li key={l} className="text-xs text-zinc-600">{l}</li>)}</ol>
            <div className="mt-3 flex gap-2">
              <Button size="sm" onClick={() => s.openSessions(ses.id)}><TerminalSquare className="size-3.5" />Enter the session</Button>
              <Button size="sm" v="ghost" onClick={() => setMode('answer')}><MessageSquare className="size-3.5" />Answer it</Button>
            </div>
          </div>
        </Section>
      )}

      {!g.mine && (
        <Section ann="knowledge" title={`What ${g.project} knows about this`}>
          {notes.length ? <ul className="space-y-1">{(allNotes ? notes : notes.slice(0, 2)).map((n) => (
            <li key={n.id}><NoteLink id={n.id} onNavigate={close}><button className="group flex w-full items-start gap-2.5 rounded-md p-2 text-left hover:bg-zinc-50 cursor-pointer">
              <BookOpen className="mt-0.5 size-4 shrink-0 text-zinc-500" /><span><span className="font-medium group-hover:text-indigo-700">{n.title}</span>{!n.project && <span className="ml-1.5 text-[11px] text-sky-700">Global</span>}{allNotes && <span className="block text-xs text-zinc-500">{n.body}</span>}</span>
            </button></NoteLink></li>))}
            {notes.length > 0 && !allNotes && <li><button onClick={() => setAllNotes(true)} className="px-2 text-xs text-indigo-600 hover:underline cursor-pointer">{notes.length > 2 ? `Show ${notes.length - 2} more and the summaries` : 'Show the summaries'}</button></li>}</ul>
            : <p className="text-[13px] text-zinc-500">No note in this project mentions this request.</p>}
        </Section>
      )}

    </Sheet>
  )
}
