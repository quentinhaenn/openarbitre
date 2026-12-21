// The Work rows, read once for Work and Needs you: observed sessions, declared stories, or the labelled fixture (`?m=fixture`).
import { useEffect, useState } from 'react'
import { list } from './api.ts'
import { toSession, type Session } from './model.ts'
import { useRoute } from './route.ts'
import { useScope } from './scope.ts'
import { placement, sessionsInScope } from './projects.ts'
import { ofProject } from './progress.ts'
import { useProjects, useRead, useStore } from './store.tsx'
import { useStories } from './screens/Story.tsx'
import { buildRows, type WorkRow } from './work.ts'
import { workFixture } from './workFixture.ts'

const VISIT = 'anvil.work.visit'
const readVisit = () => Number(localStorage.getItem(VISIT)) || 0

/** `rows` is null until the sessions are read; `fixture` when the labelled fixture stands in. */
export function useWorkRows(save = false, proj = ''): { rows: WorkRow[] | null; sessions: Session[]; fixture: boolean; off: boolean } {
  const st = useStore()
  const fixture = useRoute().m === 'fixture'
  const r = useRead('agents.session.list')
  const pr = useProjects()
  const [scope] = useScope()
  const stories = useStories((pr.data?.projects ?? []).flatMap((p) => p.repos))
  const [seen, setSeen] = useState(() => ({ at: Date.now(), visit: readVisit() }))
  useEffect(() => { if (r) setSeen((s) => ({ ...s, at: Date.now() })) }, [r])
  useEffect(() => { // the visit is the moment the pilot leaves the page
    const stamp = () => { if (save && !fixture) localStorage.setItem(VISIT, String(Date.now())) }
    addEventListener('pagehide', stamp)
    return () => { removeEventListener('pagehide', stamp); stamp() }
  }, [fixture, save])
  const off = !st.can(['agents.session.list']).real
  if (fixture) { const f = workFixture(Date.now()); return { rows: buildRows(f.sessions, f.stories, Date.now(), seen.visit || Date.now() - 3600_000), sessions: f.sessions, fixture, off: false } }
  if (!r?.ok) return { rows: null, sessions: [], fixture, off }
  const inProj = sessionsInScope(list(r.data, 'sessions').flatMap((o) => toSession(o) ?? []), scope, pr.data)
  const sessions = proj ? inProj.filter((s) => placement(pr.data).session(s.id) === proj) : inProj
  const repos = pr.data?.projects.find((p) => p.name === proj)?.repos ?? []
  return { rows: buildRows(sessions, proj && stories ? ofProject(stories, repos) : (stories ?? []), seen.at, seen.visit || Infinity), sessions, fixture, off }
}
