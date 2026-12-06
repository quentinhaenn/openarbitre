// Global prototype state: real reads polled every 3 s, every action is a local stub.
import { createContext, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from 'react'
import { FRICTIONS, required, type Friction, DEFAULT_PROFILES, effective, load, ORCH_CHAT, PROGRESS, type Story, type Zone, ORCH_GESTURES, PRS, SESSIONS, type Gesture, type RunState, type Session } from './data'

export type Page = 'home' | 'today' | 'prs' | 'knowledge' | 'progress' | 'story' | 'inbox' | 'settings'
export type Term = { id: string; title: string; cwd: string; prefill?: string; intro?: string[]; gestureId?: string; project: string | null }

// Deep link for screenshots: #p=<project>&page=<page>&g=<rank of request>&s=1 (sessions sheet)
const H = new URLSearchParams(location.hash.slice(1))
if (H.get('theme')) localStorage.setItem('theme', H.get('theme')!)
if (H.get('ann')) document.documentElement.classList.add('no-anim')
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
  const [presence, setPresence] = useState(H.get('win') ? 15 : 0) // minutes left in the Touch ID window, 0 = closed
  const [criticalTargets, setCriticalTargets] = useState(['production', 'billing', 'customer data'])
  const [touch, setTouch] = useState<{ why: string; critical?: string; then: () => void } | null>(null)
  const [mutedKinds, setMutedKinds] = useState<string[]>(() => JSON.parse(localStorage.getItem('muted') ?? '[]'))
  const [toast, setToast] = useState<{ text: string; tone?: 'ok' | 'err' } | null>(null)
  const [terms, setTerms] = useState<Term[]>([])
  const [activeTerm, setActiveTerm] = useState<string | null>(null)
  const [dockOpen, setDockOpen] = useState(false)
  const [capacity, setCapacity] = useState(360) // minutes
  const [noteFocus, setNoteFocus] = useState<string | null>(H.get('note'))
  const [storyId, setStoryId] = useState<string | null>(H.get('story'))
  const [prId, setPrId] = useState<number | null>(H.get('pr') ? +H.get('pr')! : null)
  const [frictions, setFrictions] = useState<Friction[]>(() => JSON.parse(localStorage.getItem('frictions') ?? 'null') ?? FRICTIONS) // saved by CaptureDialog
  const [capture, setCapture] = useState(!!H.get('cap'))
  // checklist ticks and pilot-added sub-steps survive reloads
  const [ticks, setTicks] = useState<Record<string, boolean>>(() => JSON.parse(localStorage.getItem('ticks') ?? (H.get('ticks') ? JSON.stringify(Object.fromEntries(H.get('ticks')!.split(',').map((k) => [k, true]))) : '{}')))
  const [added, setAdded] = useState<Record<string, { id: string; text: string }[]>>(() => JSON.parse(localStorage.getItem('added') ?? '{}'))
  useEffect(() => { localStorage.setItem('ticks', JSON.stringify(ticks)) }, [ticks])
  useEffect(() => { localStorage.setItem('added', JSON.stringify(added)) }, [added])
  const [planReview, setPlanReview] = useState<Record<string, 'approved' | 'changes'>>({})

  // Browser history: every place (screen, project, story, drawer, sessions panel, note) is one entry; Back restores it.
  // screenshot-only params (ann, sim) survive navigation
  const keep = ['ann', 'sim'].filter((k) => H.get(k)).map((k) => `&${k}=${encodeURIComponent(H.get(k)!)}`).join('')
  const navKey = new URLSearchParams(Object.entries({ p: project, page: page === 'home' ? null : page, story: page === 'story' ? storyId : null,
    note: page === 'knowledge' ? noteFocus : null, gid: gestureId, pr: prId ? String(prId) : null, ses: sessionsOpen ? sessionsOpen.focus ?? '1' : null }).filter(([, v]) => v) as [string, string][]).toString() + keep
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
      if (first) {
        const list = [...ORCH_GESTURES, ...g].sort((a, b) => b.score - a.score).filter((x) => !H.get('p') || x.project === H.get('p'))
        const pick = list[+first]
        setGestureId(pick?.id ?? null); first = null
        // screenshot presets: rs=<state> sets the run state of the picked request; tid=1 shows its Touch ID prompt
        const rs = H.get('rs')
        if (pick && rs) setRuns((r) => ({ ...r, [pick.id]: { state: rs as RunState['state'], at: Date.now() - 4 * 60000, text: rs === 'unknown' ? 'Outcome unknown: the executor lost contact during the run. The deploy may or may not have happened.' : rs === 'running' ? 'Running… the executor reports the outcome' : 'Done. The session is told and carries on.' } }))
        if (pick && H.get('tid')) setTimeout(() => document.querySelector<HTMLElement>('[data-go]')?.click(), 600)
      }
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
  const open = all.filter((g) => !runs[g.id] || runs[g.id].state === 'running' || runs[g.id].state === 'unknown')
  const scoped = (gs: Gesture[]) => (project ? gs.filter((g) => g.project === project) : gs)

  // Touch ID (simulated prompt): opens the window; a critical target asks again even when it is open.
  const criticalOf = (g: Gesture) => criticalTargets.find((t) => [g.scope, g.command, g.object?.locator ?? ''].some((v) => v.toLowerCase().includes(t.toLowerCase())))
  const needPresence = (why: string, then: () => void, critical?: string) => {
    if (presence > 0 && !critical) return then()
    setTouch({ why, critical, then: () => { setPresence((p) => p || 15); then() } })
  }
  const act = (g: Gesture, verb: 'authorize' | 'refuse' | 'answer' | 'defer' | 'done', detail = '') => {
    if (verb === 'refuse') { setRuns((r) => ({ ...r, [g.id]: { state: 'refused', text: detail ? `Refused: “${detail}”. The agent is told.` : 'Refused. The agent is told.' } })); return say(`Refused “${g.title}”`) }
    if (verb === 'defer') { setRuns((r) => ({ ...r, [g.id]: { state: 'deferred', text: `Moved ${detail}` } })); return say(`“${g.title}” moved ${detail}`) }
    if (verb === 'answer' && g.planOf) { reviewPlan(g.planOf, 'approved'); setRuns((r) => ({ ...r, [g.id]: { state: 'answered', text: 'Plan approved: the build starts' } })); return }
    if (verb === 'answer') { setRuns((r) => ({ ...r, [g.id]: { state: 'answered', text: `Answer sent: ${detail}` } })); return say('Answer sent to the session', 'ok') }
    if (verb === 'done') { setRuns((r) => ({ ...r, [g.id]: { state: 'success', text: 'Marked done' } })); return say(`“${g.title}” done`, 'ok') }
    if (H.get('sim') === 'down') return say('Not sent: the local service does not answer', 'err')
    if (g.stale) return say('This request no longer matches its source: re-check it first', 'err')
    needPresence(`Authorize “${g.title}”`, () => {
      setRuns((r) => ({ ...r, [g.id]: { state: 'running', text: 'Running… the executor reports the outcome' } }))
      // stub outcome: production shows the "unknown" case (connection lost mid-run)
      setTimeout(() => setRuns((r) => ({ ...r, [g.id]: g.scope === 'production'
        ? { state: 'unknown', at: Date.now(), text: 'Outcome unknown: the executor lost contact during the run. The deploy may or may not have happened.' }
        : { state: 'success', text: 'Done. The session is told and carries on.' } })), 3500)
    }, criticalOf(g))
  }
  const recheck = (g: Gesture) => { setRuns((r) => ({ ...r, [g.id]: { state: 'running', text: 'Asking the session to check its source again…' } }))
    setTimeout(() => setRuns((r) => ({ ...r, [g.id]: { state: 'dismissed', text: 'The session confirmed PR #205 is merged and withdrew its request.' } })), 2500) }
  const dismiss = (g: Gesture) => { setRuns((r) => ({ ...r, [g.id]: { state: 'dismissed', text: 'Dismissed: no longer to do' } })); say(`“${g.title}” dismissed`) }
  const checkLive = (g: Gesture) => { setRuns((r) => ({ ...r, [g.id]: { state: 'running', text: 'Reading the live state…' } }))
    setTimeout(() => setRuns((r) => ({ ...r, [g.id]: { state: 'success', text: 'Checked: the live login service runs the hotfix version. The deploy happened.' } })), 2500) }
  // Pilot-held PR handed to an agent: the agent deposits one request, authorized once (no request exists before).
  const handMerge = (pr: { n: number; repo: string; project: string; title: string }) => {
    setExtra((e) => [{ id: 'x-' + pr.n, title: `Merge PR #${pr.n}: ${pr.title}`, project: pr.project, tool: 'claude', form: 'authorize', scope: 'merge', command: `gh pr merge ${pr.n} --squash`,
      object: { kind: 'code_review', locator: `${pr.repo}#${pr.n}` }, options: [], steps: [], mine: false, risk: 'medium', score: 75, minutes: 5, stale: false, age: 0, handed: pr.n }, ...e])
    say(`An agent will merge PR #${pr.n} once you authorize its request (in Needs you)`, 'ok')
  }
  const mergePr = (n: number) => needPresence(`Merge PR #${n} into main`, () => { setMerged((m) => [...m, n]); say(`PR #${n} merged into main`, 'ok') })

  return {
    pinned: open.filter((g) => g.checklist && !(g.checklist.concat(added[g.id] ?? [])).every((c) => ticks[c.id])),
    checklistOf: (g: Gesture) => g.checklist ? [...g.checklist, ...(added[g.id] ?? [])].map((c) => ({ ...c, done: !!ticks[c.id] })) : null,
    tick: (id: string) => setTicks((t) => ({ ...t, [id]: !t[id] })),
    addStep: (gid: string, text: string) => setAdded((a) => ({ ...a, [gid]: [...(a[gid] ?? []), { id: `${gid}-p${Date.now()}`, text }] })),
    touch, closeTouch: () => setTouch(null), criticalTargets, setCriticalTargets, criticalOf, recheck, dismiss, checkLive,
    mutedKinds, setMuted: (k: string[]) => { setMutedKinds(k); localStorage.setItem('muted', JSON.stringify(k)) },
    openWindow: () => needPresence('Open the Touch ID window for 15 min', () => say('Touch ID window open for 15 min', 'ok')),
    all, open, loaded, err: H.get('sim') === 'down' ? 'connection refused on 127.0.0.1:18406' : err, runs, act, handMerge, scoped, project, setProject, page, setPage,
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
    addStory: (p: string, x: Story) => { setNewStories((m) => ({ ...m, [p]: [...(m[p] ?? []), x] })); setNewTask(null); say(`${x.id} started: the orchestrator writes its first step`, 'ok') },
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
