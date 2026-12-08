// Project setup (ST-78): trust a repository, start the read-only setup, review the proposal 20 items a page, validate the ticked ones.
import { useState } from 'react'
import { type Obj } from '../api.ts'
import { outcomeLine } from '../card.ts'
import { canSetup, canValidate, label, paged, pending, plan, SHOW, toSetup, validate, type SetupRepo } from '../setup.ts'
import { useRead, useStore } from '../store.tsx'
import { Badge, Button, Card, CardHead, Loading } from '../ui.tsx'

export function SetupPanel({ project }: { project: string }) {
  const { can, runInWindow, run, setSay } = useStore()
  const real = can([SHOW]).real
  const r = useRead(SHOW, { project }, real)
  if (!real) return null
  if (!r) return <Loading />
  const repos = r.ok ? toSetup(r.data) : []
  return (
    <div className="space-y-4">
      {repos.map((x) => (
        <Repo key={x.key} project={project} x={x} runInWindow={runInWindow} run={run} say={(t) => setSay({ ok: false, text: t })} />
      ))}
    </div>
  )
}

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

type Exec = (action: string, input: Obj, why: string) => ReturnType<ReturnType<typeof useStore>['runInWindow']>

function Repo({ project, x, runInWindow, run, say }: { project: string; x: SetupRepo; runInWindow: Exec; run: ReturnType<typeof useStore>['run']; say: (t: string) => void }) {
  const [page, setPage] = useState(0)
  const [ticked, setTicked] = useState<Set<string>>(new Set())
  const [edits, setEdits] = useState<Record<string, string>>({})
  const [failed, setFailed] = useState<Record<string, string>>({})
  const [busy, setBusy] = useState(false)
  const pages = paged(pending(x))
  const cur = pages[Math.min(page, Math.max(pages.length - 1, 0))] ?? []
  const flip = (id: string) => setTicked((t) => { const n = new Set(t); if (!n.delete(id)) n.add(id); return n })

  const gesture = async (action: string, input: Obj, why: string) => {
    const res = await runInWindow(action, input, why)
    if (res === null) say('Nothing was sent: the window closed or another action is running.')
    else if (!res.ok) say(outcomeLine(res).text)
  }
  const validateIt = async () => {
    const calls = plan(project, x, cur, ticked, edits)
    if (calls.length === 0 || !canValidate(x) || busy) return
    setBusy(true)
    let first = true
    const exec = (a: string, i: Obj) => (first ? ((first = false), runInWindow(a, i, `Open the Touch ID window to validate ${calls.length} item(s) of ${x.repo}.`)) : run(a, i))
    const out = await validate(project, x, calls, exec)
    setFailed(Object.fromEntries(out.filter((o) => o.why).map((o) => [o.id, o.why])))
    setTicked((t) => new Set([...t].filter((id) => out.some((o) => o.id === id && !o.ok))))
    setBusy(false)
  }

  return (
    <Card className="overflow-hidden">
      <CardHead title={x.repo} sub={x.summary || `Setup: ${x.state === 'none' ? 'not started' : x.state}`} right={
        <span className="flex items-center gap-2">
          {x.trusted ? <Badge className="bg-emerald-50 text-emerald-900">Trusted</Badge> : null}
          <Button size="sm" onClick={() => gesture('agents.trust.set', { project, repo: x.repo, trusted: x.trusted ? 'no' : 'yes' }, `Open the Touch ID window to ${x.trusted ? 'stop trusting' : 'trust'} ${x.repo}.`)}>
            {x.trusted ? 'Stop trusting' : 'I trust this repository'}
          </Button>
          <Button size="sm" v="primary" disabled={!canSetup(x)} onClick={() => gesture('agents.setup.start', { project, repo: x.repo }, `Open the Touch ID window to set up ${project} from ${x.repo}.`)}>
            Set up this project
          </Button>
        </span>
      } />
      {pages.length > 0 && (
        <div className="border-t border-zinc-100">
          <p className="px-4 pt-2 text-xs text-zinc-600">The setup agent proposes what it learned about this repository. Tick what is right, fix the text if needed, then Validate ticked: knowledge goes to memory, epics are opened. Unticked items stay here.</p>
          <ul className="divide-y divide-zinc-100">
            {cur.map((i) => (
              <li key={i.id} className="flex items-start gap-3 px-4 py-2">
                <input type="checkbox" className="mt-1.5" aria-label={`Validate ${i.id}`} checked={ticked.has(i.id)} onChange={() => flip(i.id)} />
                <div className="min-w-0 flex-1 space-y-1">
                  <div className="flex items-center gap-2 text-xs text-zinc-600">
                    <Badge className="bg-zinc-100 text-zinc-800">{i.kind === 'epic' ? 'epic' : i.cls}</Badge>
                    <span>{i.id}</span>
                    {label(i) && <span className="font-medium text-amber-900">{label(i)}</span>}
                    {failed[i.id] && <span className="font-medium text-rose-800">{failed[i.id]}</span>}
                  </div>
                  <textarea className="w-full resize-y rounded border border-zinc-300 px-2 py-1 text-sm leading-snug" rows={Math.min(6, Math.ceil((edits[i.id] ?? i.text).length / 110))} value={edits[i.id] ?? i.text} onChange={(e) => setEdits((d) => ({ ...d, [i.id]: e.target.value }))} />
                  {i.files.length > 0 && <p className="font-mono text-xs text-zinc-600">{i.files.join(', ')}</p>}
                  {i.kind === 'epic' && <p className="text-xs text-zinc-600">{i.milestone} · {i.stories.join(', ')}</p>}
                </div>
              </li>
            ))}
          </ul>
          <div className="flex items-center gap-2 border-t border-zinc-100 px-4 py-2 text-xs text-zinc-600">
            <Button size="sm" disabled={page === 0} onClick={() => setPage(page - 1)}>Previous</Button>
            <span>Page {Math.min(page, pages.length - 1) + 1} of {pages.length}</span>
            <Button size="sm" disabled={page >= pages.length - 1} onClick={() => setPage(page + 1)}>Next</Button>
            <Button size="sm" className="ml-auto" onClick={() => setTicked((t) => new Set([...t, ...cur.map((i) => i.id)]))}>Tick this page</Button>
            <Button size="sm" v="primary" disabled={!canValidate(x) || busy || !cur.some((i) => ticked.has(i.id))} onClick={validateIt}>
              Validate ticked
            </Button>
          </div>
        </div>
      )}
      {x.dropped.length > 0 && <p className="border-t border-zinc-100 px-4 py-2 text-xs text-zinc-600">Left out by arbitre: {leftOut(x.dropped)}</p>}
    </Card>
  )
}
