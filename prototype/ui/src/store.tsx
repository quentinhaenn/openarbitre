// Global prototype state: real reads polled every 3 s, every action is a local stub.
import { createContext, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from 'react'
import { FRICTIONS, required, type Friction, DEFAULT_PROFILES, effective, load, ORCH_CHAT, PROGRESS, type Story, type Zone, ORCH_GESTURES, PRS, SESSIONS, type Gesture, type RunState, type Session } from './data'

export type Page = 'home' | 'today' | 'prs' | 'knowledge' | 'progress' | 'story' | 'inbox' | 'settings'
export type Term = { id: string; title: string; cwd: string; prefill?: string; intro?: string[]; gestureId?: string; project: string | null }

// Deep link for screenshots: #p=<project>&page=<page>&g=<rank of request>&s=1 (sessions sheet)
const H = new URLSearchParams(location.hash.slice(1))
if (H.get('theme')) localStorage.setItem('theme', H.get('theme')!)
if (H.get('term')) setTimeout(() => (document.querySelector('[data-open-term]') as HTMLElement | null)?.click(), 1500)

function useStoreValue() {
  const [raw, setRaw] = useState<Gesture[]>([])
  const [loaded, setLoaded] = useState(false)
  const [err, setErr] = useState('')
  const [extra, setExtra] = useState<Gesture[]>(ORCH_GESTURES)
  const [orchChat, setOrchChat] = useState(ORCH_CHAT)
  const [profiles, setProfiles] = useState(DEFAULT_PROFILES)
  const [zoneOf, setZoneOf] = useState<Record<string, Zone>>({})
  const [newStories, setNewStories] = useState<Record<string, Story[]>>({})
  const [newTask, setNewTask] = useState<{ project: string; title?: string } | null>(H.get('nt') ? { project: H.get('p') ?? 'bulq-app', title: H.get('nt')! } : null)
  const [runs, setRuns] = useState<Record<string, RunState>>({})
  const [project, setProject] = useState<string | null>(H.get('p'))
  const [page, setPage] = useState<Page>((H.get('page') as Page) ?? 'home')
  const [gestureId, setGestureId] = useState<string | null>(null)
  const [sessionsOpen, setSessionsOpen] = useState<{ focus?: string } | null>(H.get('s') ? { focus: H.get('s')! } : null)
  const [sessions, setSessions] = useState<Session[]>(SESSIONS)
  const [merged, setMerged] = useState<number[]>([])
  const [presence, setPresence] = useState(0) // minutes left in the Touch ID window, 0 = closed
  const [toast, setToast] = useState<{ text: string; tone?: 'ok' | 'err' } | null>(null)
  const [terms, setTerms] = useState<Term[]>([])
  const [activeTerm, setActiveTerm] = useState<string | null>(null)
  const [dockOpen, setDockOpen] = useState(false)
  const [capacity, setCapacity] = useState(360) // minutes
  const [noteFocus, setNoteFocus] = useState<string | null>(H.get('note'))
  const [storyId, setStoryId] = useState<string | null>(H.get('story'))
  const [prId, setPrId] = useState<number | null>(H.get('pr') ? +H.get('pr')! : null)
  const [frictions, setFrictions] = useState<Friction[]>(FRICTIONS)
  const [capture, setCapture] = useState(false)
  const [planReview, setPlanReview] = useState<Record<string, 'approved' | 'changes'>>({})

  // Browser history: every place (screen, project, story, drawer, sessions panel, note) is one entry; Back restores it.
  const navKey = new URLSearchParams(Object.entries({ p: project, page: page === 'home' ? null : page, story: page === 'story' ? storyId : null,
    note: page === 'knowledge' ? noteFocus : null, gid: gestureId, pr: prId ? String(prId) : null, ses: sessionsOpen ? sessionsOpen.focus ?? '1' : null }).filter(([, v]) => v) as [string, string][]).toString()
  const labels = useRef<string[]>([])
  const [depth, setDepth] = useState(0)
  const firstNav = useRef(true)
  useEffect(() => {
    if (location.hash.slice(1) === navKey) { firstNav.current = false; return }
    const i = (history.state?.i ?? 0) + (firstNav.current ? 0 : 1)
    const where = { home: project ? 'Needs you' : 'Overview', today: 'Today', prs: 'Pull requests', knowledge: 'Knowledge', progress: 'Progress', story: storyId ?? 'Story', inbox: 'Inbox', settings: 'Settings' }[page]
    const g = gestureId && all.find((x) => x.id === gestureId)
    labels.current[i] = g ? `“${g.title}”` : prId ? `PR #${prId}` : sessionsOpen ? 'Sessions' : `${project ?? 'All projects'} · ${where}`
    if (firstNav.current) history.replaceState({ i }, '', '#' + navKey)
    else history.pushState({ i }, '', '#' + navKey)
    firstNav.current = false
    setDepth(i)
  }, [navKey])
  useEffect(() => {
    const on = () => {
      const h = new URLSearchParams(location.hash.slice(1))
      setProject(h.get('p')); setPage((h.get('page') as Page) ?? 'home'); setStoryId(h.get('story')); setNoteFocus(h.get('note'))
      setGestureId(h.get('gid')); setPrId(h.get('pr') ? +h.get('pr')! : null); setSessionsOpen(h.get('ses') ? { focus: h.get('ses') === '1' ? undefined : h.get('ses')! } : null)
      setDepth(history.state?.i ?? 0)
    }
    addEventListener('popstate', on); return () => removeEventListener('popstate', on)
  }, [])

  useEffect(() => {
    let first = H.get('g')
    const t = () => load().then((g) => {
      setRaw(g); setErr(''); setLoaded(true)
      if (first) { setGestureId(g.filter((x) => !H.get('p') || x.project === H.get('p'))[+first]?.id ?? null); first = null }
    }).catch((e) => { setErr(String(e)); setLoaded(true) })
    t(); const i = setInterval(t, 3000); return () => clearInterval(i)
  }, [])

  const reviewPlan = (id: string, v: 'approved' | 'changes', why = '') => {
    setPlanReview((m) => ({ ...m, [id]: v }))
    const g = extra.find((x) => x.planOf === id)
    if (g) setRuns((r) => ({ ...r, [g.id]: { state: 'answered', text: v === 'approved' ? 'Plan approved' : 'Changes requested' } }))
    say(v === 'approved' ? `${id}: plan approved, the orchestrator starts the build` : `${id}: changes requested${why ? ` (“${why}”)` : ''}; the orchestrator reworks the plan`, 'ok')
  }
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
    if (verb === 'answer' && g.planOf) { reviewPlan(g.planOf, 'approved'); setRuns((r) => ({ ...r, [g.id]: { state: 'answered', text: 'Plan approved: the build starts' } })); return }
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
    depth, labels, storyId,
    openStory: (project: string, id: string) => { setGestureId(null); setProject(project); setStoryId(id); setPage('story') },
    profiles, setProfiles, setZone: (id: string, z: Zone) => setZoneOf((m) => ({ ...m, [id]: z })),
    storiesOf: (p: string): Story[] => [...(PROGRESS[p] ?? []), ...(newStories[p] ?? [])].map((x) => {
      const z = zoneOf[x.id] ?? x.zone; const r = planReview[x.id]
      let y: Story = { ...x, zone: z }
      if (r === 'approved') { const steps = [...x.steps]; steps[3] = 'done'; const nx = steps.findIndex((_, i) => i > 3 && required(profiles[z], i)); if (nx > 0) steps[nx] = 'progress'; y = { ...y, steps, wait: null } }
      if (r === 'changes') { const steps = [...x.steps]; steps[3] = 'progress'; y = { ...y, steps, wait: null } }
      return { ...effective(y, profiles[z]), planReview: r ?? (x.plan && x.steps[3] === 'waiting' ? 'waiting' as const : undefined) }
    }),
    reviewPlan, prId, openPr: (n: number | null) => setPrId(n), frictions, setFrictions, capture, setCapture,
    whereLabel: () => { const g = gestureId && all.find((x) => x.id === gestureId); return [project ?? 'All projects', page === 'story' ? storyId : ({ home: project ? 'Needs you' : 'Overview' } as Record<string, string>)[page] ?? page[0].toUpperCase() + page.slice(1), g ? `“${g.title}”` : null].filter(Boolean).join(' · ') },
    navKey,
    newTask, setNewTask,
    addStory: (p: string, x: Story) => { setNewStories((m) => ({ ...m, [p]: [...(m[p] ?? []), x] })); setNewTask(null); say(`${x.id} started in zone ${x.zone}: the orchestrator writes the first step`, 'ok') },
    orchChat, tellOrch: (p: string, t: string) => {
      setOrchChat((c) => ({ ...c, [p]: [...(c[p] ?? []), { me: true, t }, { me: false, t: 'Noted. I will fold it into the current story and tell you if it changes the plan. (stub)' }] }))
    },
    orchestratorOf: (p: string) => sessions.find((x) => x.orchestrator && x.project === p),
    startOrch: (p: string) => { setSessions((all) => [{ id: 'o-' + p, orchestrator: true, project: p, name: 'Orchestrator', state: 'working', tool: 'Claude', since: 'now', note: 'Reading the C-TDD files of the project…', log: ['Started by you'] }, ...all]); say(`The ${p} orchestrator is starting`, 'ok') },
    terms, activeTerm, setActiveTerm, dockOpen, setDockOpen,
    openTerminal: (t: Omit<Term, 'id'>) => {
      const same = t.gestureId && terms.find((x) => x.gestureId === t.gestureId)
      const id = same ? same.id : 't' + Date.now()
      if (!same) setTerms((ts) => [...ts, { ...t, id }])
      setActiveTerm(id); setDockOpen(true); setGestureId(null); setSessionsOpen(null)
    },
    closeTerminal: (id: string) => {
      const rest = terms.filter((x) => x.id !== id)
      setTerms(rest); if (activeTerm === id) setActiveTerm(rest.at(-1)?.id ?? null); if (!rest.length) setDockOpen(false)
    },
    presence, setPresence, capacity, setCapacity, toast, say, noteFocus, setNoteFocus,
  }
}

const Ctx = createContext<ReturnType<typeof useStoreValue> | null>(null)
export const StoreProvider = ({ children }: { children: ReactNode }) => <Ctx.Provider value={useStoreValue()}>{children}</Ctx.Provider>
export const useStore = () => useContext(Ctx)!
