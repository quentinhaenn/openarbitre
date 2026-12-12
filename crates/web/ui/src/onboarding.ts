// The "Get started" rows: each prerequisite read from the real state (ST-87). No I/O here.
import { ENVIRONMENTS } from './prs.ts'
import { href } from './route.ts'
import type { EnvRow } from './environments.ts'
import type { ProjectRow } from './projects.ts'
import type { SetupRepo } from './setup.ts'

export type State = 'done' | 'todo' | 'unknown'
export type Row = { id: string; label: string; state: State; detail: string; fix: string; to?: string }
/** A `null` input is a read that failed or is not offered: its rows read `unknown`, never `done`. */
export type Inputs = {
  authenticators: number | null
  accounts: Record<string, string> | null
  envs: EnvRow[] | null
  capacity: (number | undefined)[] | null
  projects: ProjectRow[] | null
  setup: Record<string, SetupRepo[]> | null
}

const settings = href({ page: 'settings' })
export const GOOGLE_HINT = 'Write ~/.config/openarbitre/google-client.json (mode 0600) with the FULL client_id (ends in .apps.googleusercontent.com), then Connect Google.'

/** Environments with any sign of use: a login, a Google account, or a capacity above 0. One that has none never blocks. */
export function used(i: Inputs): string[] {
  return ENVIRONMENTS.filter((e, k) => !!i.accounts?.[e] || !!i.envs?.find((r) => r.environment === e)?.connected || (i.capacity?.[k] ?? 0) > 0)
}

const perEnv = (id: string, label: string, known: boolean, envs: string[], has: (e: string) => boolean, fix: string, to: string): Row => {
  const missing = known ? envs.filter((e) => !has(e)) : []
  const state: State = !known ? 'unknown' : envs.length > 0 && !missing.length ? 'done' : 'todo'
  const detail = !known ? 'Not readable now.' : envs.length === 0 ? 'No environment is in use yet.' : missing.length ? `To do for: ${missing.join(', ')}.` : ''
  return { id, label, state, detail, fix, to }
}

export function rows(i: Inputs): Row[] {
  const envs = used(i)
  const repos = (i.projects ?? []).flatMap((p) => (i.setup?.[p.name] ?? []).map((r) => ({ p: p.name, r })))
  const withRepos = (i.projects ?? []).filter((p) => p.repos.length > 0)
  const notSetUp = repos.filter((x) => !(x.r.trusted && x.r.state === 'ended'))
  const projectState: State = i.projects === null ? 'unknown' : withRepos.length ? 'done' : 'todo'
  const setupKnown = i.projects !== null && i.setup !== null && withRepos.every((p) => i.setup![p.name])
  const setupState: State = !setupKnown ? 'unknown' : repos.length > 0 && !notSetUp.length ? 'done' : 'todo'
  return [
    { id: 'presence', label: 'Touch ID key enrolled', state: i.authenticators === null ? 'unknown' : i.authenticators > 0 ? 'done' : 'todo', detail: '', fix: 'Enrol this device in Settings, at http://localhost.', to: settings },
    perEnv('github', 'GitHub account per environment', i.accounts !== null, envs, (e) => !!i.accounts![e], 'Settings > Environments: sign in with gh, then pick the login.', settings),
    perEnv('google', 'Google connected per environment', i.envs !== null, envs, (e) => !!i.envs!.find((r) => r.environment === e)?.connected, GOOGLE_HINT, settings),
    perEnv('capacity', 'Capacity set per environment', i.capacity !== null, envs, (e) => (i.capacity![ENVIRONMENTS.indexOf(e as (typeof ENVIRONMENTS)[number])] ?? 0) > 0, 'Settings > Environments: hours a day (personal starts at 0).', settings),
    { id: 'project', label: 'A project with repositories', state: projectState, detail: '', fix: 'Create a project and add its repositories.', to: href({ page: 'new-project' }) },
    { id: 'setup', label: 'Repositories trusted and set up', state: setupState, detail: setupState === 'todo' && notSetUp.length ? `To do: ${notSetUp.map((x) => x.r.repo).join(', ')}.` : '', fix: 'Open the project, trust each repository and run its setup.', to: withRepos[0] ? href({ page: 'project', project: withRepos[0].name }) : href({ page: 'new-project' }) },
  ]
}

/** The card shows while any row is not done. */
export const pending = (r: Row[]) => r.some((x) => x.state !== 'done')

export const HIDE_KEY = 'arbitre.getStarted.hidden'

/** Get started no longer blocks: no row is `todo` (an unreadable row does not block). */
export const unblocked = (r: Row[]): boolean => !r.some((x) => x.state === 'todo')
