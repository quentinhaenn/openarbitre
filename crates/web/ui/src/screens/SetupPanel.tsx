// Project setup (ST-100): one pass over all repositories, one review of all pending items, one validation.
import { useState } from 'react'
import { post, type Obj } from '../api.ts'
import { outcomeLine } from '../card.ts'
import { canValidate, groups, label, plan, SHOW, startPlan, toSetup, validate, type SetupRepo } from '../setup.ts'
import { useRead, useStore } from '../store.tsx'
import { Badge, Button, Card, CardHead, Loading } from '../ui.tsx'

const WHY: Record<string, string> = { kind_unknown: 'kind not in the memory vocabulary', text_invalid: 'empty or too long', file_outside: 'file outside the repository', files_missing: 'files not found', epic_invalid: 'incomplete epic' }

/** "14 knowledge (kind not in the memory vocabulary)": one entry per what and reason. */
const leftOut = (ds: { what: string; reason: string }[]) => {
  const n = new Map<string, number>()
  for (const d of ds) {
    const k = `${d.what} (${WHY[d.reason] ?? d.reason})`
    n.set(k, (n.get(k) ?? 0) + 1)
  }
  return [...n].map(([k, c]) => `${c} ${k}`).join(', ')
}

const kk = (x: SetupRepo, id: string) => `${x.key}/${id}`

export function SetupPanel({ project }: { project: string }) {
  const { can, reopenWindow, runInWindow, run, setSay } = useStore()
  const real = can([SHOW]).real
  const r = useRead(SHOW, { project }, real)
  const [sure, setSure] = useState(false)
  const [ticked, setTicked] = useState<Set<string>>(new Set())
  const [edits, setEdits] = useState<Record<string, string>>({})
  const [failed, setFailed] = useState<Record<string, string>>({})
  const [busy, setBusy] = useState(false)
  if (!real) return null
  if (!r) return <Loading />
  const repos = r.ok ? toSetup(r.data) : []
  const say = (t: string) => setSay({ ok: false, text: t })
  const untrusted = repos.filter((x) => !x.trusted)
  const flip = (id: string) => setTicked((t) => { const n = new Set(t); if (!n.delete(id)) n.add(id); return n })
  const tick = (ids: string[]) => setTicked((t) => (ids.every((i) => t.has(i)) ? new Set([...t].filter((i) => !ids.includes(i))) : new Set([...t, ...ids])))

  // First call opens the Touch ID window, the others ride on it.
  const chain = async (calls: { action: string; input: Obj }[], why: string) => {
    let first = true
    let bad = false
    for (const c of calls) {
      const res = await (first ? ((first = false), runInWindow(c.action, c.input, why)) : run(c.action, c.input))
      if (res === null) { say('Nothing was sent: the window closed or another action is running.'); bad = true; break }
      if (!res.ok) { say(outcomeLine(res).text); bad = true; break }
    }
    return !bad
  }
  const startAll = async () => {
    setSure(false)
    await chain(startPlan(project, repos), `Open the Touch ID window to trust and set up ${repos.length} repositories of ${project}.`)
  }
  const mine = repos.map((x) => ({ x, calls: plan(project, x, x.items, new Set(x.items.filter((i) => ticked.has(kk(x, i.id))).map((i) => i.id)), Object.fromEntries(x.items.filter((i) => edits[kk(x, i.id)] !== undefined).map((i) => [i.id, edits[kk(x, i.id)]]))).filter(() => canValidate(x)) }))
  const total = mine.reduce((n, m) => n + m.calls.length, 0)
  const validateIt = async () => {
    if (total === 0 || busy) return
    setBusy(true)
    try {
      if (!(await reopenWindow(`Open the Touch ID window to validate ${total} item(s) of ${project}.`))) return
      const write = (a: string, i: Obj) => post(a, i).catch(() => null)
      const mark = (a: string, i: Obj) => runInWindow(a, i, `Open the Touch ID window to validate ${total} item(s) of ${project}.`)
      const bad: Record<string, string> = {}
      const done = new Set<string>()
      for (const m of mine) {
        for (const o of await validate(project, m.x, m.calls, write, mark)) {
          if (o.why) bad[kk(m.x, o.id)] = o.why
          if (o.ok) done.add(kk(m.x, o.id))
        }
      }
      setFailed(bad)
      setTicked((t) => new Set([...t].filter((id) => !done.has(id))))
    } finally {
      setBusy(false)
    }
  }
  const anyPending = repos.some((x) => groups(x).length > 0)

  return (
    <div className="space-y-4">
      <Card className="overflow-hidden">
        <CardHead title="Set up this project" sub={`${repos.length} declared ${repos.length === 1 ? 'repository' : 'repositories'}. One action trusts and starts the setup of all of them.`} right={
          <Button size="sm" v="primary" disabled={startPlan(project, repos).length === 0} onClick={() => setSure(true)}>
            {untrusted.length ? 'Trust all and set up' : 'Set up again'}
          </Button>
        } />
        <ul className="divide-y divide-zinc-100 border-t border-zinc-100">
          {repos.map((x) => (
            <li key={x.key} className="flex flex-wrap items-center gap-2 px-4 py-2 text-[13px]">
              <code className="font-mono text-xs">{x.repo}</code>
              {x.trusted ? <Badge className="bg-emerald-50 text-emerald-900">Trusted</Badge> : <Badge className="bg-amber-50 text-amber-900">Not trusted</Badge>}
              <span className="text-zinc-600">{x.summary || `Setup: ${x.state === 'none' ? 'not started' : x.state}`}</span>
              {x.trusted && (
                <Button size="sm" className="ml-auto" onClick={() => void chain([{ action: 'agents.trust.set', input: { project, repo: x.repo, trusted: 'no' } }], `Open the Touch ID window to stop trusting ${x.repo}.`)}>Stop trusting</Button>
              )}
            </li>
          ))}
        </ul>
        {sure && (
          <div className="space-y-2 border-t border-zinc-100 bg-amber-50 px-4 py-3 text-[13px]">
            {untrusted.length > 0 ? <p>You are about to trust these repositories: setup agents will read them.</p> : <p>All repositories are already trusted. Setup will start again on each one that is not running.</p>}
            <ul className="list-disc pl-5">{untrusted.map((x) => <li key={x.key}><code className="font-mono text-xs">{x.repo}</code></li>)}</ul>
            <div className="flex gap-2">
              <Button size="sm" v="primary" onClick={() => void startAll()}>Confirm and use Touch ID</Button>
              <Button size="sm" onClick={() => setSure(false)}>Cancel</Button>
            </div>
          </div>
        )}
      </Card>
      {anyPending && (
        <Card className="overflow-hidden">
          <CardHead title="Review the proposal" sub="Tick what is right, fix the text if needed, then validate once: knowledge goes to memory, epics are opened. Unticked items stay here." right={
            <Button size="sm" v="primary" disabled={busy || total === 0} onClick={() => void validateIt()}>Validate {total} ticked</Button>
          } />
          {repos.map((x) => groups(x).length > 0 && (
            <section key={x.key} className="border-t border-zinc-100">
              <h3 className="bg-zinc-50 px-4 py-1.5 font-mono text-xs font-medium text-zinc-800">{x.repo}{!x.trusted && <span className="ml-2 font-sans text-amber-900">not trusted: cannot validate</span>}</h3>
              {groups(x).map((g) => {
                const ids = g.items.map((i) => kk(x, i.id))
                return (
                  <div key={g.kind}>
                    <div className="flex items-center gap-2 px-4 pt-2 text-xs text-zinc-600">
                      <Badge className="bg-zinc-100 text-zinc-800">{g.kind}</Badge>
                      <span>{g.items.length}</span>
                      <Button size="sm" className="ml-auto" onClick={() => tick(ids)}>{ids.every((i) => ticked.has(i)) ? 'Untick' : 'Tick'} all {g.kind}</Button>
                    </div>
                    <ul className="divide-y divide-zinc-100">
                      {g.items.map((i) => {
                        const id = kk(x, i.id)
                        const text = edits[id] ?? i.text
                        return (
                          <li key={id} className="flex items-start gap-3 px-4 py-2">
                            <input type="checkbox" className="mt-1.5" aria-label={`Validate ${i.id}`} checked={ticked.has(id)} onChange={() => flip(id)} />
                            <div className="min-w-0 flex-1 space-y-1">
                              {(label(i) || failed[id]) && (
                                <div className="flex items-center gap-2 text-xs">
                                  {label(i) && <span className="font-medium text-amber-900">{label(i)}</span>}
                                  {failed[id] && <span className="font-medium text-rose-800">{failed[id]}</span>}
                                </div>
                              )}
                              <textarea className="w-full resize-y rounded border border-zinc-300 px-2 py-1 text-sm leading-snug" rows={Math.ceil(text.length / 100) + text.split('\n').length - 1} value={text} onChange={(e) => setEdits((d) => ({ ...d, [id]: e.target.value }))} />
                              <div className="flex flex-wrap gap-1">
                                {i.files.map((f) => <code key={f} className="rounded bg-zinc-100 px-1.5 py-0.5 font-mono text-[11px] text-zinc-600">{f}</code>)}
                                {i.kind === 'epic' && <span className="text-xs text-zinc-600">{i.milestone} · {i.stories.join(', ')}</span>}
                              </div>
                            </div>
                          </li>
                        )
                      })}
                    </ul>
                  </div>
                )
              })}
            </section>
          ))}
        </Card>
      )}
      {repos.filter((x) => x.dropped.length > 0).map((x) => <p key={x.key} className="px-1 text-xs text-zinc-600">Left out by arbitre in {x.repo}: {leftOut(x.dropped)}</p>)}
    </div>
  )
}
