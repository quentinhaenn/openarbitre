import html, re
def md2html(t):
    o = []
    for l in t.splitlines():
        e = html.escape(l)
        e = re.sub(r"\*\*(.+?)\*\*", r"<b>\1</b>", e); e = re.sub(r"`(.+?)`", r"<code>\1</code>", e)
        o.append(f"<h4>{e[3:]}</h4>" if l.startswith("## ") else f"<h3>{e[2:]}</h3>" if l.startswith("# ") else f"<p class=b>{e[2:]}</p>" if l.startswith("- ") else f"<p class=s>{e.strip()}</p>" if l.startswith("  ") else f"<p>{e}</p>" if e else "")
    return "\n".join(o)
