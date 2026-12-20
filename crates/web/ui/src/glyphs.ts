// Glyph data (ST-203 R-40): path strings on a 16 px grid, drawn by marks.tsx (PR 2). Data only, no JSX. Skeleton: data in T-4.
export type GlyphGroup = 'register' | 'state' | 'rim' | 'place'
export type Glyph = { id: string; group: GlyphGroup; width: number; height: 16; paths: readonly string[] }

export const STROKE_WIDTH = 1.5
// TODO(T-4): the 27 glyphs of R-40, shapes from .ctdd/cadre/mvp/workshop/06-prototypes/ (read, not imported).
export const GLYPHS: readonly Glyph[] = []

/** The serialised inline svg of a glyph id (currentColor, aria-hidden, no title); undefined for an unknown id. */
export function svgOf(id: string): string | undefined {
  void id
  throw new Error('TODO ST-203 T-4: svgOf')
}
