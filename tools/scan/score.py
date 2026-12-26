"""Scores the app's own scanner on real, hand-labeled hive pictures: python score.py [-v] [size, such as 0.5] [jpeg quality]
Reads work/real/answers.json: name, file, the four corner middles, and for each slot [bee, gifted, level] or null where nobody can tell by eye.
Build the scanner first: cargo build --release -p bss-scan --examples"""
import sys, json, os, subprocess, tempfile, cv2, numpy as np
HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = HERE + '/../..'; REAL = os.environ.get('SCAN_WORK', HERE + '/work') + '/real'
verbose = '-v' in sys.argv; a = [x for x in sys.argv[1:] if x != '-v']; f = float(a[0]) if a else 1; q = int(a[1]) if len(a) > 1 else 0
hives = json.load(open(REAL + '/answers.json')); tmp = tempfile.mkdtemp(); ps = []
for e in hives:
    im = cv2.imread(f"{REAL}/{e['file']}")
    if f != 1: im = cv2.resize(im, None, fx=f, fy=f, interpolation=cv2.INTER_AREA)
    if q: im = cv2.imdecode(cv2.imencode('.jpg', im, [1, q])[1], 1)
    ps.append(f"{tmp}/{e['name']}.ppm"); open(ps[-1], 'wb').write(f'P6 {im.shape[1]} {im.shape[0]} 255\n'.encode() + im[..., ::-1].tobytes())
o = subprocess.run([ROOT + '/target/release/examples/scan', *ps], env={**os.environ, 'SCAN_DATA': ROOT + '/data'}, capture_output=True, text=True, check=True); T = np.zeros(6, int); flag = np.zeros(4, int)
for e, r in zip(hives, map(json.loads, o.stdout.splitlines())):
    c = np.array(e['corners']) * f; best = None
    for h in r['hives']:                                                                              # the labeled hive is the one whose corners fit best
        m = {s['slot']: np.array(s['at']) for s in h['slots']}; d = max(np.linalg.norm(m[k] - x) for k, x in zip(('A1', 'E1', 'A10', 'E10'), c)) / np.linalg.norm(c[1] - c[0]) * 4
        if best is None or d < best[0]: best = (d, h)
    if best is None or best[0] > .5: print(e['name'], 'NOT FOUND'); T[[1, 3, 5]] += [sum(bool(t[0]) for t in e['truth'].values()), sum(bool(t[0]) and t[1] is not None for t in e['truth'].values()), sum(bool(t[2]) for t in e['truth'].values())]; continue
    s = np.zeros(6, int); bad = []
    for x in best[1]['slots']:
        b, g, l = e['truth'][x['slot']]; ok = [True] * 3
        if b: ok[0] = x['bee'] == b; s[:2] += [ok[0], 1]
        if b and g is not None: ok[1] = x['gifted'] == g; s[2:4] += [ok[1], 1]
        if l: ok[2] = x['level'] == l; s[4:] += [ok[2], 1]
        if not (b or l): continue
        u = x['sure']; ask = u['bee'] < .8 or u['gifted'] < .75 or u['level'] < .7; w = not all(ok); flag += [w, w and ask, not w, not w and ask]     # the same limits as ui/src/scan.tsx
        if w: bad.append(f"{x['slot']}: {b}{'*' if g else ''} {l} read as {x['bee']}{'*' if x['gifted'] else ''} {x['level']}{'' if ask else ' (not flagged)'}")
    T += s; print(f"{e['name']}: bee {s[0]}/{s[1]}, gifted {s[2]}/{s[3]}, level {s[4]}/{s[5]}, {r['ms']} ms")
    if verbose and bad: print('   ' + '\n   '.join(bad))
print(f"ALL: bee {T[0]}/{T[1]}, gifted {T[2]}/{T[3]}, level {T[4]}/{T[5]}. Slots with a mistake: {flag[0]}, of these flagged {flag[1]}. Correct slots: {flag[2]}, of these flagged {flag[3]}")
