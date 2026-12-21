# Generates the G3 metal textures into crates/web/ui/public/textures (design system C-AR-19). Run: python3 -I scripts/textures.py crates/web/ui/public/textures
import math, os, random, sys
out = sys.argv[1]
os.makedirs(out, exist_ok=True)

def crack(rng, x, y, ang, length, w0, dark, lip, lip_op, bounds, depth=0):
    """A jagged, tapering crack that may fork: a random walk with sharp turns (not the soft curve of noise)."""
    pts = [(x, y)]
    paths = []
    n = max(2, int(length / 3))
    for i in range(n):
        ang += rng.uniform(-0.75, 0.75) * (0.6 if i % 3 else 1.2)
        step = rng.uniform(1.6, 4.2)
        x, y = x + step * math.cos(ang), y + step * math.sin(ang)
        x0, y0, x1, y1 = bounds
        if not (x0 <= x <= x1 and y0 <= y <= y1):
            break
        pts.append((x, y))
        if depth < 2 and rng.random() < 0.13:
            paths += crack(rng, x, y, ang + rng.choice([-1, 1]) * rng.uniform(.5, 1.1), length * rng.uniform(.25, .5), w0 * .6, dark, lip, lip_op, bounds, depth + 1)
    segs = []
    for i in range(len(pts) - 1):
        w = max(.25, w0 * (1 - i / len(pts)))
        (ax, ay), (bx, by) = pts[i], pts[i + 1]
        segs.append(f'<line x1="{ax+.5:.1f}" y1="{ay+.6:.1f}" x2="{bx+.5:.1f}" y2="{by+.6:.1f}" stroke="{lip}" stroke-opacity="{lip_op}" stroke-width="{w*.8:.2f}"/>')
        segs.append(f'<line x1="{ax:.1f}" y1="{ay:.1f}" x2="{bx:.1f}" y2="{by:.1f}" stroke="{dark}" stroke-width="{w:.2f}"/>')
    return segs + paths

def relief(fid, freq, octaves, seed, scale, elev, slope, intercept):
    return f'''<filter id="{fid}" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB">
  <feTurbulence type="fractalNoise" baseFrequency="{freq}" numOctaves="{octaves}" seed="{seed}" stitchTiles="stitch"/>
  <feDiffuseLighting surfaceScale="{scale}" lighting-color="#fff"><feDistantLight azimuth="235" elevation="{elev}"/></feDiffuseLighting>
  <feComponentTransfer><feFuncR type="linear" slope="{slope}" intercept="{intercept}"/><feFuncG type="linear" slope="{slope}" intercept="{intercept}"/><feFuncB type="linear" slope="{slope}" intercept="{intercept}"/></feComponentTransfer>
</filter>'''

def specks(fid, freq, seed, k, cut):
    return f'''<filter id="{fid}" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB">
  <feTurbulence type="fractalNoise" baseFrequency="{freq}" numOctaves="2" seed="{seed}" stitchTiles="stitch"/>
  <feColorMatrix values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  {k} 0 0 0 -{cut}"/>
</filter>'''

# 1. Iron, as a soft-light overlay (grey 50 % changes nothing): hammered relief and a few pits. Calm: text sits on it.
iron = f'''<svg xmlns="http://www.w3.org/2000/svg" width="420" height="420">
<defs>{relief('r', '.014', 5, 4, 1.25, 64, 1.12, -.5)}{specks('p', '.42', 9, 10, 7.6)}</defs>
<rect width="100%" height="100%" filter="url(#r)"/>
<rect width="100%" height="100%" filter="url(#p)" opacity=".5"/>
</svg>'''
open(f'{out}/iron.svg', 'w').write(iron)

# 2. The lintel: the same iron, one wide tile, with old cracks running in from its edges and a worn lower lip.
rng = random.Random(7)  # noqa: S311 seeded texture layout, not security
W, H = 1600, 48
cr = []
for x, from_top in [(140, False), (520, True), (905, False), (1210, True), (1480, False)]:
    y = 1 if from_top else H - 1
    cr += crack(rng, x, y, (math.pi / 2 if from_top else -math.pi / 2) + rng.uniform(-.5, .5), rng.uniform(14, 30), 1.1, '#02060b', '#a9bdd4', .22, (0, 0, W, H))
lintel = f'''<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}">
<defs>{relief('r', '.02 .05', 5, 11, 1.4, 60, 1.15, -.52)}</defs>
<rect width="100%" height="100%" filter="url(#r)"/>
<g stroke-linecap="round" opacity=".9">{''.join(cr)}</g>
</svg>'''
open(f'{out}/lintel.svg', 'w').write(lintel)

# 3. The seam: a forged bronze strap, darkened with age, worn bright on its upper edge, verdigris only in the hollows
#    by its edges and rivets, hairline cracks, domed rivets set at uneven steps.
def seam(vertical):
    L, T = 340, 14
    r = random.Random(3)  # noqa: S311 seeded texture layout, not security
    rivets = [52, 203]
    cracks = []
    for x in (118, 262, 309):
        top = r.random() < .5
        cracks += crack(r, x, 2 if top else T - 2, (math.pi / 2 if top else -math.pi / 2) + r.uniform(-.7, .7), r.uniform(5, 9), .7, '#0a0703', '#e2c48a', .3, (0, 1, L, T - 1))
    body = f'''
<defs>
  <linearGradient id="b" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0" stop-color="#120d06"/><stop offset=".09" stop-color="#9c7a45"/><stop offset=".18" stop-color="#6e5432"/>
    <stop offset=".5" stop-color="#4b3a22"/><stop offset=".82" stop-color="#33271a"/><stop offset=".93" stop-color="#1c150c"/><stop offset="1" stop-color="#070502"/>
  </linearGradient>
  <linearGradient id="edge" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff"/><stop offset=".3" stop-color="#000"/><stop offset=".7" stop-color="#000"/><stop offset="1" stop-color="#fff"/></linearGradient>
  <mask id="m"><rect width="{L}" height="{T}" fill="url(#edge)"/>{''.join(f'<circle cx="{x}" cy="{T/2}" r="7" fill="#fff" opacity=".8"/>' for x in rivets)}</mask>
  <radialGradient id="rv" cx=".36" cy=".3" r=".8">
    <stop offset="0" stop-color="#e9cf93"/><stop offset=".2" stop-color="#b48d4c"/><stop offset=".55" stop-color="#5e4629"/><stop offset="1" stop-color="#150f07"/>
  </radialGradient>
  <filter id="age" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB">
    <feTurbulence type="fractalNoise" baseFrequency=".13 .17" numOctaves="4" seed="5" stitchTiles="stitch"/>
    <feDiffuseLighting surfaceScale="1.1" lighting-color="#fff"><feDistantLight azimuth="235" elevation="55"/></feDiffuseLighting>
    <feComponentTransfer><feFuncR type="linear" slope="1.3" intercept="-.08"/><feFuncG type="linear" slope="1.3" intercept="-.08"/><feFuncB type="linear" slope="1.3" intercept="-.08"/></feComponentTransfer>
    <feComposite in2="SourceGraphic" operator="arithmetic" k1="1"/>
  </filter>
  <filter id="pat" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB">
    <feTurbulence type="fractalNoise" baseFrequency=".16 .3" numOctaves="3" seed="12" stitchTiles="stitch"/>
    <feColorMatrix values="0 0 0 0 .25  0 0 0 0 .37  0 0 0 0 .34  0 0 0 6 -3.1"/>
  </filter>
  {specks('p', '.9', 2, 12, 9.4)}
</defs>
<rect width="{L}" height="{T}" fill="url(#b)" filter="url(#age)"/>
<rect width="{L}" height="{T}" filter="url(#pat)" mask="url(#m)" opacity=".75"/>
<rect width="{L}" height="{T}" filter="url(#p)" opacity=".45"/>
<g stroke-linecap="round">{''.join(cracks)}</g>'''
    for x in rivets:
        body += f'''
<ellipse cx="{x+.9}" cy="{T/2+1.1}" rx="4.6" ry="4.4" fill="#000" opacity=".5"/>
<circle cx="{x}" cy="{T/2}" r="3.8" fill="url(#rv)"/>
<circle cx="{x}" cy="{T/2}" r="3.8" fill="none" stroke="#0e0a05" stroke-width=".5" opacity=".7"/>
<path d="M{x-2.5} {T/2-.4} a2.7 2.7 0 0 1 2.9 -2.6" stroke="#fff1c8" stroke-width=".6" fill="none" opacity=".45"/>'''
    if not vertical:
        return f'<svg xmlns="http://www.w3.org/2000/svg" width="{L}" height="{T}">{body}\n</svg>'
    # the lit bevel stays on the side facing the lamp (upper left): mirror after the turn
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="{T}" height="{L}"><g transform="matrix(0 1 1 0 0 0)">{body}\n</g></svg>'
open(f'{out}/seam-h.svg', 'w').write(seam(False))
open(f'{out}/seam-v.svg', 'w').write(seam(True))
# 4. Vellum: a skin, not a paper. Clouds at two scales, lighter translucent patches, cool and warm drifts,
#    and rare follicle specks. No aligned fibres: those read as cloth.
def layer(freq, octaves, seed, rgb, k, cut, op=1):
    r, g, b = rgb
    return (f'<filter id="f{seed}" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB">'
            f'<feTurbulence type="fractalNoise" baseFrequency="{freq}" numOctaves="{octaves}" seed="{seed}" stitchTiles="stitch"/>'
            f'<feColorMatrix values="0 0 0 0 {r} 0 0 0 0 {g} 0 0 0 0 {b} {k} 0 0 0 -{cut}"/></filter>',
            f'<rect width="100%" height="100%" filter="url(#f{seed})" opacity="{op}"/>')
layers = [
    layer('.0032', 3, 41, (.36, .27, .14), .26, .1),        # large warm clouds
    layer('.011', 3, 42, (.38, .29, .16), .16, .065),        # smaller clouds
    layer('.008', 2, 43, (1, .99, .96), .5, .24),           # thinner, more translucent skin
    layer('.0045', 2, 44, (.45, .48, .52), .18, .08),       # a cool drift
    layer('1.3', 1, 45, (.24, .17, .09), 16, 13.4, .7),     # follicle specks, rare
    layer('.55', 1, 46, (.3, .22, .12), 11, 8.9, .5),       # a few larger specks
]
vellum = ('<svg xmlns="http://www.w3.org/2000/svg" width="720" height="720"><defs>' + ''.join(f for f, _ in layers)
          + '</defs>' + ''.join(r for _, r in layers) + '</svg>')
open(f'{out}/vellum.svg', 'w').write(vellum)
print('ok')
