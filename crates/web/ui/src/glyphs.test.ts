// Glyph set (ST-203 R-40): inline SVG data on a 16 px grid, drawn with currentColor, one silhouette per id.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { GLYPHS, STROKE_WIDTH, svgOf } from './glyphs.ts'

const GROUPS = {
  register: ['struck-block', 'ansuz', 'kenaz', 'perthro'],
  state: ['naudiz', 'thurisaz', 'ehwaz', 'raido', 'isa', 'open-frame', 'ingwaz', 'hourglass', 'uruz', 'capped-stave', 'dagaz', 'cross', 'bent-stave', 'mannaz'],
  rim: ['struck', 'unstruck', 'broken', 'tarnished'],
  place: ['needs', 'work', 'laws', 'knowledge', 'more'],
} as const
const ALL = Object.values(GROUPS).flat()

test('the glyph set is exactly the 27 ids of the spec, in their groups (R-40)', () => {
  assert.equal(ALL.length, 27)
  for (const [group, ids] of Object.entries(GROUPS)) assert.deepEqual(GLYPHS.filter((g) => g.group === group).map((g) => g.id).sort(), [...ids].sort(), group)
  assert.equal(GLYPHS.length, 27)
})

test('the excluded runes have no glyph (R-40)', () => {
  for (const name of ['othala', 'algiz', 'sowilo', 'tiwaz', 'hagal', 'Othala', 'Hagal']) {
    assert.equal(svgOf(name), undefined, name)
    assert.equal(GLYPHS.some((g) => g.id.toLowerCase() === name.toLowerCase()), false, name)
  }
  for (const key of ['constructor', '__proto__', 'toString', '']) assert.equal(svgOf(key), undefined, `svgOf(${key})`)
})

test('every glyph is a 16 px high drawing, 12 wide for registers and states, 1.5 px stroke (R-40)', () => {
  assert.equal(STROKE_WIDTH, 1.5)
  for (const id of ALL) {
    const svg = svgOf(id)
    assert.ok(svg, `${id} has markup`)
    const vb = /viewBox="0 0 (\d+) (\d+)"/.exec(svg)
    assert.ok(vb, `${id} viewBox`)
    assert.equal(vb[2], '16', `${id} height`)
    const g = GLYPHS.find((x) => x.id === id)
    assert.ok(g, `${id} is in GLYPHS`)
    assert.equal(g.height, 16, id)
    assert.equal(Number(vb[1]), g.width, id)
    if (g.group === 'register' || g.group === 'state') assert.equal(g.width, 12, id)
    assert.ok(svg.includes('stroke-width="1.5"'), `${id} stroke-width`)
  }
})

test('markup is currentColor only, hidden from assistive tech, with no title and no hex (R-40, R-62)', () => {
  for (const id of ALL) {
    const svg = svgOf(id)!
    assert.ok(svg.startsWith('<svg') && svg.endsWith('</svg>'), id)
    assert.ok(svg.includes('aria-hidden="true"'), `${id} aria-hidden`)
    assert.equal(/<title/i.test(svg), false, `${id} has no <title>`)
    assert.equal(/#[0-9a-fA-F]{3,8}\b|rgb|hsl/.test(svg), false, `${id} has no colour literal`)
    for (const m of svg.matchAll(/fill="([^"]*)"/g)) assert.ok(m[1] === 'none' || m[1] === 'currentColor', `${id} fill="${m[1]}"`)
    for (const m of svg.matchAll(/stroke="([^"]*)"/g)) assert.ok(m[1] === 'none' || m[1] === 'currentColor', `${id} stroke="${m[1]}"`)
    assert.ok(/<path d="[^"]+"/.test(svg), `${id} has path data`)
  }
})

test('no two ids share path data: no two states share a silhouette (R-40)', () => {
  const seen = new Map<string, string>()
  for (const id of ALL) {
    const g = GLYPHS.find((x) => x.id === id)
    assert.ok(g, `${id} is in GLYPHS`)
    assert.ok(g.paths.length > 0 && g.paths.every((p) => /^[MmLlHhVvCcSsQqTtAaZz0-9 ,.\-]+$/.test(p)), `${id} path data`)
    const key = g.paths.join('|')
    assert.equal(seen.get(key), undefined, `${id} has the same drawing as ${seen.get(key)}`)
    seen.set(key, id)
  }
  assert.equal(seen.size, 27)
})
