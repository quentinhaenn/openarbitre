// Global prototype state: real reads polled every 3 s, every action is a local stub.
import { createContext, useContext, useEffect, useMemo, useState, type ReactNode } from 'react'
import { load, PRS, SESSIONS, type Gesture, type RunState, type Session } from './data'

export type Page = 'home' | 'today' | 'prs' | 'knowledge' | 'settings'

// Deep link for screenshots: #p=<project>&page=<page>&g=<rank of request>&s=1 (sessions sheet)
const H = new URLSearchParams(location.hash.slice(1))

function useStoreValue() {
  const [raw, setRaw] = useState<Gesture[]>([])
  const [loaded, setLoaded] = useState(false)
  const [err, setErr] = useState('')
  const [extra, setExtra] = useState<Gesture[]>([])
  const [runs, setRuns] = useState<Record<string, RunState>>({})
  const [project, setProject] = useState<string | null>(H.get('p'))
  const [page, setPage] = useState<Page>((H.get('page') as Page) ?? 'home')
  const [gestureId, setGestureId] = useState<string | null>(null)
  const [sessionsOpen, setSessionsOpen] = useState<{ focus?: string } | null>(H.get('s') ? { focus: H.get('s')! } : null)
  const [sessions, setSessions] = useState<Session[]>(SESSIONS)
  const [merged, setMerged] = useState<number[]>([])
  const [presence, setPresence] = useState(0) // minutes left in the Touch ID window, 0 = closed
  const [toast, setToast] = useState<{ text: string; tone?: 'ok' | 'err' } | null>(null)
  const [capacity, setCapacity] = useState(360) // minutes
  const [noteFocus, setNoteFocus] = useState<string | null>(null)

  useEffect(() => {
    let first = H.get('g')
    const t = () => load().then((g) => {
      setRaw(g); setErr(''); setLoaded(true)
      if (first) { setGestureId(g.filter((x) => !H.get('p') || x.project === H.get('p'))[+first]?.id ?? null); first = null }
    }).catch((e) => { setErr(String(e)); setLoaded(true) })
    t(); const i = setInterval(t, 3000); return () => clearInterval(i)
  }, [])

  const say = (text: string, tone?: 'ok' | 'err') => { setToast({ text, tone }); setTimeout(() => setToast(null), 4500) }
  const all = useMemo(() => [...extra, ...raw].sort((a, b) => b.score - a.score), [raw, extra])
  const open = all.filter((g) => !runs[g.id] || runs[g.id].state === 'running')
  const scoped = (gs: Gesture[]) => (project ? gs.filter((g) => g.project === project) : gs)

  const needPresence = (then: () => void) => {
    if (presence > 0) return then()
    say('Touch ID confirmed (stub). Presence window open for 15 min.', 'ok'); setPresence(15); then()
  }
  const act = (g: Gesture, verb: 'authorize' | 'refuse' | 'answer' | 'defer' | 'done', detail = '') => {
    if (verb === 'refuse') { setRuns((r) => ({ ...r, [g.id]: { state: 'refused', text: detail ? `Refused: “${detail}”. The agent is told.` : 'Refused. The agent is told.' } })); return say(`Refused “${g.title}”`) }
    if (verb === 'defer') { setRuns((r) => ({ ...r, [g.id]: { state: 'deferred', text: `Moved ${detail}` } })); return say(`“${g.title}” moved ${detail}`) }
    if (verb === 'answer') { setRuns((r) => ({ ...r, [g.id]: { state: 'answered', text: `Answer sent: ${detail}` } })); return say('Answer sent to the session', 'ok') }
    if (verb === 'done') { setRuns((r) => ({ ...r, [g.id]: { state: 'success', text: 'Marked done' } })); return say(`“${g.title}” done`, 'ok') }
    needPresence(() => {
      if (g.scope === 'production') say('Fresh Touch ID confirmed (stub): production is a critical target', 'ok')
      setRuns((r) => ({ ...r, [g.id]: { state: 'running', text: 'Running…' } }))
      setTimeout(() => setRuns((r) => ({ ...r, [g.id]: g.scope === 'production'
        ? { state: 'failed', text: 'Failed at step 2 of 3: the health check timed out. Nothing was switched; the old version still serves.' }
        : { state: 'success', text: 'Done. The session is told and carries on.' } })), 3500)
    })
  }
  const handMerge = (g: Gesture, n: string) => {
    setExtra((e) => [{ ...g, id: 'x-' + Date.now(), title: `An agent merges PR #${n} into main`, command: `gh pr merge ${n} --squash`, score: 75, risk: 'medium', age: 0 }, ...e])
    setRuns((r) => ({ ...r, [g.id]: { state: 'deferred', text: 'Handed to an agent: a new request waits for your go.' } }))
    say('A new request was added: an agent will merge once you authorize it')
  }
  const mergePr = (n: number) => needPresence(() => { setMerged((m) => [...m, n]); say(`PR #${n} merged into main`, 'ok') })

  return {
    all, open, loaded, err, runs, act, handMerge, scoped, project, setProject, page, setPage,
    go: (p: Page, proj: string | null | undefined = undefined) => { if (proj !== undefined) setProject(proj); setPage(p) },
    gesture: all.find((g) => g.id === gestureId) ?? null, openGesture: setGestureId,
    sessionsOpen, openSessions: (focus?: string) => setSessionsOpen({ focus }), closeSessions: () => setSessionsOpen(null),
    sessions, setSessions, prs: PRS.filter((p) => !merged.includes(p.n)), mergePr,
    presence, setPresence, capacity, setCapacity, toast, say, noteFocus, setNoteFocus,
  }
}

const Ctx = createContext<ReturnType<typeof useStoreValue> | null>(null)
export const StoreProvider = ({ children }: { children: ReactNode }) => <Ctx.Provider value={useStoreValue()}>{children}</Ctx.Provider>
export const useStore = () => useContext(Ctx)!
