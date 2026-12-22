// The Work rows, read once for Work and Needs you: observed sessions, declared stories, or the labelled fixture (`?m=fixture`).
import { useEffect, useState } from 'react'
import { list } from './api.ts'
import { toSession, type Session } from './model.ts'
import { useRoute } from './route.ts'
import { inScope, useScope } from './scope.ts'
import { placement, sessionsInScope } from './projects.ts'
import { CHANTIER_LIST, ofProject } from './progress.ts'
import { itemVerbs, sessionVerbs } from './pilotWrites.ts'
import { toView } from './view.ts'
import { useProjects, useRead, useStore } from './store.tsx'
import { useStories } from './screens/Story.tsx'
import { buildRows, type WorkRow } from './work.ts'
import { workFixture } from './workFixture.ts'

const VISIT = 'anvil.work.visit'
const readVisit = () => Number(localStorage.getItem(VISIT)) || 0

/** `rows` is null until the sessions are read; `fixture` when the labelled fixture stands in; `viewRead` when the served blocking views are in. */
export function useWorkRows(save = false, proj = ''): { rows: WorkRow[] | null; sessions: Session[]; fixture: boolean; off: boolean; viewRead: boolean } {
  const st = useStore()
  const fixture = useRoute().m === 'fixture'
  const r = useRead('agents.session.list')
  const pr = useProjects()
  const [scope] = useScope()
  const stories = useStories((pr.data?.projects ?? []).flatMap((p) => p.repos))
  const c = useRead(CHANTIER_LIST, {}, st.can([CHANTIER_LIST]).real)
  const [seen, setSeen] = useState(() => ({ at: Date.now(), visit: readVisit() }))
  useEffect(() => { if (r) setSeen((s) => ({ ...s, at: Date.now() })) }, [r])
  useEffect(() => { // the visit is the moment the pilot leaves the page
    const stamp = () => { if (save && !fixture) localStorage.setItem(VISIT, String(Date.now())) }
    addEventListener('pagehide', stamp)
    return () => { removeEventListener('pagehide', stamp); stamp() }
  }, [fixture, save])
  const off = !st.can(['agents.session.list']).real
  if (fixture) { const f = workFixture(Date.now()); return { rows: buildRows(f.sessions, f.stories, Date.now(), seen.visit || Date.now() - 3600_000, f.views), sessions: f.sessions, fixture, off: false, viewRead: true } }
  if (!r?.ok) return { rows: null, sessions: [], fixture, off, viewRead: false }
  const inProj = sessionsInScope(list(r.data, 'sessions').flatMap((o) => { const s = toSession(o); return s ? [{ ...s, verbs: sessionVerbs(o) }] : [] }), scope, pr.data)
  const sessions = proj ? inProj.filter((s) => placement(pr.data).session(s.id) === proj) : inProj
  const repos = pr.data?.projects.find((p) => p.name === proj)?.repos ?? []
  // A view whose project cannot be placed shows only when nothing filters.
  const views = (c?.ok ? list(c.data, 'chantiers') : []).flatMap((o) => { const v = toView(o); return v ? [{ ...v, verbs: itemVerbs(o) }] : [] }).filter((v) => {
    const at = pr.data?.projects.find((p) => p.name === v.project)
    if (!at) return !proj && !scope.project && scope.env === 'all'
    return (!proj || proj === at.name) && inScope(scope, { env: at.environment || undefined, project: at.name })
  })
  return { rows: buildRows(sessions, proj && stories ? ofProject(stories, repos) : (stories ?? []), seen.at, seen.visit || Infinity, views), sessions, fixture, off, viewRead: c?.ok === true }
}
