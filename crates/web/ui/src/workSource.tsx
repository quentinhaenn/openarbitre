// The Work rows, read once for Work and Needs you: observed sessions, declared stories, or the labelled fixture (`?m=fixture`).
import { useEffect, useRef, useState } from 'react'
import { list } from './api.ts'
import type { Card } from './card.ts'
import type { Awaited } from './results.ts'
import { toSession, type Session } from './model.ts'
import { useRoute } from './route.ts'
import { useScope } from './scope.ts'
import { CHANTIER_LIST } from './progress.ts'
import { itemVerbs, sessionVerbs } from './pilotWrites.ts'
import { toView } from './view.ts'
import { useProjects, useRead, useStore } from './store.tsx'
import { useStories } from './screens/Story.tsx'
import { buildRows, lastKnownLine, steady, type WorkRow } from './work.ts'
import { workFixture } from './workFixture.ts'
import { scopeWork } from './workScope.ts'

const VISIT = 'anvil.work.visit'
const readVisit = () => Number(localStorage.getItem(VISIT)) || 0

/** `cards` and `results` are the fixture's requests and results; `rows` is null until the sessions are read; `fixture` when the labelled fixture stands in; `viewRead` when the served blocking views are in, `settled` when nothing more is awaited. */
export function useWorkRows(save = false, proj = ''): { rows: WorkRow[] | null; sessions: Session[]; cards: Card[]; results: Awaited[]; fixture: boolean; off: boolean; viewRead: boolean; settled: boolean; stale: string } {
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
  if (fixture) { const f = workFixture(Date.now()); return { rows: buildRows(f.sessions, f.stories, Date.now(), seen.visit || Date.now() - 3600_000, f.views), sessions: f.sessions, cards: f.cards, results: f.results, fixture, off: false, viewRead: true, settled: true, stale: '' } }
  if (!r?.ok) return { rows: null, sessions: [], cards: [], results: [], fixture, off, viewRead: false, settled: false, stale: '' }
  const { sessions, stories: told, views } = scopeWork({
    sessions: list(r.data, 'sessions').flatMap((o) => { const s = toSession(o); return s ? [{ ...s, verbs: sessionVerbs(o) }] : [] }),
    stories: stories ?? [],
    views: (c?.ok ? list(c.data, 'chantiers') : []).flatMap((o) => { const v = toView(o); return v ? [{ ...v, verbs: itemVerbs(o) }] : [] }),
  }, scope, proj, pr.data)
  return { rows: buildRows(sessions, told, seen.at, seen.visit || Infinity, views), sessions, cards: [], results: [], fixture, off, viewRead: c?.ok === true, settled: !!c || !st.can([CHANTIER_LIST]).real, stale: lastKnownLine(st.conn, true) }
}

/** The rows keep their place while focus is in the list (`data-rows`): moving one would take the keyboard from a note being typed. */
export function useSteady(rows: WorkRow[]): WorkRow[] {
  const was = useRef<string[]>([])
  const out = document.activeElement?.closest('[data-rows]') ? steady(rows, was.current) : rows
  useEffect(() => { was.current = out.map((r) => r.key) })
  return out
}
