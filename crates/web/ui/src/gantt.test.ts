import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { addDays, buildGantt, daysBetween, hueOf, shadeOf, type GEpic } from './gantt.ts'
import { toForecast } from './left.ts'

const projects = [{ name: 'anvil', repos: ['/a'] }, { name: 'bulq', repos: ['/b'] }]
const declared: GEpic[] = [
  { name: 'epic-2', title: 'Cockpit', milestone: 'M1', repo: '/a' },
  { name: 'epic-3', title: 'Gantt', milestone: 'M1', repo: '/a' },
  { name: 'b-1', title: 'Search', milestone: 'M2', repo: '/b' },
]
const fc = toForecast({
  milestones: [{ milestone: 'M1', target: '2026-12-09', finish: '2026-12-10', verdict: 'late' }, { milestone: 'M2', verdict: 'none' }],
  epics: [{ name: 'epic-2', end: '2026-12-11' }],
  stories: [
    { id: 'ST-2', epic: 'epic-2', start: '2026-12-08', finish: '2026-12-10', critical: true, after: ['ST-1'] },
    { id: 'ST-9', epic: 'b-1', critical: false, after: [] },
  ],
  finished: [{ id: 'ST-1', epic: 'epic-2', start: '2026-12-03', finish: '2026-12-05' }, { id: 'ST-0', epic: 'epic-3' }],
})
const g = buildGantt(fc, declared, projects, '2026-12-08')

test('a finished and a forecast story are a solid and a hatched bar at their columns', () => {
  const [row] = g.bands[0].rows
  const [done, left] = row.bars
  assert.deepEqual([done.id, done.kind, done.col, done.span], ['ST-1', 'solid', 0, 3])
  assert.deepEqual([left.id, left.kind, left.col, left.span], ['ST-2', 'hatched', 5, 3])
  assert.equal(g.from, '2026-12-03')
  assert.equal(g.days, 9) // 3 Dec to 11 Dec (the epic end)
  assert.equal(g.todayCol, 5)
  assert.equal(row.endCol, 8)
})

test('a critical bar says so in words and a bar without dates is only in the table', () => {
  const left = g.bands[0].rows[0].bars[1]
  assert.equal(left.critical, true)
  assert.ok(left.label.endsWith('on the critical path'), left.label)
  assert.equal(g.bands[0].rows[0].bars[0].label.includes('critical'), false)
  assert.equal(g.bands[0].rows.flatMap((r) => r.bars).some((b) => b.id === 'ST-0'), false)
  assert.ok(g.table.some((r) => r[2] === 'ST-0' && r[4] === 'no dates'))
  assert.deepEqual(g.table.find((r) => r[2] === 'ST-2'), ['anvil', 'Cockpit', 'ST-2', 'forecast', '8 Dec 2026', '10 Dec 2026', 'yes', 'ST-1'])
})

test('a milestone with a target has a hollow and a filled diamond, one without has none and is listed', () => {
  assert.deepEqual(g.diamonds.map((d) => [d.milestone, d.kind, d.col]), [['M1', 'target', 6], ['M1', 'forecast', 7]])
  assert.deepEqual(g.noTarget, ['M2'])
  assert.ok(g.table.some((r) => r[0] === '(milestone)' && r[1] === 'M2' && r[4] === 'no target'))
})

test('the global scope has a band per project and a row per epic on one axis, a project scope only its own', () => {
  assert.deepEqual(g.bands.map((b) => [b.project, b.rows.length]), [['anvil', 2], ['bulq', 1]])
  const one = buildGantt(fc, declared, projects, '2026-12-08', 'bulq')
  assert.deepEqual(one.bands.map((b) => b.project), ['bulq'])
  assert.deepEqual(one.bands[0].rows.map((r) => r.epic), ['b-1'])
})

test('an epic of no project sits last, in a band named "No project"', () => {
  const x = buildGantt(fc, [{ name: 'z', title: 'Z', milestone: 'M', repo: '/zz' }, ...declared], projects, '2026-12-08')
  assert.equal(x.bands.at(-1)!.project, 'No project')
  assert.equal(x.bands.at(-1)!.hue, -1)
})

test('a project keeps its hue whatever the view, epics of a project get different shades', () => {
  assert.equal(hueOf('bulq', projects), 1)
  assert.equal(g.bands[1].hue, 1)
  assert.equal(buildGantt(fc, declared, projects, '2026-12-08', 'bulq').bands[0].hue, 1)
  assert.equal(hueOf('bulq', [...projects].reverse()), 0)
  const [a, b] = g.bands[0].rows
  assert.deepEqual([a.shade, b.shade], [100, 70])
  assert.notEqual(shadeOf(0), shadeOf(1))
  assert.equal(shadeOf(5), shadeOf(0))
  assert.equal(hueOf('p8', [...Array(9)].map((_, i) => ({ name: `p${i}` }))), 0)
})

test('day arithmetic crosses months and years', () => {
  assert.equal(daysBetween('2026-12-30', '2027-01-02'), 3)
  assert.equal(addDays('2026-12-31', 1), '2027-01-01')
})

// Contrast of the hue tokens of index.css against the card of each theme.
const css = readFileSync(new URL('./index.css', import.meta.url), 'utf8')
const lum = (hex: string) => {
  const [r, g2, b] = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4))
  return 0.2126 * r + 0.7152 * g2 + 0.0722 * b
}
const ratio = (a: string, b: string) => {
  const [hi, lo] = [lum(a), lum(b)].sort((x, y) => y - x)
  return (hi + 0.05) / (lo + 0.05)
}
const block = (sel: string) => {
  const m = new RegExp(`${sel.replace(/[[\]=]/g, '\\$&')}\\s*\\{([^}]*)\\}`, 'g')
  return [...css.matchAll(m)].map((x) => x[1]).join(' ')
}
const var_ = (body: string, name: string) => new RegExp(`--${name}:\\s*(#[0-9a-fA-F]{6})`).exec(body)?.[1]

for (const [theme, sel, card] of [['light', 'html', '#ffffff'], ['g2', 'html[data-theme=g2]', '#ffffff'], ['g1', 'html[data-theme=g1]', '#15263A'], ['g3', 'html[data-theme=g3]', '#15263A'], ['tokyo', 'html[data-theme=tokyo]', undefined], ['dracula', 'html[data-theme=dracula]', undefined], ['solarized', 'html[data-theme=solarized]', undefined]] as const) {
  test(`every project hue of ${theme} is at least 3:1 against the card`, () => {
    const body = block(sel)
    const bg = card ?? var_(body, 'surface')!
    assert.ok(bg, 'a card colour')
    for (let i = 0; i < 8; i++) {
      const hue = var_(body, `hue-${i}`)
      assert.ok(hue, `--hue-${i} in ${theme}`)
      assert.ok(ratio(hue, bg) >= 3.0, `${theme} --hue-${i} ${hue} on ${bg}: ${ratio(hue, bg).toFixed(2)}`)
    }
  })
}
