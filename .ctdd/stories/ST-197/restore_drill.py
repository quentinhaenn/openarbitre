"""Restore drill of ST-197 (01_story.md, section 7). Works on copies of a finished backup only.

usage: python3 -I restore_drill.py <store.YYYY-MM-DD.bak> <anvil binary> <new private directory>

Every child gets ANVIL_STORE (and --store) set to the copy it works on, and an isolated HOME.
The private directory keeps full copies of the store, also after a failure: delete it when done.
"""
import datetime, hashlib, json, os, re, shutil, sqlite3, subprocess, sys
from pathlib import Path


def stop(why):
    sys.exit(f"DRILL FAILED: {why}")


def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def stamp(p):
    """Time and size of the store file and of its -wal, where the last writes are."""
    files = [p, Path(f"{p}-wal")]
    return [(f.stat().st_mtime_ns, f.stat().st_size) for f in files if f.exists()]


def text(v):
    return v.decode("utf-8", "replace") if isinstance(v, bytes) else v


def records(p, finished):
    """{(module, category, id): {field: value}}, last write wins; a deleted record is left out."""
    how = "mode=ro&immutable=1" if finished else "mode=ro"
    db = sqlite3.connect(f"{p.as_uri()}?{how}", uri=True)  # as_uri: a `#` in the path would open another file, writable
    last = {}
    rows = db.execute("select module, category, id, field, value, l, c, a from writes")
    for m, cat, i, f, v, *at in rows:
        fields = last.setdefault((text(m), text(cat), text(i)), {})
        if text(f) not in fields or fields[text(f)][0] < at:
            fields[text(f)] = (at, text(v))
    db.close()
    out = {}
    for k, d in last.items():
        gone = d.pop("", ([], None))[0]  # a delete is the write of the empty field
        kept = {f: v for f, (at, v) in d.items() if at > gone}
        if kept:
            out[k] = kept
    return out


def child_env(store, home):
    """The only environment a child gets: ours, its `ANVIL_*` replaced, the store named."""
    keep = {k: v for k, v in os.environ.items() if not k.startswith("ANVIL_")}
    own = {"HOME": str(home), "XDG_CONFIG_HOME": str(home), "ANVIL_CALENDAR_STORE": "file"}
    return keep | own | {"ANVIL_STORE": str(store)}


def progress(binary, store, home):
    """`agents.progress.list` on a copy: opens the store, decodes every work item, runs no git."""
    cmd = [str(binary), "agents", "progress", "list", "--store", str(store), "--json"]
    r = subprocess.run(cmd, env=child_env(store, home), cwd=home, capture_output=True, text=True, timeout=120)
    out = json.loads(r.stdout) if r.stdout else {}
    if not out.get("ok"):
        stop(f"the copy does not open: {r.stdout or r.stderr}")
    return [s for s in out["data"]["stories"] if s["source"] == "store"]


def check(binary, store, home, want, when):
    rows = progress(binary, store, home)
    got = records(store, finished=False)
    lost = [k for k in want if k not in got]
    if lost:
        stop(f"{when}: records lost {lost[:5]}")
    altered = [(*k, f) for k, d in want.items() for f, v in d.items() if got[k].get(f) != v]
    if altered:
        stop(f"{when}: fields altered {altered[:5]}")
    items = {k: v for k, v in want.items() if k[:2] == ("agents", "chantier")}
    if len(rows) != len(items):
        stop(f"{when}: {len(items)} work items, {len(rows)} rows")
    bad = [r["story"] for r in rows if r["unreadable"]]
    if bad:
        stop(f"{when}: unreadable {bad}")
    print(f"{when}: opens, {len(want)} records with the same fields, {len(rows)} work items, 0 unreadable")


def main():
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    source, binary, out = (Path(a).expanduser().absolute() for a in sys.argv[1:])
    if not re.search(r"\.\d{4}-\d{2}-\d{2}\.bak$", source.name) or source.is_symlink():
        stop("the source must be a dated backup <store>.<YYYY-MM-DD>.bak, never the store")
    live = source.with_name(re.sub(r"\.\d{4}-\d{2}-\d{2}\.bak$", "", source.name))
    if not binary.is_file():
        stop("no such binary")
    if out.resolve().is_relative_to(source.parent.resolve()):
        stop("the private directory must be outside the folder of the store")
    os.umask(0o077)
    out.mkdir(parents=True)  # a new directory only
    home = out / "home"
    home.mkdir()

    # 1. source, read-only
    before, live_before = sha(source), stamp(live)
    stale = any(t > source.stat().st_mtime_ns for t, _ in live_before)
    if stale:
        print("WARNING: the store changed after this backup: make a fresh one before the migration")
    pristine = out / "pristine.db"
    shutil.copy2(source, pristine)
    pristine.chmod(0o400)
    if sha(pristine) != before:
        stop("the copy differs from the backup")
    when = datetime.datetime.fromtimestamp(source.stat().st_mtime).isoformat(" ", "seconds")
    print(f"backup {source.name}, {when}, {source.stat().st_size} bytes, sha256 {before}")

    # 2. work items in flight
    want = records(pristine, finished=True)
    items = {k[2]: v for k, v in want.items() if k[:2] == ("agents", "chantier")}
    flying = sorted(i for i, v in items.items() if not v.get("end"))
    print(f"work items: {len(items)}, not ended: {len(flying)} {flying}")

    # 3. the new binary on a working copy
    def fresh(p):
        shutil.copyfile(pristine, p)
        p.chmod(0o600)

    work = out / "work.db"
    fresh(work)
    check(binary, work, home, want, "open")

    # 4. rehearse the restore: the old files go aside, sidecars included
    place = out / "live-like"
    aside = place / "aside"
    aside.mkdir(parents=True)
    store = place / "anvil.db"
    fresh(store)
    for side in ("-wal", "-shm"):
        Path(f"{store}{side}").write_bytes(b"stale")
    for p in [store, Path(f"{store}-wal"), Path(f"{store}-shm")]:
        p.rename(aside / p.name)
    fresh(store)
    check(binary, store, home, want, "restore")
    second = out / "second.bak"
    db = sqlite3.connect(store)
    db.execute("vacuum into ?", (str(second),))
    db.close()
    check(binary, second, home, want, "backup of the restored store")

    # 5. nothing moved
    if sha(source) != before:
        stop("the backup changed during the drill")
    if stamp(live) != live_before:
        stop("the live store changed during the drill: run it again when nothing writes")
    print("backup and live store unchanged")
    if stale:
        print("DRILL PASSED on a stale backup: not a go, the store changed since. Make a fresh one")
    elif flying:
        print("DRILL PASSED, but the cutover must wait: work items are in flight (never close them for it)")
    else:
        print("DRILL PASSED, no work item in flight")


main()
