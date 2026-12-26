#!/usr/bin/env python3
"""Collects the files that go into the public app: packaging/stage.py <out folder>
Only files on the list below are copied. Personal files (your hive, account, logs, calibration, results, searches) are never on it, and the end check stops the build if personal text is found."""
import glob, json, os, re, shutil, subprocess, sys
R = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'); out = os.path.abspath(sys.argv[1]); D = os.path.join(R, 'data')
FILES = 'abilities amulets beequips bees buffs combos costs fields gear leveling mechanics mutations nectar patterns reader sources starter ways'.split()
# notes that talk about the author's own account, in words that fit everyone
REWRITE = {
 'mechanics': {'scale.capacity': 'Covers other amulets, guards and badges you have not told the app. Fitted when you calibrate; the same for every hive.', 'token.miss': 'Lag, macro drift, tokens landing where you never walk. Fitted when your logs include buff uptimes.', 'balloon.divert': "1 = instead of the bag, 0 = in both. One player's logs fit 1."},
 'sources': {'Your own account': "One player's macro logs, Dec 2026 (summaries only, not included)", "Your macro's path": 'Fuzzy Macro walking patterns (BSD 3-Clause license, Fuzzy Team)'}}
shutil.rmtree(out, ignore_errors=True)
for d in ('data/layouts', 'data/profiles', 'data/results', 'ui'): os.makedirs(os.path.join(out, d))
for n in FILES:
    v = json.load(open(f'{D}/{n}.json'))
    if n == 'mechanics':
        ids = {m['id']: m for m in v}
        for k, t in REWRITE[n].items(): ids[k]['note'] = t
        for m in v: m['note'] = m['note'].replace('Fitted to your macro logs', 'Fitted when you calibrate').replace('Fitted to your logs', 'Fitted when you calibrate')
    if n == 'sources':
        for k, t in REWRITE[n].items():
            hit = [s for s in v.values() if s['label'].startswith(k) or s['label'] == t]; assert len(hit) == 1, (k, hit); hit[0]['label'] = t
    json.dump(v, open(f'{out}/data/{n}.json', 'w'), ensure_ascii=False, separators=(',', ':'))
# one published hive as an example to compare with: bees only
l = json.load(open(f'{D}/layouts/rexta-budget.json')); l.update(name='RextaV2 budget blue hive (Dec 25, 2026)', note='Bees read from the published video, shown plain and at level 15.', kind='published')
for s in l['slots']: s.update(gifted=False, level=15, mutation=None, beequip=None)
json.dump(l, open(f'{out}/data/layouts/rexta-budget.json', 'w'))
# the picture scanner: two trained networks and the bee names they answer with. No pictures are inside
os.makedirs(f'{out}/data/scan'); names = json.load(open(f'{D}/scan/bees.json')); assert set(names) == {b['id'] for b in json.load(open(f'{D}/bees.json'))}, 'the bee list changed: train the scanner again (tools/scan/README.md)'
for n in ('bees.json', 'grid.bin', 'slots.bin'): shutil.copy(f'{D}/scan/{n}', f'{out}/data/scan')
shutil.copytree(f'{R}/ui/dist', f'{out}/ui/dist'); shutil.copy(f'{R}/packaging/README.txt', out)
# licences of everything that is inside
t = ['BSS Hive Lab contains parts made by others. Their licences follow.\n']
def add(name, text): t.append('=' * 78 + f'\n{name}\n' + '=' * 78 + '\n' + text.strip() + '\n')
add('Walking patterns derived from Fuzzy Macro', open(f'{R}/packaging/fuzzy-macro-LICENSE.txt').read())
for p in ('react', 'react-dom', 'scheduler'): add(p, open(f'{R}/ui/node_modules/{p}/LICENSE').read())
meta = json.loads(subprocess.run(['cargo', 'metadata', '--format-version', '1', '--manifest-path', f'{R}/Cargo.toml'], capture_output=True, text=True, check=True).stdout)
for p in sorted(meta['packages'], key=lambda p: p['name']):
    if not p['source']: continue
    f = sorted(glob.glob(os.path.dirname(p['manifest_path']) + '/LICEN*')); f = [x for x in f if 'MIT' in x] or f; add(f"{p['name']} {p['version']} ({p['license']})", open(f[0]).read() if f else f"Licence: {p['license']}")
open(f'{out}/LICENSES.txt', 'w').write('\n'.join(t))
# nothing personal may be left
home = os.path.basename(os.path.expanduser('~')); X = os.path.join(R, 'packaging/personal.txt') # more patterns, kept out of the public code
BAD = [home, re.escape(os.path.expanduser('~')), r'[Yy]our (?:screenshot|macro logs)', r'"me\.json"', re.escape(home[:5])] + (open(X).read().split('\n') if os.path.exists(X) else []); BAD = [b for b in BAD if b]
for d, _, fs in os.walk(out):
    for f in fs:
        s = open(os.path.join(d, f), 'rb').read().decode('utf8', 'ignore')
        for b in BAD:
            m = re.search(b, s, re.I if home[:5] in b else 0)
            if m: sys.exit(f'STOP: personal text in {os.path.join(d, f)}: ...{s[max(0, m.start() - 60):m.end() + 40]!r}')
print('staged', sum(len(f) for _, _, f in os.walk(out)), 'files,', sum(os.path.getsize(os.path.join(d, f)) for d, _, fs in os.walk(out) for f in fs) // 1024, 'KB')
