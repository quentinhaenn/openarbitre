#!/usr/bin/env python3
"""Build index.html (review gallery) from README.md, jargon.md and notifications.md. Usage: wireframe/gallery.py"""
import html, re
from pathlib import Path

here = Path(__file__).parent

def inline(t):
    t = html.escape(t, quote=False)
    t = re.sub(r'\*\*(.+?)\*\*', r'<b>\1</b>', t)
    t = re.sub(r'(?<![\w*])\*(.+?)\*(?!\w)', r'<i>\1</i>', t)
    t = re.sub(r'`(.+?)`', r'<code>\1</code>', t)
    return re.sub(r'\[(.+?)\]\((.+?)\)', r'<a href="#\2">\1</a>', t)

def table(lines):
    rows = [[c.strip() for c in l.strip().strip('|').split('|')] for l in lines if not re.match(r'^\|[-| ]+\|$', l.strip())]
    head, body = rows[0], rows[1:]
    return '<table><tr>' + ''.join(f'<th>{inline(c)}</th>' for c in head) + '</tr>' + ''.join('<tr>' + ''.join(f'<td>{inline(c)}</td>' for c in r) + '</tr>' for r in body) + '</table>'

def render(md):
    out, lines, i = [], md.splitlines(), 0
    while i < len(lines):
        l = lines[i]
        if l.startswith('|'):
            j = i
            while j < len(lines) and lines[j].startswith('|'): j += 1
            out.append(table(lines[i:j])); i = j; continue
        m = re.match(r'^### (\S+\.png): (.*)$', l) or re.match(r'^### (\S+\.png) ?(.*)$', l)
        if m:
            notes, i = [], i + 1
            while i < len(lines) and not lines[i].startswith('#'):
                n = re.match(r'^(\d+\.|-) (.*)$', lines[i])
                if n: notes.append((n[1], n[2]))
                i += 1
            ol = ''.join(f'<li{" class=plain" if k == "-" else ""}>{inline(t)}</li>' for k, t in notes)
            out.append(f'<figure id="{m[1]}"><a href="{m[1]}" target="_blank"><img src="{m[1]}" alt="{html.escape(m[1])}" loading="lazy"></a>'
                       f'<figcaption><h3>{html.escape(m[1])} <span>{inline(m[2])}</span></h3><ol>{ol}</ol></figcaption></figure>'); continue
        if l.startswith('# '): out.append(f'<h1>{inline(l[2:])}</h1>')
        elif l.startswith('## '): out.append(f'<h2>{inline(l[3:])}</h2>')
        elif l.strip(): out.append(f'<p>{inline(l)}</p>')
        i += 1
    return '\n'.join(out)

body = render((here / 'README.md').read_text())
for name in ('jargon.md', 'notifications.md'):
    body += f'<section id="{name}">' + render((here / name).read_text()) + '</section>'
css = """body{font:15px/1.5 -apple-system,system-ui,sans-serif;color:#18181b;background:#fafafa;margin:0;padding:32px 48px;max-width:1600px}
h1{font-size:28px;margin:0 0 8px}h2{margin:48px 0 12px;font-size:20px;border-bottom:1px solid #e4e4e7;padding-bottom:6px}
figure{display:grid;grid-template-columns:minmax(0,3fr) minmax(320px,2fr);gap:24px;margin:16px 0 32px;background:#fff;border:1px solid #e4e4e7;border-radius:12px;padding:16px}
img{width:100%;border-radius:8px;border:1px solid #e4e4e7}h3{margin:0 0 8px;font-size:15px}h3 span{font-weight:400;color:#52525b}
ol{margin:0;padding-left:22px}ol li{margin:6px 0}ol li::marker{color:#c026d3;font-weight:700}li.plain{list-style:disc}
code{background:#f4f4f5;padding:1px 4px;border-radius:4px;font-size:13px}table{border-collapse:collapse;background:#fff;margin:12px 0}
td,th{border:1px solid #e4e4e7;padding:6px 10px;text-align:left;vertical-align:top;font-size:14px}th{background:#f4f4f5}a{color:#4f46e5}"""
(here / 'index.html').write_text(f'<!doctype html><html lang="en"><head><meta charset="utf-8"><title>ST-45 wireframe</title><style>{css}</style></head><body>{body}</body></html>\n')
print('index.html written')
