// What Work and Needs you may show under the global scope and the page's project, each part placed in its project. Pure. Tested by workScope.test.ts.
import type { Session } from './model.ts'
import { NO_PROJECT, placement, type Projects } from './projects.ts'
import type { Story } from './progress.ts'
import { projectOf } from './roadmap.ts'
import { inScope, type Scope } from './scope.ts'
import type { View } from './view.ts'

/** Why "Reconcile now" is not offered on a shared name whose own project is unknown: the call could not say which one. */
export const SHARED_NAME = 'another project has a work item of this name, and this would act on both'

/** `proj` is a project name, `NO_PROJECT`, or empty for all; what no project holds is hidden only by a project filter, except a file story of an unknown repository, which is kept. */
export const scopeWork = <T extends { sessions: Session[]; stories: Story[]; views: View[] }>(all: T, scope: Scope, proj: string, p: Projects | null): T => {
  const env = new Map((p?.projects ?? []).map((r) => [r.name, r.environment]))
  const at = placement(p)
  const known = (name: string) => (name === NO_PROJECT ? '' : name)
  // `project` is empty when unknown.
  const keep = (project: string) => inScope(scope, { env: env.get(project) || undefined, project: project || undefined }) && (!proj || proj === (project || NO_PROJECT))
  const count = new Map<string, number>()
  for (const v of all.views) count.set(v.chantier.toLowerCase(), (count.get(v.chantier.toLowerCase()) ?? 0) + 1)
  const views = all.views.filter((v) => keep(env.has(v.project) ? v.project : ''))
  const left = new Set(views.map((v) => v.chantier.toLowerCase()))
  return {
    ...all,
    sessions: all.sessions.map((s) => ({ ...s, project: known(at.session(s.id)) })).filter((s) => keep(s.project)),
    stories: all.stories
      .map((s) => ({ ...s, project: known(projectOf(s.repo, p?.projects ?? [])) }))
      // A story read from a repository names none (`repo` empty): kept. Without its views, one no project holds would get an invented cause.
      .filter((s) => (keep(s.project) || (s.source === 'repo' && !s.project)) && (s.project || !count.has(s.story.toLowerCase()) || left.has(s.story.toLowerCase()))),
    views: views.map((v) => (!env.has(v.project) && (count.get(v.chantier.toLowerCase()) ?? 0) > 1 && v.verbs ? { ...v, verbs: v.verbs.map((x) => (x.enabled && x.name === 'agents.reconcile' ? { ...x, enabled: false, reason: SHARED_NAME } : x)) } : v)),
  }
}

/** A project kept from an earlier visit, or none when the page no longer offers it: a filter is always shown. */
export const offeredProject = (kept: string, p: Projects | null): string =>
  !p || p.projects.some((r) => r.name === kept) || (kept === NO_PROJECT && p.unassigned) ? kept : ''
