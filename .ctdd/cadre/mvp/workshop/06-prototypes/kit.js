// Shared rendering helpers of the prototypes, v2: runes, constellation icons, seals, statements, .law, excerpts, terminals, chat, Ask Anvil, prototype bar.
(function () {
  const P = 'fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"'
  // UI glyphs. Places and objects are drawn as constellations: strokes ending in nodes, after the engraved graph of the logo.
  const G = {
    bell: '<path d="M4 11.5h8l-1-1.5V7a3 3 0 0 0-6 0v3z"/><path d="M7 13.2a1.2 1.2 0 0 0 2 0"/>',
    scale: '<path d="M8 3v10M5 13h6M3 5h10"/><path d="M3 5l-1.5 4h3zM13 5l-1.5 4h3z"/>',
    lens: '<circle cx="7" cy="7" r="4"/><path d="M10 10l3.5 3.5"/>',
    key: '<circle cx="5.5" cy="8" r="2.8"/><path d="M8.3 8H14M12 8v2.2M14 8v1.6"/>',
    recheck: '<path d="M12.5 6.5A5 5 0 1 0 13 9"/><path d="M13 3.5v3h-3"/>',
    check: '<path d="M3.5 8.5l3 3 6-7"/>', cross: '<path d="M4 4l8 8M12 4l-8 8"/>', circle: '<circle cx="8" cy="8" r="4.5"/>',
    chev: '<path d="M6 4l4 4-4 4"/>', down: '<path d="M4 6l4 4 4-4"/>', back: '<path d="M10 4L6 8l4 4"/>', ext: '<path d="M9 3h4v4M13 3L7 9M11 9.5V13H3V5h3.5"/>',
    dot: '<circle cx="8" cy="8" r="2.2" fill="currentColor" stroke="none"/>', plus: '<path d="M8 3v10M3 8h10"/>', send: '<path d="M2.5 8L14 2.5 10 14l-2-4.5z"/>',
    link: '<path d="M7 9a3 3 0 0 0 4 0l2-2a3 3 0 0 0-4-4l-1 1M9 7a3 3 0 0 0-4 0L3 9a3 3 0 0 0 4 4l1-1"/>',
    anvil: '<path d="M1.5 5h9.5c0 2 1.5 3 3.5 3v1.2H9.6l1 3H5.4l1-3C3.6 9.2 2.3 7.5 1.5 5z"/>',
    search: '<circle cx="7" cy="7" r="4.2"/><path d="M10.2 10.2L14 14"/>',
  }
  const C = { // constellations: [path, nodes]
    watch: ['M5 4h6M4.5 6.5h7l-1 6h-5zM8 12.5V15M6 2.5h4', [[6, 2.5], [10, 2.5], [8, 15]]],
    review: ['M7 7m-4 0a4 4 0 1 0 8 0a4 4 0 1 0-8 0M10 10l3.5 3.5', [[13.5, 13.5], [7, 3]]],
    pulls: ['M4 2.5v11M4 9c0-3.5 8-2 8-6.5', [[4, 2.5], [4, 13.5], [12, 2.5]]],
    law: ['M3.5 14.5V5.5a4.5 4.5 0 0 1 9 0v9zM6 7h4M6 9.5h4M6 12h2.5', [[3.5, 14.5], [12.5, 14.5]]],
    knowledge: ['M3 4l4.5 3.5L12.5 3M7.5 7.5l2 5 4-1M7.5 7.5L3.5 12', [[3, 4], [7.5, 7.5], [12.5, 3], [9.5, 12.5], [13.5, 11.5], [3.5, 12]]],
    agenda: ['M8 1.5v13M8 3.5h3.5M8 6h2M8 8.5h4M8 11h2M8 13h3', [[8, 1.5], [8, 14.5]]],
    terminal: ['M2 3h12v10H2zM5 6.8l2 1.6-2 1.6M8.5 10.5H11', []],
    chat: ['M2 3h12v7.5H7.5L4.5 13.5v-3H2z', [[5, 6.8], [8, 6.8], [11, 6.8]]],
    ask: ['M8 1.8c2.2 3 4.2 4.3 4.2 7.2a4.2 4.2 0 0 1-8.4 0c0-2 1.4-3.1 2-4.2.5 1.5 1.4 2.2 2.1 2.2-.6-1.9 0-3.4.1-5.2z', [[8, 14.6]]],
    agents: ['M9.5 2l4.5 4.5-2 2L7.5 4zM8.5 6.5L2.5 12.5l1.5 1.5 6-6', [[2.5, 12.5]]],
    settings: ['M8 8m-5.5 0a5.5 5.5 0 1 0 11 0a5.5 5.5 0 1 0-11 0M8 2.5v11M3.2 5.3l9.6 5.4M3.2 10.7l9.6-5.4', []],
  }
  function glyph(n, cls = '') {
    if (C[n]) { const [d, nodes] = C[n]; return `<svg class="g ${cls}" viewBox="0 0 16 16" aria-hidden="true" ${P}><path d="${d}"/>${nodes.map(([x, y]) => `<circle cx="${x}" cy="${y}" r="1.25" fill="currentColor" stroke="none"/>`).join('')}</svg>` }
    return `<svg class="g ${cls}" viewBox="0 0 16 16" aria-hidden="true" ${P}>${G[n] || ''}</svg>`
  }
  // Runes on a 12×16 grid. Neutral futhark forms plus Anvil's own; no rune with an extremist history (05 "Runes").
  const R = {
    need: 'M6 1v14M3 5.5l6 5',                                  // naudiz: needs the pilot
    holds: 'M2 2v12M10 2v12M2 2l8 12M10 2L2 14',                // dagaz: proven, passes
    broken: 'M2 2l8 12M10 2L2 14',                              // gebo form as the frozen cross: failed (a stave with an X is Hagal, excluded)
    unknown: 'M3 1v14M3 1l3 3.5L9 1M3 15l3-3.5L9 15',            // perthro: not known
    still: 'M6 1v14',                                           // isa: never exercised, skipped, idle
    drift: 'M6 1c-3.5 3.5 3.5 3.5 0 7s3.5 3.5 0 7',              // Anvil: the bent stave, stale
    ride: 'M3 1v14M3 1l5 3.5L3 8l5 7',                          // raido: under way, running
    pair: 'M2 15V1l4 4.5L10 1v14',                              // ehwaz: waits on another
    thorn: 'M3 1v14M3 4.5l5 3.5-5 3.5',                         // thurisaz: blocked
    season: 'M2.5 2h7L2.5 14h7z',                               // Anvil: the hourglass, queued (replaces Jera, read as Sowilo at 12 px)
    union: 'M3 15V1l6 4v10',                                    // uruz: merged, made one
    sketch: 'M9.5 2.5h-7v11h7',                                 // Anvil: the open frame, draft
    sealed: 'M6 1v14M3 1h6M3 15h6',                             // Anvil: the capped stave, closed
    seed: 'M6 1l4.5 7L6 15 1.5 8z',                             // ingwaz: in the forge, open
    word: 'M3 1v14M3 1l6 3.5M3 5.5l6 3.5',                      // ansuz: declared intent
    torch: 'M9 2L3 8l6 6',                                      // kenaz: Anvil's reading
    fact: 'M3.5 4h5v8h-5z',                                     // Anvil: the struck block, observed fact
    human: 'M2 15V1l8 8M10 15V1L2 9',                           // mannaz: the pilot
  }
  const rune = (n, cls = '') => `<svg class="rn ${cls}" viewBox="0 0 12 16" aria-hidden="true"><path d="${R[n] || R.still}"${n === 'fact' ? ' fill="currentColor"' : ''}/></svg>`
  // States: rune, tone, word. Tone follows the frozen rules: attention and red for the pilot, green for success only.
  const S = {
    need: ['need', 'need', 'needs you'], blocked: ['thorn', 'need', 'blocked'], waiting: ['pair', 'calm', 'waits on another'], running: ['ride', 'on', 'running'], idle: ['still', 'calm', 'idle'],
    draft: ['sketch', 'calm', 'draft'], open: ['seed', 'on', 'open'], queued: ['season', 'calm', 'queued'], merged: ['union', 'good', 'merged'], closed: ['sealed', 'calm', 'closed'],
    pass: ['holds', 'good', 'pass'], fail: ['broken', 'calm', 'fail'], skipped: ['still', 'calm', 'skipped'], suspended: ['still', 'calm', 'suspended'], pending: ['season', 'calm', 'pending'],
    stale: ['drift', 'need', 'stale'], unknown: ['unknown', 'calm', 'unknown'], conflict: ['broken', 'calm', 'conflicts'],
  }
  const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c])
  /** A state: rune plus word, never one without the other. */
  // ?glyphs=icons: the frozen state icons (palette.md) in place of runes, to compare (C-AR-13). Registers and seals keep their runes.
  let icons = false; try { icons = (new URLSearchParams(location.search).get('glyphs') || localStorage.getItem('proto-glyphs')) === 'icons' } catch (e) {}
  const ICON = { need: 'bell', thorn: 'bell', drift: 'bell', broken: 'cross', holds: 'check', union: 'check' }
  const stateGlyph = (r) => icons ? glyph(ICON[r] || 'circle').replace('class="g ', 'class="rn ic ') : rune(r)
  /** A state: glyph plus word, never one without the other. Red and amber only when it waits for the pilot (palette.md). */
  const st = (k, word, cls = '') => { const [r, tone, w] = S[k] || ['still', 'calm', k]; return `<span class="st ${tone} ${cls}">${stateGlyph(r)}${esc(word ?? w)}</span>` }
  const REG = { fact: ['fact', 'fact'], intent: ['word', 'intent'], reading: ['torch', 'Anvil reads'], unknown: ['unknown', 'unknown'] }
  /** One statement with its register rune and word. */
  const stmt = (s, cls = '') => `<div class="stmt ${s.r} ${cls}"><span class="reg">${rune(REG[s.r][0])}${REG[s.r][1]}</span><span><span class="t">${esc(s.t)}</span>${s.by ? `<span class="by">${esc(s.by)}</span>` : ''}</span></div>`
  const HM = {
    pass: ['struck', 'holds', 'pass'], passed: ['struck', 'holds', 'passed'], respected: ['struck', 'holds', 'respected'],
    vacuous: ['unstruck', 'still', 'unstruck · never exercised'], none: ['unstruck', 'still', 'no guarantee'], not_run: ['unstruck', 'still', 'not run'], missing: ['unstruck', 'unknown', 'missing'],
    fail: ['broken', 'broken', 'failed'], failed: ['broken', 'broken', 'failed'], violated: ['broken', 'broken', 'violated'], drift: ['tarnished', 'drift', 'drift'], stale: ['tarnished', 'drift', 'stale: law changed'],
  }
  /** A seal: the result's rune in a stamped cartouche, the engine letter, the word, the scope. */
  const hallmark = (letter, result, detail = '', bare = false) => {
    const [c, r, w] = HM[result] || ['unstruck', 'still', result]
    if (bare) return `<span class="seal ${c}" title="${esc(w)}"><span class="stamp">${rune(r)}<i>${esc(letter)}</i></span><span class="sr">${esc(w)}</span></span>`
    return `<span class="seal ${c}"><span class="stamp">${rune(r)}<i>${esc(letter)}</i></span><span class="w">${w}</span>${detail ? `<span class="s">${esc(detail)}</span>` : ''}</span>`
  }

  // .law v2 (05 ".law highlighting"). Keyword sets from crates/ctdd/src/lex.rs.
  const DECL = 'domain rigor bound invariant refusal policy transition temporal property degraded'.split(' ')
  const LOGIC = 'and or not implies in'.split(' ')
  const KW = DECL.concat(LOGIC, 'forall exists unique except unless given when initial precedes only may forbid from within expires_in after cooldown at allow was becomes changes created then ensure reject with unavailable times_out full'.split(' '))
  function lawLine(text, diags = []) {
    if (/^\s*%/.test(text)) return `<span class="l-cm">${esc(text)}</span>`
    const re = /(\\)([a-z_]+)|("[^"]*")|([A-Z]{2,4}-\d+)|(\d+(?::\d+)?(?:ms|s|min|h|d)?\b)|([<>=!]=?)|([A-Za-z_]\w*(?:\.[A-Za-z_]\w*)*)|(\s+)|(.)/g
    let m, out = '', first = true
    while ((m = re.exec(text))) {
      const t = m[0], col = m.index + 1
      const bad = diags.some((d) => col >= d.col && col < d.end) ? ' l-bad' : ''
      let h
      if (m[1]) {
        const k = m[2], cls = !KW.includes(k) ? 'l-clause l-bad' : DECL.includes(k) ? 'l-decl' : LOGIC.includes(k) ? 'l-logic' : 'l-clause'
        h = `<span class="${cls}${bad}"><span class="l-bs">\\</span>${esc(k)}</span>`
        if (first && cls === 'l-clause') h = `<span class="l-lead">${h}</span>`
      } else if (m[3]) h = `<span class="l-title${bad}">${esc(t)}</span>`
      else if (m[4]) h = `<span class="l-id">${esc(t)}</span>`
      else if (m[5]) h = `<span class="l-lit${bad}">${esc(t)}</span>`
      else if (m[6]) h = `<span class="l-op">${esc(t)}</span>`
      else if (m[7]) h = /^[A-Z]/.test(t) || (/_/.test(t) && !t.includes('.')) ? `<span class="l-lit${bad}">${esc(t)}</span>` : `<span class="l-path${bad}">${t.split('.').map(esc).join('<span class="l-dot">.</span>')}</span>`
      else h = esc(t)
      if (!m[8]) first = false
      out += h
    }
    return out
  }
  /** A whole .law listing: gutter seals per rule, an inlaid bracket over each rule's lines, diagnostics under their line. */
  function lawBlock(lines, o = {}) {
    const diags = o.diags || [], seals = o.seals || {}, changed = new Set(o.changed || [])
    const ruleAt = []; let cur = null
    lines.forEach((t, i) => { const m = t.match(/^\\[a-z_]+\s+([A-Z]{2,4}-\d+)/); if (m) cur = m[1]; else if (!t.trim()) cur = null; ruleAt[i] = cur })
    return `<div class="law" ${o.label ? `aria-label="${esc(o.label)}"` : ''}>` + lines.map((t, i) => {
      const id = ruleAt[i], start = id && ruleAt[i - 1] !== id, end = id && ruleAt[i + 1] !== id
      const br = id ? `in${start ? ' top' : ''}${end ? ' end' : ''}` : ''
      const ds = diags.filter((d) => d.line === i + 1)
      const seal = start && seals[id] ? hallmark('L', seals[id], '', true) : ''
      return `<div class="row${o.sel && id === o.sel ? ' sel' : ''}${changed.has(i + 1) ? ' chg' : ''}" data-line="${i + 1}"${id ? ` data-rule="${id}"` : ''}><span class="gut">${seal}</span><span class="br ${br}"></span><span class="n">${i + 1}</span><span class="tx">${lawLine(t, ds) || ' '}</span></div>`
        + ds.map((d) => `<div class="row"><span></span><span class="br ${id ? 'in' : ''}"></span><span></span><span class="diag">${rune('broken')} l.${d.line} c.${d.col}–${d.end} · ${esc(d.code)} · ${esc(d.message)}</span></div>`).join('')
    }).join('') + '</div>'
  }
  /** A code excerpt: [line, text, kind] rows, kind del|add|ctx|hit; `more` adds context expanders. */
  function excerpt(ev, more = true) {
    const sign = { del: '−', add: '+', ctx: ' ', hit: '›' }
    const rows = ev.lines.map(([n, t, k]) => `<div class="ln ${k}"><span class="n">${n}</span><span class="sg">${sign[k]}</span><span class="tx">${esc(t)}</span></div>`).join('')
    const head = `<div class="head"><span>${esc(ev.path)} · ${ev.side === 'old' ? 'before' : 'after'} · l.${ev.range[0]}–${ev.range[1]}</span><a href="#" onclick="return false">full file ${glyph('ext', 'sm')}</a></div>`
    return `<div class="code">${head}${more ? '<button class="more">↑ 5 more lines</button>' : ''}${rows}${more ? '<button class="more">↓ 5 more lines</button>' : ''}</div>`
  }
  /** A terminal: header with state, plain lines; the pilot's shell shows a cursor. */
  function term(t) {
    const k = t.state === 'running' ? 'running' : t.state === 'blocked' ? 'blocked' : 'idle'
    return `<div class="term"><div class="th">${glyph('terminal', 'sm')}<b>${esc(t.title)}</b>${st(k)}<span style="margin-left:auto">${t.kind === 'pilot' ? 'your shell' : 'read only · ask to type'}</span></div><pre>${t.lines.map(([c, x]) => `<span class="${c}">${c === 'agent' ? '› ' : ''}${esc(x)}</span>`).join('\n')}${t.kind === 'pilot' ? '<span class="cursor"></span>' : ''}</pre></div>`
  }
  /** A conversation with an agent, and its composer. Talking authorises nothing. */
  function chat(c) {
    return `<div class="chat">${c.messages.map((m) => `<div class="msg ${m.from}"><span class="who">${m.from === 'pilot' ? 'you' : esc(c.with)} · ${m.at}</span><div class="tx">${esc(m.text)}${m.refs ? ` <span class="chip">${glyph('link', 'sm')}${m.refs.map(esc).join(', ')}</span>` : ''}</div></div>`).join('')}
      <div class="compose"><span><span class="chip">${glyph('link', 'sm')}${esc(c.about.type)} ${esc(c.about.id)}</span></span><textarea aria-label="Message to ${esc(c.with)}" placeholder="Write to ${esc(c.with)}"></textarea><span class="t-fine">Talking authorises nothing: decisions stay buttons.</span></div></div>`
  }
  /** Ask Anvil about the focused screen: a question, Anvil's reading, what it cited. */
  function ask(key) {
    const a = (window.ANVIL.assistant || {})[key]; if (!a) return ''
    return `<div class="ask"><div class="q">${esc(a.q)}</div><div class="a">${esc(a.a)}</div><div class="t-fine" style="display:flex;gap:6px;align-items:center;margin-bottom:6px">${rune('torch')}Anvil reads · cites what it read · decides nothing</div><div class="cites">${a.cites.map((c) => `<span class="chip">${glyph('link', 'sm')}${esc(c)}</span>`).join('')}</div>
      <input class="field" style="margin-top:10px" aria-label="Ask Anvil about this screen" placeholder="Ask about what you see"></div>`
  }
  // Ornaments: inlaid vine divider (leaves and spirals of the logo), interlace corners.
  const VH = '<path d="M64 9C70 9 74 5 80 5c6 0 9 5 5 6.5-3 1-5-2-2.5-3"/><path d="M71 7.2C72.5 3 77 1.5 79 2c-2 2.6-5 4.6-8 5.2z" fill="currentColor" stroke="none"/><path d="M75 10.6c2 3 6 4.4 8 3.8-2-1.8-4.6-3.4-8-3.8z" fill="currentColor" stroke="none"/>'
  const vine = () => `<div class="vine" aria-hidden="true"><svg viewBox="0 0 120 18" fill="none" stroke="currentColor" stroke-width="1.1" stroke-linecap="round">${VH}<g transform="translate(120 0) scale(-1 1)">${VH}</g><path d="M60 4.5L64.5 9 60 13.5 55.5 9z"/><circle cx="60" cy="9" r="1.3" fill="currentColor" stroke="none"/></svg></div>`
  const KN = '<svg class="kn" viewBox="0 0 22 22" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"><path d="M2 21V9a7 7 0 0 1 7-7h12"/><path d="M6 21v-9.5A4.5 4.5 0 0 1 10.5 7H21"/><path d="M2 14.5h5.5a3.5 3.5 0 0 0 3.5-3.5V2"/></svg>'
  const knots = () => ['tl', 'tr', 'bl', 'br'].map((p) => KN.replace('class="kn"', `class="kn ${p}" aria-hidden="true"`)).join('')

  /** Prototype switches: theme, motion, ornament level (0–3), plus page-specific buttons. */
  const store = (k, v) => { try { const key = `proto-${k}:${location.pathname}`; return v === undefined ? localStorage.getItem(key) : localStorage.setItem(key, v) } catch { return null } }
  function bar(extra = '') {
    const root = document.documentElement, q = new URLSearchParams(location.search)
    root.dataset.theme = q.get('theme') || store('theme') || root.dataset.theme || 'parchment'
    root.dataset.orn = q.get('orn') || store('orn') || root.dataset.orn || '2'
    if (q.get('still')) root.classList.add('no-anim')
    const el = document.createElement('div'); el.className = 'proto-bar'; el.setAttribute('aria-label', 'Prototype controls')
    el.innerHTML = `<span class="proto-note">Prototype · fictional data</span><button class="btn" data-x="theme"></button><button class="btn" data-x="glyphs">${icons ? 'State runes' : 'State icons'}</button><button class="btn" data-x="orn"></button><button class="btn" data-x="motion"></button>${extra}`
    const paint = () => {
      el.querySelector('[data-x=theme]').textContent = root.dataset.theme === 'forge' ? 'Parchment' : 'Forge'
      el.querySelector('[data-x=orn]').textContent = `Ornament ${root.dataset.orn}/3`
      el.querySelector('[data-x=motion]').textContent = root.classList.contains('no-anim') ? 'Motion on' : 'Reduce motion'
    }
    el.addEventListener('click', (e) => {
      const x = e.target.closest('[data-x]')?.dataset.x
      if (x === 'theme') { root.dataset.theme = root.dataset.theme === 'forge' ? 'parchment' : 'forge'; store('theme', root.dataset.theme) }
      if (x === 'orn') { root.dataset.orn = String((+root.dataset.orn + 1) % 4); store('orn', root.dataset.orn) }
      if (x === 'motion') root.classList.toggle('no-anim')
      if (x === 'glyphs') { try { localStorage.setItem('proto-glyphs', icons ? 'runes' : 'icons') } catch (e2) {} const u = new URL(location.href); u.searchParams.set('glyphs', icons ? 'runes' : 'icons'); location.href = u.href; return }
      paint()
    })
    document.body.append(el); paint()
  }
  window.KIT = { glyph, rune, st, esc, stmt, hallmark, lawLine, lawBlock, excerpt, term, chat, ask, vine, knots, bar, RUNES: Object.keys(R), STATES: S }
})()
