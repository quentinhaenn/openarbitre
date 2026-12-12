// Read model of `arbitre.project.list` (ST-49): buckets, ids and counts as the server states them; nothing is derived here.
import { list, num, str, type Obj } from './api.ts'
import { inScope, type Scope } from './scope.ts'

export const ACTION = 'arbitre.project.list'
export const NO_PROJECT = 'No project'

export type Basis = 'proven' | 'declared'
export type Bucket = { waiting: number; critical: number; live: number; requests: { id: string; basis: Basis; critical: boolean }[]; sessions: string[] }
export type ProjectRow = Bucket & { name: string; environment: string; repos: string[] }
export type Projects = { projects: ProjectRow[]; unassigned: Bucket | null; reason?: string }

const bucket = (o: Obj): Bucket => ({
  waiting: num(o, 'waiting') ?? 0,
  critical: num(o, 'critical') ?? 0,
  live: num(o, 'sessions_live') ?? 0,
  requests: list(o, 'requests').flatMap((r) => (str(r, 'id') ? [{ id: str(r, 'id')!, basis: str(r, 'basis') === 'proven' ? ('proven' as const) : ('declared' as const), critical: r.critical === true }] : [])),
  sessions: list(o, 'sessions').flatMap((s) => (str(s, 'id') ? [str(s, 'id')!] : [])),
})

export function toProjects(d: Obj): Projects {
  const projects = list(d, 'projects').flatMap((p) => (str(p, 'name') ? [{ ...bucket(p), name: str(p, 'name')!, environment: str(p, 'environment') ?? '', repos: (Array.isArray(p.repos) ? p.repos : []).filter((r): r is string => typeof r === 'string') }] : []))
  const un = d.unassigned
  return { projects, unassigned: un && typeof un === 'object' ? bucket(un as Obj) : null, reason: str(d, 'reason') }
}

/** The ids a bucket lists, for filtering the lists the pilot already has. */
export const idsOf = (b: Bucket | null | undefined, key: 'requests' | 'sessions'): Set<string> => new Set(key === 'requests' ? b?.requests.map((r) => r.id) : b?.sessions)

/** Keeps the order of `items` and drops what the bucket does not list; an id of the bucket that `items` lacks is ignored. */
export const only = <T extends { id: string }>(items: T[], ids: Set<string>): T[] => items.filter((i) => ids.has(i.id))

/** Where each request and session sits: its project name and, for a request, how it got there. Anything unlisted is under no project. */
export function placement(p: Projects | null) {
  const request = new Map<string, { project: string; basis: Basis }>()
  const session = new Map<string, string>()
  for (const row of p?.projects ?? []) {
    row.requests.forEach((r) => request.set(r.id, { project: row.name, basis: r.basis }))
    row.sessions.forEach((s) => session.set(s, row.name))
  }
  return {
    request: (id: string) => request.get(id) ?? { project: NO_PROJECT, basis: 'declared' as Basis },
    session: (id: string) => session.get(id) ?? NO_PROJECT,
  }
}

/** The sessions of the global scope; a session's environment comes from its project (none: always shown). */
export function sessionsInScope<T extends { id: string }>(sessions: T[], scope: Scope, p: Projects | null): T[] {
  const at = placement(p)
  const env = new Map((p?.projects ?? []).map((r) => [r.name, r.environment]))
  return sessions.filter((s) => {
    const project = at.session(s.id)
    return inScope(scope, { env: env.get(project) || undefined, project: project === NO_PROJECT ? undefined : project })
  })
}

/** The label of a request placed by what the depositor said, not by proof. */
export const DECLARED_NOTE = 'placed by what the agent said'

/** A project needs the pilot now when the server counts a critical request in it. */
export const needsNow = (p: Bucket) => p.critical > 0

/** The input of `arbitre.memory.project.set` from the form fields; null while the name is blank. */
export function projectInput(name: string, environment: string, repos: string[]) {
  const n = name.trim()
  return n ? { name: n, environment, repos } : null
}

/** A typed repository path as stored: trimmed, no trailing slash (the picker suggests directories with one). */
export const cleanRepo = (t: string) => (t.trim().length > 1 ? t.trim().replace(/\/+$/, '') : t.trim())

/** The input of `arbitre.dirs.list` for what is typed: only an absolute path is worth a call. */
export const dirsInput = (typed: string) => (typed.startsWith('/') ? { path: typed } : null)

/** The suggestions of `arbitre.repos.suggest`: absolute repository paths and the home directory, anything else dropped. */
export function suggestionsOf(d: Record<string, unknown>) {
  const repos = Array.isArray(d.repos) ? d.repos.filter((r): r is string => typeof r === 'string') : []
  return { repos, home: typeof d.home === 'string' ? d.home : '' }
}

/** The suggestions not yet chosen whose path contains the typed text (any case). */
export const filterRepos = (repos: string[], chosen: string[], q: string) => {
  const needle = q.trim().toLowerCase()
  return repos.filter((r) => !chosen.includes(r) && r.toLowerCase().includes(needle))
}

/** The page of a project just declared. */
export const projectPage = (name: string) => ({ page: 'project' as const, project: name.trim() })

/** The two global scopes of the memory (ST-55). */
export const GLOBAL_SCOPES = ['global:employer', 'global:personal']

/** A scope as read by the pilot: `global:employer` is "Employer (all projects)"; a project name stays as is. */
export const scopeLabel = (scope: string): string =>
  scope.startsWith('global:') ? `${scope.slice(7, 8).toUpperCase()}${scope.slice(8)} (all projects)` : scope

/** The scopes to ask for the notes of a request: its project, or both global scopes when it has none. */
export const scopesOf = (p: Projects | null, requestId: string): string[] => {
  const { project } = placement(p).request(requestId)
  return project === NO_PROJECT ? GLOBAL_SCOPES : [project]
}

/** The first nodes of an `arbitre.kg.search` answer, for the project page. */
export const topNotes = (d: Obj, n = 3): { id: string; statement: string }[] =>
  list(d, 'results').flatMap((o) => (str(o, 'id') && str(o, 'statement') ? [{ id: str(o, 'id')!, statement: str(o, 'statement')! }] : [])).slice(0, n)

/** Reading of `arbitre.item.project` and the input names that grey the controls it feeds (ST-101). */
export const ITEM_PROJECT = 'arbitre.item.project'
export const PROJECT_ADD = 'plan.add.project'
export const PROJECT_EDIT = 'plan.edit.project'
export type ItemProject = { project: string; environment: string }

/** The project of each item id; an item with none is absent. */
export function toItemProjects(d: Obj): Map<string, ItemProject> {
  const m = new Map<string, ItemProject>()
  for (const r of list(d, 'items')) if (str(r, 'id') && str(r, 'project')) m.set(str(r, 'id')!, { project: str(r, 'project')!, environment: str(r, 'environment') ?? '' })
  return m
}

/** `<project> · <environment>`, or nothing. */
export const projectLabel = (p?: ItemProject) => (p ? (p.environment ? `${p.project} · ${p.environment}` : p.project) : '')

/** The input of `plan.add`: the project is sent only when one is chosen. */
export const addInput = (title: string, minutes: string, project: string) => {
  const n = Number(minutes)
  return { title: title.trim(), ...(minutes && Number.isInteger(n) ? { minutes: n } : {}), ...(project ? { project } : {}) }
}

/** The input of `plan.edit` that sets the project, or removes it for "No project" (empty). */
export const projectEdit = (id: string, project: string) => (project ? { id, project } : { id, remove_project: 'yes' })

/** The `arbitre.memory.project.remove` input; null on a blank name. */
export const removeInput = (name: string): { name: string } | null => (name.trim() ? { name: name.trim() } : null)
