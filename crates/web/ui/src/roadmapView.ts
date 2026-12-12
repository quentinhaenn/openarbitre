// Roadmap view logic (ST-173). Skeleton: the coder fills it in.
import type { Obj } from './api.ts'
import type { GEpic } from './gantt.ts'
import type { Forecast } from './left.ts'
import type { Story } from './progress.ts'
import type { Scope } from './scope.ts'

type Proj = { name: string; environment: string; repos: string[] }
const todo = (): never => { throw new Error('todo') }

export type Bar = { segments: ('done' | 'current' | 'todo')[]; name: string }
/** 8 segments from the story's cells; `name` is the current phase, `done` or `not started`. */
export const phaseBar = (_s: Story): Bar => todo()
/** `Tier 2` from the live session of `story` in `agents.session.list` rows; `no live session` otherwise. */
export const tierLabel = (_story: string, _rows: Obj[]): string => todo()
/** The forecast and declared epics restricted to the global scope. */
export const scopeForecast = (_f: Forecast, _declared: GEpic[], _projects: Proj[], _scope: Scope): { forecast: Forecast; declared: GEpic[] } => todo()
/** Axis ticks `{col,label}` from day `from`, step wide enough for `minPx`. */
export const ticks = (_from: string, _days: number, _colPx: number, _minPx: number): { col: number; label: string }[] => todo()
/** Lane of each label so that no two labels of a lane overlap. */
export const labelLanes = (_items: { col: number; text: string }[], _colPx: number, _charPx: number): number[] => todo()
