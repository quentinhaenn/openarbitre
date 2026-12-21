// Text contrast over a textured ground, sampled from a screenshot (C-AR-17): no dependency, 8-bit RGB(A) PNG only.
import { inflateSync } from 'node:zlib'

/** Decoded pixels of a non-interlaced 8-bit RGB or RGBA PNG. */
export function decodePng(buf) {
  let i = 8, idat = [], w = 0, h = 0, bpp = 0
  while (i < buf.length) {
    const n = buf.readUInt32BE(i), type = buf.toString('ascii', i + 4, i + 8), c = buf.subarray(i + 8, i + 8 + n)
    if (type === 'IHDR') { w = c.readUInt32BE(0); h = c.readUInt32BE(4); bpp = c[9] === 6 ? 4 : 3; if (c[8] !== 8 || c[12]) throw new Error('8-bit non-interlaced PNG only') }
    if (type === 'IDAT') idat.push(c)
    i += 12 + n
  }
  const raw = inflateSync(Buffer.concat(idat)), st = w * bpp, px = Buffer.alloc(h * st)
  for (let y = 0; y < h; y++) {
    const f = raw[y * (st + 1)], src = y * (st + 1) + 1, row = y * st
    for (let x = 0; x < st; x++) {
      const a = x >= bpp ? px[row + x - bpp] : 0, b = y ? px[row - st + x] : 0, c = x >= bpp && y ? px[row - st + x - bpp] : 0
      const p = a + b - c, pr = Math.abs(p - a) <= Math.abs(p - b) && Math.abs(p - a) <= Math.abs(p - c) ? a : Math.abs(p - b) <= Math.abs(p - c) ? b : c
      px[row + x] = (raw[src + x] + [0, a, b, (a + b) >> 1, pr][f]) & 255
    }
  }
  return { w, h, bpp, px }
}

const lin = (v) => (v /= 255) <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4
export const luminance = ([r, g, b]) => 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
export const ratio = (la, lb) => (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05)

/** The darkest luminance in `box`, each pixel averaged with its 3×3 neighbours (the scale of a letter stroke). */
export function darkest({ w, bpp, px }, { x0, x1, y0, y1 }) {
  let min = 1
  for (let y = y0; y < y1; y += 2) for (let x = x0; x < x1; x += 2) {
    const s = [0, 0, 0]
    for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) for (let k = 0; k < 3; k++) s[k] += px[((y + dy) * w + x + dx) * bpp + k]
    min = Math.min(min, luminance(s.map((v) => v / 9)))
  }
  return min
}
