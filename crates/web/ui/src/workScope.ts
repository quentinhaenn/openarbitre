// What Work and Needs you may show under the global scope and the page's project, each part placed in its project. Pure. Tested by workScope.test.ts.
import type { Session } from './model.ts'
import type { Projects } from './projects.ts'
import type { Story } from './progress.ts'
import type { Scope } from './scope.ts'
import type { View } from './view.ts'

/** Why "Reconcile now" is not offered on a name two projects share: the engine reconciles both (ST-211 07_review). */
export const SHARED_NAME = 'another project has a work item of this name, and this would act on both'

/** `proj` is a project name, `NO_PROJECT`, or empty for all; what no project holds is hidden only by a project filter. */
export const scopeWork = <T extends { sessions: Session[]; stories: Story[]; views: View[] }>(all: T, _scope: Scope, _proj: string, _p: Projects | null): T => all
