// B's report fixtures, bundled for the fixtures-marked review (C.3). Not live data; never written back.
import atlasCmp from '../../../../diff/tests/fixtures/report/comparison-atlas33.json'
import cmp6 from '../../../../diff/tests/fixtures/report/comparison-ex6.json'
import cmp476 from '../../../../diff/tests/fixtures/report/comparison-f476.json'
import ex1 from '../../../../diff/tests/fixtures/report/ex1-enriched-complete.json'
import ex2 from '../../../../diff/tests/fixtures/report/ex2-deterministic-complete.json'
import ex3 from '../../../../diff/tests/fixtures/report/ex3-partial-offline.json'
import ex4 from '../../../../diff/tests/fixtures/report/ex4-unavailable-too-large.json'
import ex5a from '../../../../diff/tests/fixtures/report/ex5a-stale.json'
import ex5b from '../../../../diff/tests/fixtures/report/ex5b-withdrawn.json'
import ex6 from '../../../../diff/tests/fixtures/report/ex6-two-decisions-one-block.json'
import ex7 from '../../../../diff/tests/fixtures/report/ex7-atlas33-deterministic.json'
import type { Window } from '../excerpt.ts'
import type { Comparison, Report } from '../renderDecision.ts'
import excerpts from './excerpts-f476.json'

export type Fixture = { id: string; file: string; label: string; report: Report; comparison?: Comparison; windows: Window[]; /** Set when read live through diff.report (ST-220 wiring). */ live?: { locator: string; /** The target branch the list gave when it was read. */ base?: string; /** The id `diff.report` gave. */ report?: string } }
const w476 = excerpts.windows as unknown as Window[]
const fx = (id: string, file: string, label: string, report: unknown, comparison?: unknown, windows: Window[] = []): Fixture => ({ id, file, label, report: report as Report, comparison: comparison as Comparison | undefined, windows })

export const FIXTURES: Fixture[] = [
  fx('f476', 'ex1-enriched-complete', 'Enriched, complete', ex1, cmp476, w476),
  fx('f476-det', 'ex2-deterministic-complete', 'Deterministic, complete', ex2, cmp476, w476),
  fx('f477', 'ex3-partial-offline', 'Partial, offline', ex3, cmp476, w476),
  fx('atlas33', 'ex7-atlas33-deterministic', 'Deterministic, no decision', ex7, atlasCmp),
  fx('x6', 'ex6-two-decisions-one-block', 'Synthetic: one block, two decisions', ex6, cmp6),
  fx('x5a', 'ex5a-stale', 'Synthetic: stale decision', ex5a),
  fx('x5b', 'ex5b-withdrawn', 'Synthetic: withdrawn, refusal owed', ex5b),
  fx('x4', 'ex4-unavailable-too-large', 'Synthetic: report unavailable', ex4),
]
