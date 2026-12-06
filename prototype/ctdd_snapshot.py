#!/usr/bin/env python3
"""Throwaway: snapshot openarbitre's real C-TDD state into ui/src/progress.json. Usage: prototype/ctdd_snapshot.py <main checkout>"""
import json, re, subprocess, sys
from pathlib import Path

repo = Path(sys.argv[1] if len(sys.argv) > 1 else '/Users/quentin-pro/Perso/openarbitre')
git = lambda *a: subprocess.run(['git', '-C', str(repo), *a], capture_output=True, text=True).stdout
STEPS = ['1_story', '2_specs', '3_archi', '4_plan', '5_da', '6_skeleton', '7_implementation', '8_review']
PLANNED = {'ST-42': 'Shared memory: TBox, contradictions, freshness', 'ST-39': 'End of chantier: imposed C-TDD cycle and cleanup',
           'ST-38b': 'Sessions: resume, a model per role, sandbox, pushed reply', 'ST-43': 'See usage limits coming'}

TITLES = {'ST-01': 'Pure merge: HLC, writes, discarded versions'}  # the only story written in French
ZONE = {'ST-45': 'Std', 'ST-42': 'Full', 'ST-38b': 'Full', 'ST-39': 'Std', 'ST-43': 'Std'}  # ddd_zone: core=Full, supporting=Std, generic=Gen
prs = {}
for p in json.loads(subprocess.run(['gh', 'pr', 'list', '--state', 'all', '--limit', '100', '--json', 'number,state,headRefName,mergedAt'], cwd=repo, capture_output=True, text=True).stdout or '[]'):
    m = re.match(r'(st-[0-9a-z]+)/(story|code|store|fondations|cloture|pr2|follow-up)$', p['headRefName'])
    if m: prs.setdefault(m[1].upper().replace('ST-A1', 'ST-A1'), p)

def status(v):
    s = (v.get('status', '') if isinstance(v, dict) else str(v)).lower()
    return 'done' if s.startswith(('done', 'passe')) else 'skipped' if s.startswith('skipped') else 'progress' if 'progress' in s else 'todo'

TASK_RE = r'^#+ *(T-\d+[a-z]?) *[:—–-] *(.*)$'
def plan_tasks(sid, text, pr):
    when = (pr or {}).get('mergedAt', '')[:10]
    merged = bool(pr and pr['state'] == 'MERGED')
    return [{'id': t, 'title': re.sub(r'\*\*.*?\*\*', '', n).replace('`', '').strip(), 'state': 'done' if merged else 'todo',
             'pr': pr and pr['number'], 'session': f'{sid} build', 'updated': when or 'not started'} for t, n in re.findall(TASK_RE, text, re.M)]

def story(sid, state, tasks=()):
    ph = state.get('phases', {})
    steps = [status(ph.get(k) or ph.get(k.split('_')[0] + '_impl', {})) for k in STEPS]
    pr = prs.get(sid.upper())
    cur = str(state.get('current_phase', ''))
    wait = None
    if 'awaiting_human_acceptance' in cur: wait = 'Acceptance test by you'
    elif pr and pr['state'] == 'OPEN': wait = f"Merge PR #{pr['number']}"
    if pr and pr['state'] == 'MERGED' and not wait: steps = ['skipped' if x == 'skipped' else 'done' for x in steps]  # a merged PR closes the cycle
    if wait: steps[7] = 'waiting'
    asked = sum(len(v.get('questions_for_quentin', [])) for v in ph.values() if isinstance(v, dict))
    title = TITLES.get(sid) or state.get('feature', sid).split('—', 1)[-1].split(': ', 1)[-1].strip() if sid == 'ST-37b' else TITLES.get(sid) or state.get('feature', sid).split('—', 1)[-1].strip()
    title = title[0].upper() + title[1:]
    z = str(state.get('ddd_zone', '')).lower()
    zone = ZONE.get(sid) or ('Full' if z.startswith('core') else 'Gen' if z.startswith('generic') else 'Std')
    return {'id': sid, 'title': title, 'zone': zone, 'steps': steps, 'wait': wait, 'questions': asked,
            'pr': pr and {'n': pr['number'], 'state': pr['state'].lower()}, 'tasks': list(tasks)}

out = []
for d in sorted((repo / '.ctdd/stories').iterdir()):
    f = d / 'state.json'
    st = json.loads(f.read_text()) if f.exists() else {'feature': (d / '01_story.md').read_text().splitlines()[0].lstrip('# '), 'phases': {k: {'status': 'done'} for k in STEPS}}
    plan = d / '04_plan.md'
    out.append(story(d.name, st, plan_tasks(d.name, plan.read_text(), prs.get(d.name.upper())) if plan.exists() else ()))

# ST-41 lives on its open branch; tasks from its plan, done ones from the branch commits
st41 = json.loads(git('show', 'origin/st-41/story:.ctdd/stories/ST-41/state.json'))
plan41 = git('show', 'origin/st-41/story:.ctdd/stories/ST-41/04_plan.md')
log41 = git('log', '--format=%s', 'main..origin/st-41/story')
done = set(re.findall(r'T-\d', ' '.join(re.findall(r'\((T-[^)]*)\)', log41)).replace('..', ' ')))
for a, b in re.findall(r'T-(\d)\.\.T-(\d)', log41): done |= {f'T-{i}' for i in range(int(a), int(b) + 1)}
tasks = [{**t, 'state': 'done' if t['id'] in done or t['state'] == 'done' else 'todo'} for t in plan_tasks('ST-41', plan41, prs.get('ST-41'))]
s41 = story('ST-41', st41, tasks)
if all(t['state'] == 'done' for t in tasks): s41['steps'][6] = 'done'
out = [x for x in out if x['id'] != 'ST-41'] + [s41]  # the branch carries the task detail

st45 = json.loads(git('show', 'st-45/story:.ctdd/stories/ST-45/state.json'))
s45 = story('ST-45', st45); s45['steps'][1] = 'progress'; s45['note'] = 'Throwaway prototype iterations before the specs'
out.append(s45)
out += [{'id': k, 'title': v, 'zone': ZONE[k], 'steps': ['todo'] * 8, 'wait': None, 'questions': 0, 'pr': None, 'tasks': []} for k, v in PLANNED.items()]

dst = Path(__file__).parent / 'ui/src/progress.json'
dst.write_text(json.dumps(out, indent=1, ensure_ascii=False))
print(f'{len(out)} stories -> {dst}')
