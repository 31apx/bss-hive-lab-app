"""Makes training sets: python make.py slots|grid <files> <hives per file> <first seed>. Uses 6 processes.
python make.py sample <seed> <folder> draws one hive as hive.ppm with its answers in hive.json, for the app's tests."""
import sys, os, json, numpy as np, cv2
from multiprocessing import Pool
import render as r
W, H = 72, 60
def crop_map(c, i, j=1.0):
    """Maps crop pixels to hive units. A crop is 1.5 by 1.25 units around a slot, nudged a little because real grids are never perfect."""
    cx, cy = r.center(c, i); g = r.R.gauss; k = np.exp(g(0, .035) * j); a = g(0, .025) * j; cx += g(0, .035) * j; cy += g(0, .035) * j; sx, sy = 1.5 / W * k, 1.25 / H * k * np.exp(g(0, .02) * j)
    return np.array([[sx, a * sy, cx - sx * W / 2 - a * sy * H / 2], [-a * sx, sy, cy - sy * H / 2 + a * sx * W / 2], [0, 0, 1]])
def cut(img, Hm, A):
    """Sample one slot like the app does: shrink the picture first if the slot is bigger than the crop."""
    M = Hm @ A; q = lambda x, y: (lambda v: v[:2] / v[2])(M @ np.array([x, y, 1.])); step = max(np.linalg.norm(q(W / 2 + 1, H / 2) - q(W / 2, H / 2)), np.linalg.norm(q(W / 2, H / 2 + 1) - q(W / 2, H / 2))); lv = 0
    while step > 1.5: step /= 2; lv += 1
    f = 2 ** lv; return cv2.warpPerspective(img[lv], np.linalg.inv(np.array([[1 / f, 0, .5 / f - .5], [0, 1 / f, .5 / f - .5], [0, 0, 1]]) @ M), (W, H), flags=cv2.INTER_LINEAR, borderMode=cv2.BORDER_REPLICATE)
def pyramid(i):
    o = [i]
    while min(o[-1].shape[:2]) > 60: o.append(cv2.resize(o[-1], (o[-1].shape[1] // 2, o[-1].shape[0] // 2), interpolation=cv2.INTER_AREA))
    return o
def slots(n):
    X, Y = [], []
    for _ in range(n):
        p = np.exp(r.U(np.log(22), np.log(95))); img, Hm, cs, _ = r.scene(p, (int(p * 6.5), int(p * 11.5))); py = pyramid(img)
        for q in cs: X.append(cut(py, Hm, crop_map(q['c'], q['r']))); Y.append((47 if not q['on'] else q['bee'], q['gifted'] and q['bee'] < 46, q['level'] if q['bee'] < 46 else 0, (q['c'] << 4) | q['r']))
    return np.array(X, np.uint8), np.array(Y, np.uint8)
N = 352
def grid(n):
    X, Y = [], []
    for _ in range(n):
        p = np.exp(r.U(np.log(13), np.log(36))); img, Hm, cs, more = r.scene(p, (N, N), 1.15); t = np.zeros((N // 4, N // 4, 5), np.float32); mid = Hm[2] @ np.array([2, 4.4, 1])
        for q in cs + more:
            if not q['on']: continue
            o = q.get('off', (0, 0)); x, y = r.center(q['c'], q['r']); pt = lambda a, b: (lambda v: v[:2] / v[2])(Hm @ np.array([x + o[0] + a, y + o[1] + b, 1.])); c = pt(0, 0)
            if not (-8 < c[0] < N + 8 and -8 < c[1] < N + 8): continue
            v = pt(0, r.Q / 2) - pt(0, -r.Q / 2); u = pt(.5, 0) - pt(-.5, 0); s = max(.7, .13 * np.linalg.norm(u) / 4); gx, gy = (c + .5) / 4 - .5; x0, x1, y0, y1 = int(max(0, gx - 4 * s)), int(min(N // 4, gx + 4 * s + 2)), int(max(0, gy - 4 * s)), int(min(N // 4, gy + 4 * s + 2))
            if x1 <= x0 or y1 <= y0: continue
            yy, xx = np.mgrid[y0:y1, x0:x1]; g = np.exp(-((xx - gx) ** 2 + (yy - gy) ** 2) / (2 * s * s)); w = t[y0:y1, x0:x1]; b = g > w[..., 0]; w[b] = np.concatenate([g[b][:, None], np.broadcast_to(np.r_[u, v] / 32, (b.sum(), 4))], 1)
        X.append(img); Y.append(t)
    return np.array(X, np.uint8), np.array(Y, np.float16)
def job(a):
    kind, seed, n = a; cv2.setNumThreads(1); r.R.seed(seed); np.savez(f"{r.WORK}/{kind}_{seed}.npz", **dict(zip('XY', (slots if kind == 'slots' else grid)(n)))); return seed
def sample(seed, out):
    r.R.seed(seed); w, h = 420, 620; img, Hm, cs, _ = r.scene(56, (w, h), .8); at = lambda c, i: (lambda v: (v[:2] / v[2]).round(1).tolist())(Hm @ np.array([*r.center(c, i), 1.]))
    open(f'{out}/hive.ppm', 'wb').write(f'P6 {w} {h} 255\n'.encode() + img.tobytes()); json.dump({'corners': [at(0, 0), at(4, 0), at(0, 9), at(4, 9)], 'slots': [['ABCDE'[q['c']] + str(q['r'] + 1), r.IDS[q['bee']] if q['bee'] < 46 else None, bool(q['gifted'] and q['bee'] < 46), int(q['level']) if q['bee'] < 46 else 1] for q in cs if q['on']]}, open(f'{out}/hive.json', 'w'))
if __name__ == '__main__' and sys.argv[1] == 'sample': sample(int(sys.argv[2]), sys.argv[3])
elif __name__ == '__main__':
    kind, files, n, first = sys.argv[1], *map(int, sys.argv[2:5])
    with Pool(6) as p:
        for s in p.imap_unordered(job, [(kind, first + i, n) for i in range(files)]): print(s, end=' ', flush=True)
