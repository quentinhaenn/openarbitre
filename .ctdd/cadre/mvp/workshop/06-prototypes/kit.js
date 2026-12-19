// Shared rendering helpers of the prototypes: glyphs, statements, hallmarks, .law highlighting, excerpts, the prototype bar.
(function () {
  const P = 'fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"'
  const G = {
    bell: '<path d="M4 11.5h8l-1-1.5V7a3 3 0 0 0-6 0v3z"/><path d="M7 13.2a1.2 1.2 0 0 0 2 0"/>',
    scale: '<path d="M8 3v10M5 13h6M3 5h10"/><path d="M3 5l-1.5 4h3zM13 5l-1.5 4h3z"/>',
    lens: '<circle cx="7" cy="7" r="4"/><path d="M10 10l3.5 3.5"/>',
    key: '<circle cx="5.5" cy="8" r="2.8"/><path d="M8.3 8H14M12 8v2.2M14 8v1.6"/>',
    recheck: '<path d="M12.5 6.5A5 5 0 1 0 13 9"/><path d="M13 3.5v3h-3"/>',
    fact: '<rect x="5" y="5" width="6" height="6" fill="currentColor" stroke="none"/>',
    intent: '<path d="M3 13c3-1 7-5 9.5-9.5C8 6 5 9 3 13z"/><path d="M3 13l3-3"/>',
    reading: '<path d="M6 3L3 8l3 5M10 3l3 5-3 5"/>',
    unknown: '<path d="M8 2.5L13.5 8 8 13.5 2.5 8z"/>',
    check: '<path d="M3.5 8.5l3 3 6-7"/>', cross: '<path d="M4 4l8 8M12 4l-8 8"/>', circle: '<circle cx="8" cy="8" r="4.5"/>',
    chev: '<path d="M6 4l4 4-4 4"/>', back: '<path d="M10 4L6 8l4 4"/>', ext: '<path d="M9 3h4v4M13 3L7 9M11 9.5V13H3V5h3.5"/>',
    dot: '<circle cx="8" cy="8" r="2.2" fill="currentColor" stroke="none"/>', link: '<path d="M7 9a3 3 0 0 0 4 0l2-2a3 3 0 0 0-4-4l-1 1M9 7a3 3 0 0 0-4 0L3 9a3 3 0 0 0 4 4l1-1"/>',
    anvil: '<path d="M2 5h9c0 2 1.5 3 3 3v1H9l1 3H5l1-3c-2 0-3-1.5-4-4z"/>',
    working: '<path d="M8 3v5l3 2"/><circle cx="8" cy="8" r="5.5"/>',
  }
  const glyph = (n, cls = '') => `<svg class="g ${cls}" viewBox="0 0 16 16" aria-hidden="true" ${P}>${G[n] || ''}</svg>`
  const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c])
  const REG = { fact: ['fact', 'fact'], intent: ['intent', 'intent'], reading: ['reading', 'Anvil reads'], unknown: ['unknown', 'unknown'] }
  /** One statement with its register mark and word (never colour alone). */
  const stmt = (s) => `<div class="stmt ${s.r}"><span class="reg">${glyph(REG[s.r][0], 'sm')}${REG[s.r][1]}</span><span><span class="t">${esc(s.t)}</span>${s.by ? `<span class="by">${esc(s.by)}</span>` : ''}</span></div>`
  const HM = {
    pass: ['struck', 'pass'], passed: ['struck', 'passed'], respected: ['struck', 'respected'],
    vacuous: ['unstruck', 'unstruck · never exercised'], none: ['unstruck', 'no guarantee'], not_run: ['unstruck', 'not run'], missing: ['unstruck', 'missing'],
    fail: ['broken', 'failed'], failed: ['broken', 'failed'], violated: ['broken', 'violated'], drift: ['tarnished', 'drift'], stale: ['tarnished', 'stale: law changed'],
  }
  /** A hallmark: engine letter, result word, scope or counts. */
  const hallmark = (letter, result, detail = '') => { const [c, w] = HM[result] || ['unstruck', result]; return `<span class="hm ${c}"><span class="stamp">${letter}</span><span class="w">${w}</span>${detail ? `<span class="s">${esc(detail)}</span>` : ''}</span>` }
  const KW = 'domain rigor bound invariant refusal policy transition temporal property degraded forall exists unique except unless given when initial and or not implies in precedes only may forbid from within expires_in after cooldown at allow was becomes changes created then ensure reject with unavailable times_out full'.split(' ')
  /** Highlights one .law line into token spans; `diag` underlines [col, end). */
  function lawLine(text, diag) {
    if (/^\s*%/.test(text)) return `<span class="cm">${esc(text)}</span>`
    const out = []; let i = 0
    const re = /(\\[a-z_]+)|("[^"]*")|([A-Z]{2,4}-\d+)|(\d+(?:min|h|s|ms|%)?)|([<>=!]=?|\+)|([A-Za-z_][\w.]*)|(\s+)|(.)/g
    let m
    while ((m = re.exec(text))) {
      const [t] = m; const col = m.index + 1
      const cls = m[1] ? (KW.includes(t.slice(1)) ? 'k' : 'k squig') : m[2] ? 'ti' : m[3] ? 'id' : m[4] ? 'lt' : m[5] ? 'op' : m[6] ? 'tm' : ''
      const bad = diag && col >= diag.col && col < diag.end
      out.push(cls || bad ? `<span class="${cls}${bad ? ' squig' : ''}">${esc(t)}</span>` : esc(t)); i++
    }
    return out.join('')
  }
  /** A code excerpt: [line, text, kind] rows, kind del|add|ctx|hit; `more` adds context expanders. */
  function excerpt(ev, more = true) {
    const sign = { del: '−', add: '+', ctx: ' ', hit: '›' }
    const rows = ev.lines.map(([n, t, k]) => `<div class="ln ${k}"><span class="n">${n}</span><span class="sg">${sign[k]}</span><span class="tx">${esc(t)}</span></div>`).join('')
    const head = `<div class="head"><span>${esc(ev.path)} · ${ev.side === 'old' ? 'before' : 'after'} · l.${ev.range[0]}–${ev.range[1]}</span><a href="#" onclick="return false">full file ${glyph('ext', 'sm')}</a></div>`
    return `<div class="code">${head}${more ? '<button class="more">↑ 5 more lines</button>' : ''}${rows}${more ? '<button class="more">↓ 5 more lines</button>' : ''}</div>`
  }
  /** Prototype switches: theme, motion, and a live event to show the motion catalogue. */
  // Storage may be refused (sandboxed frame): the theme then lasts for the visit only.
  const store = (op, v) => { try { const k = 'proto-theme:' + location.pathname; return op === 'get' ? localStorage.getItem(k) : localStorage.setItem(k, v) } catch { return null } }
  function bar(extra = '') {
    const root = document.documentElement
    root.dataset.theme = store('get') || root.dataset.theme || 'parchment'
    const el = document.createElement('div'); el.className = 'proto-bar'; el.setAttribute('aria-label', 'Prototype controls')
    el.innerHTML = `<span class="proto-note">Prototype · fictional data</span><button class="btn" data-x="theme"></button><button class="btn" data-x="motion"></button>${extra}`
    const paint = () => { el.querySelector('[data-x=theme]').textContent = root.dataset.theme === 'forge' ? 'Parchment' : 'Forge'; el.querySelector('[data-x=motion]').textContent = root.classList.contains('no-anim') ? 'Motion on' : 'Reduce motion' }
    el.addEventListener('click', (e) => {
      const x = e.target.closest('[data-x]')?.dataset.x
      if (x === 'theme') { root.dataset.theme = root.dataset.theme === 'forge' ? 'parchment' : 'forge'; store('set', root.dataset.theme) }
      if (x === 'motion') root.classList.toggle('no-anim')
      paint()
    })
    document.body.append(el); paint()
    const q = new URLSearchParams(location.search)
    if (q.get('theme')) root.dataset.theme = q.get('theme')
    if (q.get('still')) root.classList.add('no-anim')
    paint()
  }
  window.KIT = { glyph, esc, stmt, hallmark, lawLine, excerpt, bar }
})()
