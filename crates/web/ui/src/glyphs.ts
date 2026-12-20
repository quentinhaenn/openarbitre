// Glyph data (ST-203 R-40): path strings on a 16 px grid, drawn by marks.tsx (PR 2). Data only, no JSX. Shapes after workshop/06-prototypes/kit.js.
export type GlyphGroup = 'register' | 'state' | 'rim' | 'place'
export type Glyph = { id: string; group: GlyphGroup; width: number; height: 16; paths: readonly string[] }

export const STROKE_WIDTH = 1.5
const g = (group: GlyphGroup, width: number, id: string, ...paths: string[]): Glyph => ({ id, group, width, height: 16, paths })
const reg = (id: string, ...p: string[]) => g('register', 12, id, ...p)
const st = (id: string, ...p: string[]) => g('state', 12, id, ...p)
const rim = (id: string, ...p: string[]) => g('rim', 12, id, ...p)
const place = (id: string, ...p: string[]) => g('place', 16, id, ...p)
const dot = (x: number, y: number) => `M${x} ${y}h.01`

export const GLYPHS: readonly Glyph[] = [
  reg('struck-block', 'M3.5 4h5v8h-5z', 'M5.25 5.5v5', 'M6.75 5.5v5'),
  reg('ansuz', 'M3 1v14M3 1l6 3.5M3 5.5l6 3.5'),
  reg('kenaz', 'M9 2L3 8l6 6'),
  reg('perthro', 'M3 1v14M3 1l3 3.5L9 1M3 15l3-3.5L9 15'),
  st('naudiz', 'M6 1v14M3 5.5l6 5'),
  st('thurisaz', 'M3 1v14M3 4.5l5 3.5-5 3.5'),
  st('ehwaz', 'M2 15V1l4 4.5L10 1v14'),
  st('raido', 'M3 1v14M3 1l5 3.5L3 8l5 7'),
  st('isa', 'M6 1v14'),
  st('open-frame', 'M9.5 2.5h-7v11h7'),
  st('ingwaz', 'M6 1l4.5 7L6 15 1.5 8z'),
  st('hourglass', 'M2.5 2h7L2.5 14h7z'),
  st('uruz', 'M3 15V1l6 4v10'),
  st('capped-stave', 'M6 1v14M3 1h6M3 15h6'),
  st('dagaz', 'M2 2v12M10 2v12M2 2l8 12M10 2L2 14'),
  st('cross', 'M2 2l8 12M10 2L2 14'),
  st('bent-stave', 'M6 1c-3.5 3.5 3.5 3.5 0 7s3.5 3.5 0 7'),
  st('mannaz', 'M2 15V1l8 8M10 15V1L2 9'),
  rim('struck', 'M1.5 1.5h9v8a4.5 4.5 0 0 1-9 0z'),
  rim('unstruck', 'M1.5 1.5h3M7.5 1.5h3M10.5 4.5v3M1.5 4.5v3M10.5 10.5c0 1-.5 2-1.5 2.8M1.5 10.5c0 1 .5 2 1.5 2.8'),
  rim('broken', 'M1.5 1.5v8a4.5 4.5 0 0 0 2 3.7M1.5 1.5h9v4M10.5 8v1.5a4.5 4.5 0 0 1-4.5 4.5M6 1.5l-1 4 2 2-1.5 3'),
  rim('tarnished', 'M1.5 1.5h9v8a4.5 4.5 0 0 1-9 0z', 'M4 4.5h4v5a2 2 0 0 1-4 0z'),
  place('needs', 'M5 4h6M4.5 6.5h7l-1 6h-5zM8 12.5V15M6 2.5h4', dot(6, 2.5), dot(10, 2.5), dot(8, 15)),
  place('work', 'M4 2.5v11M4 9c0-3.5 8-2 8-6.5', dot(4, 2.5), dot(4, 13.5), dot(12, 2.5)),
  place('laws', 'M3.5 14.5V5.5a4.5 4.5 0 0 1 9 0v9zM6 7h4M6 9.5h4M6 12h2.5', dot(3.5, 14.5), dot(12.5, 14.5)),
  place('knowledge', 'M3 4l4.5 3.5L12.5 3M7.5 7.5l2 5 4-1M7.5 7.5L3.5 12', dot(3, 4), dot(7.5, 7.5), dot(12.5, 3), dot(9.5, 12.5), dot(13.5, 11.5), dot(3.5, 12)),
  place('more', 'M3 8h10', dot(3, 8), dot(8, 8), dot(13, 8)),
]

const BY_ID: ReadonlyMap<string, Glyph> = new Map(GLYPHS.map((x) => [x.id, x]))

/** The serialised inline svg of a glyph id (currentColor, aria-hidden, no title); undefined for an unknown id. */
export function svgOf(id: string): string | undefined {
  const x = BY_ID.get(id)
  if (!x) return undefined
  const d = x.paths.map((p) => `<path d="${p}"/>`).join('')
  return `<svg viewBox="0 0 ${x.width} 16" width="${x.width}" height="16" fill="none" stroke="currentColor" stroke-width="${STROKE_WIDTH}" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${d}</svg>`
}
