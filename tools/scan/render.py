"""Draws made-up Bee Swarm hives as a player would see them. Used only to train the photo scanner.

No screenshot goes into training. Face shapes are read from a local folder (see README.md), and the
hive layout, levels, camera, light and clutter are random, so real pictures stay a fair test.
Units: 1.0 is the distance between two hive columns. Rows are Q apart. Columns B and D sit half a row higher.
"""
import glob, json, os, random
import cv2, numpy as np
from PIL import Image, ImageDraw, ImageFont
Q, A, S = 0.933, 1 / 3, 80                      # row distance, half width of a slot's flat edge, drawing pixels per unit
HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.join(HERE, '..', '..')
WORK = os.environ.get('SCAN_WORK', os.path.join(HERE, 'work'))
BEES = json.load(open(os.path.join(ROOT, 'data', 'bees.json'))); IDS = [b['id'] for b in BEES]; EMPTY = len(IDS)
FLOOR = {'common': (205, 135, 70), 'rare': (222, 222, 228), 'epic': (240, 216, 34), 'legendary': (70, 246, 228), 'mythic': (196, 162, 252), 'event': (158, 238, 104)}
INK = {'colorless': (26, 23, 34), 'blue': (74, 160, 246), 'red': (238, 58, 42)}
NUM = [(255, 255, 255)] * 14 + [(228, 172, 60), (222, 48, 62), (72, 176, 84), (170, 226, 96), (84, 164, 236), (128, 108, 184), (134, 104, 60), (226, 226, 60), (150, 160, 130)]
OUTLINE = [(245, 245, 245), (226, 70, 60), (90, 160, 245), (96, 226, 120), (176, 140, 226), (240, 146, 86)]
F = '/System/Library/Fonts/Supplemental/'
FONTS = [(F + x, 0) for x in ['Trebuchet MS Bold.ttf', 'Trebuchet MS Bold Italic.ttf', 'Verdana Bold.ttf', 'Tahoma Bold.ttf', 'Arial Bold.ttf', 'Arial Bold Italic.ttf', 'Arial Rounded Bold.ttf', 'Comic Sans MS Bold.ttf', 'DIN Alternate Bold.ttf']] + [('/System/Library/Fonts/Avenir Next.ttc', i) for i in (0, 2, 8)] + [('/System/Library/Fonts/HelveticaNeue.ttc', 1)] + [(p, 0) for p in sorted(glob.glob(WORK + '/fonts/*.ttf')) for _ in range(3)]
R = random.Random(); U = R.uniform
def center(c, r): return c, r * Q + (0 if c % 2 else Q / 2)
def near(c, r): d = -1 if c % 2 else 0; return [(c, r - 1), (c, r + 1)] + [(x, r + d + i) for x in (c - 1, c + 1) for i in (0, 1)]
def hexagon(cx, cy, k=1.0): b = 1 - A; h = Q / 2; return np.array([(cx - b * k, cy), (cx - A * k, cy - h * k), (cx + A * k, cy - h * k), (cx + b * k, cy), (cx + A * k, cy + h * k), (cx - A * k, cy + h * k)])
D = round(.785 * S)
def _faces():
    """Each face as color and see-through amount, tinted the way the game tints it."""
    out = []
    for b in BEES:
        im = np.asarray(Image.open(f"{WORK}/faces/{b['id']}.png").convert('RGBA').resize((D, D), Image.LANCZOS)).astype(np.float32); rgb, a = im[..., :3], im[..., 3:] / 255
        col = np.ptp(rgb, axis=2, keepdims=True) > 60; dark = rgb.max(2, keepdims=True) < 110; ink = np.array(INK[b['color']], np.float32)
        if b['id'] in ('carpenter', 'looker'): c = rgb                                              # these two keep their white eyes
        else: c = np.where(col & (b['id'] == 'shy'), rgb * np.array([.95, .25, .25]), np.where(dark, rgb * .3, ink * np.clip(rgb.max(2, keepdims=True) / 255, .75, 1)))
        out.append((c, a))
    return out
FACES = _faces()
CLUTTER = [im for p in sorted(glob.glob(WORK + '/clutter/*')) if (im := cv2.imread(p, cv2.IMREAD_UNCHANGED)) is not None and im.ndim == 3 and im.shape[2] == 4]
CLUTTER = [cv2.resize(cv2.cvtColor(i, cv2.COLOR_BGRA2RGBA), (int(i.shape[1] * 110 / max(i.shape[:2])) or 1, int(i.shape[0] * 110 / max(i.shape[:2])) or 1), interpolation=cv2.INTER_AREA) for i in CLUTTER]
_text = {}
def number(n, f, sw):
    if (n, f, sw) not in _text:
        p, i = FONTS[f]; font = ImageFont.truetype(p, 30, index=i); im = Image.new('L', (90, 60)); ImageDraw.Draw(im).text((45, 30), str(n), 255, font, 'mm'); st = Image.new('L', (90, 60)); ImageDraw.Draw(st).text((45, 30), str(n), 255, font, 'mm', stroke_width=sw, stroke_fill=255)
        x0, y0, x1, y1 = im.getbbox(); k = .275 * S / (y1 - y0); q = lambda z: np.asarray(z.resize((round(90 * k), round(60 * k)), Image.LANCZOS)).astype(np.float32)[..., None] / 255; _text[n, f, sw] = q(im), q(st)
    return _text[n, f, sw]
def paste(img, rgb, a, x, y):
    """Blend a small picture centered on pixel x, y."""
    h, w = a.shape[:2]; x, y = int(round(x - w / 2)), int(round(y - h / 2)); X, Y = max(x, 0), max(y, 0); X1, Y1 = min(x + w, img.shape[1]), min(y + h, img.shape[0])
    if X1 <= X or Y1 <= Y: return
    s = np.s_[Y - y:Y1 - y, X - x:X1 - x]; al = a[s]; img[Y:Y1, X:X1] = img[Y:Y1, X:X1] * (1 - al) + (rgb[s] if isinstance(rgb, np.ndarray) and rgb.ndim == 3 else np.asarray(rgb, np.float32)) * al
def sticker(size, turn=20):
    im = R.choice(CLUTTER); k = size / max(im.shape[:2]); im = cv2.resize(im, (max(2, int(im.shape[1] * k)), max(2, int(im.shape[0] * k))), interpolation=cv2.INTER_AREA); h, w = im.shape[:2]; m = cv2.getRotationMatrix2D((w / 2, h / 2), U(-turn, turn), 1); im = cv2.warpAffine(im, m, (w, h)).astype(np.float32); return im[..., :3], im[..., 3:] / 255
def cells():
    """A random hive: up to 50 slots filled from the bottom up."""
    base = R.randint(1, 25); flat = R.random() < .5; gp = R.choice([.1, .35, .5, .7, .95]); rows = 10 if R.random() < .75 else R.randint(5, 9); part = R.sample(range(5), R.randint(1, 5)) if rows < 10 or R.random() < .1 else range(5); fav = R.sample(range(EMPTY), 4) if R.random() < .3 else None; out = []
    for r in range(10):
        for c in range(5):
            top = 10 - rows; on = r > top or (r == top and c in part); hole = on and R.random() < .03
            lv = max(1, min(25, base + R.randint(-1, 1))) if flat else (R.randint(1, 25) if R.random() < .6 else max(1, min(25, base + R.randint(-4, 4))))
            out.append(dict(c=c, r=r, on=on, bee=EMPTY if hole or not on else (R.choice(fav) if fav and R.random() < .6 else R.randrange(EMPTY)), gifted=R.random() < gp, level=lv))
    return out
def hive(cs, cam):
    """Draw the comb seen from straight ahead, with the depth shift this camera would see. Returns picture, mask and offset."""
    m = .9; W, H = int((4 + 2 * m) * S), int((9 * Q + Q / 2 + 2 * m) * S); px = lambda p: np.round((np.asarray(p) + m) * S * 16).astype(np.int32); P = lambda img, pts, col: cv2.fillPoly(img, [px(pts)], col, cv2.LINE_AA, 4)
    img = np.zeros((H, W, 3), np.float32); alpha = np.zeros((H, W, 1), np.float32); wood = np.array([U(195, 250), U(125, 185), U(10, 60)]) * U(.6, 1.05); deep = U(.1, .3); fr = U(.055, .1); ring = U(.055, .12); fs = 1 - fr * 2 / Q - U(0, .03); gold = np.array([255, U(232, 255), U(20, 90)]); font = R.randrange(len(FONTS)); lit = R.random() < .3; glow = []
    tx, ty = -.35 + U(-.05, .05), U(-.03, .05); front = U(0, .12); eq = R.choice([0, .1, .3]); ts = U(0, 60); ta = U(.7, 1); rad = R.choice([0, 0, .1, .2]); sun = U(.8, 1.0) if R.random() < .6 else U(1.0, 1.35); thick = R.choice([2, 3, 3, 4, 5]); inkc = np.array([U(.75, 1.12) for _ in range(3)]) * U(.8, 1.05); inkw = U(0, .12)
    for q in cs:
        if not q['on']: continue
        cx, cy = center(q['c'], q['r']); sx, sy = (cam[0] - cx) / cam[2], (cam[1] - cy) / cam[2]; ox, oy = cx + sx * deep, cy + sy * deep; P(alpha, hexagon(cx, cy, 1.0 + fr), 1.0)
        op = hexagon(cx, cy, 1 - fr * 2 / Q); P(img, op, tuple(wood * U(.35, .5))); w = [wood * k for k in (U(.35, .5), U(.4, .6), U(.6, .85), U(.6, .85))]
        P(img, [op[0], op[1], op[2], op[3], (ox, oy)], tuple(w[0])); P(img, [op[0], op[5], op[4], op[3], (ox, oy)], tuple(w[3]))
        x0, y0 = ((np.array([cx - .75, cy - .55]) + m) * S).astype(int); x1, y1 = ((np.array([cx + .75, cy + .55]) + m) * S).astype(int); x0 = max(x0, 0); y0 = max(y0, 0); win = np.s_[y0:y1, x0:x1]; sub = img[win].copy(); loc = lambda pts: np.round(((np.asarray(pts) + m) * S - [x0, y0]) * 16).astype(np.int32)
        light = U(.95, 1.05) * sun; e = q['bee'] == EMPTY; g = q['gifted'] and not e; rar = None if e else BEES[q['bee']]['rarity']; fc = wood * U(.35, 1.0) if e else np.minimum(np.array(FLOOR[rar]) * light, 255); q['rad'] = (not e) and R.random() < rad; wash = U(.25, .95); fc = fc * (1 - wash) + np.array([232, 255, 240]) * wash if q['rad'] else fc; fh = hexagon(ox, oy, fs); flat = rar == 'epic' and sun > 1.1 and not q['rad'] and R.random() < .6; fc = gold * U(.985, 1) if flat else fc
        cv2.fillPoly(sub, [loc(fh)], tuple(gold if g else fc), cv2.LINE_AA, 4)
        if g:
            cv2.fillPoly(sub, [loc(hexagon(ox, oy, fs - ring * 2 / Q))], tuple(fc), cv2.LINE_AA, 4)
            if R.random() < .3: cv2.polylines(sub, [loc(hexagon(ox, oy, fs - ring * 2 / Q))], True, (255, 255, 235), 1, cv2.LINE_AA, 4)
        if not e: c, a = FACES[q['bee']]; c = np.clip(c * inkc * (1 - inkw) + 255 * inkw, 0, 255); (c, a) = (c * (1 - wash * .7) + np.array([110, 238, 200]) * wash * .7, a * (1 - wash * U(.2, .75))) if q['rad'] else (c, a); paste(sub, c, a * U(.85, 1), (ox + m) * S - x0, (oy + m) * S - y0)
        if g and lit: glow.append((cx, cy))
        mask = np.zeros(sub.shape[:2], np.float32); cv2.fillPoly(mask, [loc(op)], 1.0, cv2.LINE_AA, 4); mask = mask[..., None]; img[win] = img[win] * (1 - mask) + sub * mask
    on = {(q['c'], q['r']): q for q in cs if q['on']}; edges = {}
    for k in on:
        h = np.round(hexagon(*center(*k)), 3)
        for i in range(6): e = tuple(sorted((tuple(h[i]), tuple(h[(i + 1) % 6])))); edges.setdefault(e, []).append(k)
    L = lambda e, col, t: cv2.line(img, *[tuple(int(v) for v in px(p)) for p in e], tuple(float(v) for v in col), max(1, round(t * S)), cv2.LINE_AA, 4)
    for e in edges: L(e, wood * .72, fr * 2.1)
    for e in edges: L(e, wood * U(.97, 1.03), fr * 1.5)
    if R.random() < .45:                                                                              # combo outlines
        for _ in range(R.randint(1, 5)):
            g = {R.choice(list(on))}
            for _ in range(R.randint(2, 5)):
                n = [k for k in {k for j in g for k in near(*j)} if k in on and k not in g]
                if n: g.add(R.choice(n))
            col = np.array(R.choice(OUTLINE)) * U(.8, 1); ed = [e for e, ks in edges.items() if len(set(ks) & g) == 1]
            if R.random() < .75:                                                                      # mostly inside the slots, on top of the gifted lining
                full = np.zeros((H, W), np.uint8); [cv2.fillPoly(full, [px(hexagon(*center(*k), 1.004))], 255, cv2.LINE_8, 4) for k in g]; d = cv2.distanceTransform(full, cv2.DIST_L2, 5) / S; a = U(.015, .08); w = U(.08, .14); t = w * U(.12, .26); bump = lambda lo, hi: np.clip(np.minimum(d - lo, hi - d) * S + .5, 0, 1)[..., None]
                tint = np.linspace(U(.8, 1.05), U(.8, 1.05), W)[None, :, None]; v = bump(a, a + w); img = img * (1 - v) + col * U(.25, .45) * v; v = bump(a + t, a + w - t); img = img * (1 - v) + np.minimum(col * tint, 255) * v; continue
            for e in ed: L(e, col * .3, fr * 2.4)
            for e in ed: L(e, col * .85, fr * 1.9)
            for e in ed: L(e, np.minimum(col * 1.15, 255), fr * .9)
    for q in cs:
        if not q['on'] or q['bee'] == EMPTY: continue
        cx, cy = center(q['c'], q['r']); sx, sy = (cam[0] - cx) / cam[2], (cam[1] - cy) / cam[2]
        if q.get('rad'): x, y = (cx + .3 + m) * S, (cy + U(-.05, .05) + m) * S; cv2.circle(img, (int(x), int(y)), int(.17 * S), (240, 130, 40), -1, cv2.LINE_AA); [cv2.ellipse(img, (int(x), int(y)), (int(.12 * S),) * 2, 30 + 120 * i, 0, 60, (255, 250, 240), -1, cv2.LINE_AA) for i in range(3)]
        if CLUTTER and R.random() < eq: c, a = sticker(U(.36, .64) * S, 10); paste(img, c * U(.85, 1), a, (cx + U(-.05, .3) + m) * S, (cy + U(.1, .36) + m) * S); q['equip'] = 1
        f, s = number(q['level'], font, thick); col = R.choice(NUM); x, y = (cx + tx - sx * front + m) * S, (cy + ty - sy * front + m) * S; paste(img, (ts,) * 3, s * ta, x, y); paste(img, col, f, x, y)
    if glow:
        g = np.zeros((H, W), np.float32)
        for x, y in glow: cv2.fillPoly(g, [px(hexagon(x, y, 1.1))], U(.4, 1), cv2.LINE_AA, 4)
        g = cv2.GaussianBlur(g, (0, 0), S * U(.12, .4))[..., None] * U(.15, .55); img = img + (np.array([255, 250, U(120, 220)]) - img * .35) * g; alpha = np.clip(alpha + g * .7, 0, 1)
    return np.clip(img, 0, 255), alpha, m
def camera(steep=1.0):
    far = U(6, 24); yaw, tilt = np.radians(R.gauss(0, 20) * steep), np.radians(R.gauss(0, 14) * steep); return np.array([2 + far * np.tan(np.clip(yaw, -.95, .95)), 4.4 + far * np.tan(np.clip(tilt, -.7, .7)), far])
def project(cam, pitch, size):
    """Homography from hive units to picture pixels for this camera, scaled so a column step is about `pitch` pixels."""
    t = np.array([2 + U(-.5, .5), 4.4 + U(-1, 1), 0]); f = t - cam; f /= np.linalg.norm(f); r = np.cross(np.array([0, 1, 0]), f); r /= np.linalg.norm(r); r = r if r[0] > 0 else -r; d = np.cross(f, r); d = d if d[1] > 0 else -d; a = np.radians(R.gauss(0, 2.5)); r, d = r * np.cos(a) + d * np.sin(a), d * np.cos(a) - r * np.sin(a)
    M = np.stack([r, d, f]); T = -M @ cam; H = np.stack([M[:, 0], M[:, 1], T], 1); pt = lambda x, y: (lambda v: v[:2] / v[2])(H @ np.array([x, y, 1.])); k = pitch / max(1e-6, np.linalg.norm(pt(3, 4.4) - pt(1, 4.4)) / 2); o = pt(2, 4.6) * k; return np.array([[k, 0, size[0] / 2 - o[0]], [0, k, size[1] / 2 - o[1]], [0, 0, 1]]) @ H
def finish(img, heavy=1.0):
    """Screen, phone and compression effects."""
    img = img.astype(np.float32); hsv = R.random()
    if hsv < .8: gray = img.mean(2, keepdims=True); img = gray + (img - gray) * U(.65, 1.25)
    img = img * np.array([U(.88, 1.1) for _ in range(3)]) * U(.6, 1.15) + U(-12, 30)
    if R.random() < .5: img = 255 * np.clip(img / 255, 0, 1) ** U(.7, 1.4)
    if R.random() < .3: h, w = img.shape[:2]; gx = np.linspace(U(-1, 1), U(-1, 1), w)[None, :, None]; gy = np.linspace(U(-1, 1), U(-1, 1), h)[:, None, None]; img = img * (1 + .25 * (gx + gy) / 2)
    if R.random() < .6 * heavy: img = cv2.GaussianBlur(img, (0, 0), U(.3, 1.1 * heavy + .2))
    if R.random() < .4: img = img + np.random.default_rng(R.randrange(1 << 30)).normal(0, U(1, 8), img.shape)
    img = np.clip(img, 0, 255).astype(np.uint8)
    if R.random() < .7: img = cv2.imdecode(cv2.imencode('.jpg', img, [1, R.randint(35, 95)])[1], 1)
    return img

PHOTOS = [i for p in sorted(glob.glob(WORK + '/backgrounds/*')) if (i := cv2.imread(p)) is not None]
def backdrop(w, h):
    if PHOTOS and R.random() < .55:
        i = R.choice(PHOTOS); k = max(w / i.shape[1], h / i.shape[0]) * U(1, 2); i = cv2.resize(i, None, fx=k, fy=k); y, x = R.randint(0, i.shape[0] - h), R.randint(0, i.shape[1] - w); return i[y:y + h, x:x + w, ::-1].astype(np.float32)
    a, b = [np.array([U(5, 250) for _ in range(3)]) for _ in range(2)]; g = np.linspace(0, 1, h)[:, None, None]; img = np.broadcast_to(a * (1 - g) + b * g, (h, w, 3)).astype(np.float32).copy()
    for _ in range(R.randint(0, 8)): c = tuple(U(5, 250) for _ in range(3)); cv2.fillPoly(img, [np.array([(R.randint(-50, w + 50), R.randint(-50, h + 50)) for _ in range(R.randint(3, 6))])], c, cv2.LINE_AA)
    return img
_pool = []
def scene(pitch, size, steep=1.0):
    """One finished picture with a hive in it. Returns picture, homography, slots and the slots of a neighboring hive."""
    w, h = size; cs = cells(); cam = camera(steep); img, al, m = hive(cs, cam); H = project(cam, pitch, size); T = np.array([[1 / S, 0, -m], [0, 1 / S, -m], [0, 0, 1.]]); out = backdrop(w, h); more = []; big = np.array([U(5, 255) for _ in range(3)])
    P = lambda pts: np.round(cv2.perspectiveTransform(np.array([pts], np.float64), H)[0] * 16).astype(np.int32); safe = lambda pts: (H[2, 0] * np.array(pts)[:, 0] + H[2, 1] * np.array(pts)[:, 1] + H[2, 2]).min() > .05 * H[2, 2]
    if R.random() < .85:
        bump = U(0, .25); n = 14; e = [(-1.6 - bump * (i % 2), -2.8 + 13 * i / n) for i in range(n + 1)]; board = [(x, y) for x, y in e][::-1] + [(4 - x, y) for x, y in e]
        if safe(board): cv2.fillPoly(out, [P(board)], tuple(big), cv2.LINE_AA, 4)
        for _ in range(R.randint(0, 22)):
            x, y = (R.choice([U(-1.7, -.9), U(4.9, 5.7)]), U(-2.5, 10)) if R.random() < .8 else (U(-1, 5), U(-2.6, -1))
            if CLUTTER and safe([(x, y)]): q = P([(x, y)])[0] / 16; c, a = sticker(U(.5, 1.1) * pitch); paste(out, c, a, *q)
    top = min(center(q['c'], q['r'])[1] for q in cs if q['on'])
    if R.random() < .6 and safe([(2, top - 1.2)]):
        q = P([(2, top - U(1.0, 1.6))])[0] / 16; n = ''.join(R.choice('abcdefghkmnoprstuwxyzABCDEKLMRST0123456789_') for _ in range(R.randint(4, 14))); k = pitch / 32 * U(.7, 1.3); (tw, _), _ = cv2.getTextSize(n, 0, k, 2); out = np.clip(out, 0, 255).astype(np.uint8); cv2.putText(out, n, (int(q[0] - tw / 2), int(q[1])), 0, k, (250, 226, 90), max(1, int(2 * k)), cv2.LINE_AA); out = out.astype(np.float32)
    warp = lambda i, M: cv2.warpPerspective(i, M, (w, h), flags=cv2.INTER_AREA if pitch < S else cv2.INTER_LINEAR); k = min(1.0, max(.25, pitch * 1.3 / S)); mini = lambda i: i if k == 1 else cv2.resize(i, None, fx=k, fy=k, interpolation=cv2.INTER_AREA)
    def put(i, a, off):
        i, a = mini(i), mini(a); Z = np.array([[1 / (S * k), 0, off[0] - m], [0, 1 / (S * k), off[1] - m], [0, 0, 1.]]); b = warp(a, H @ Z); b = b[..., None] if b.ndim == 2 else b; out[:] = out * (1 - b) + warp(i, H @ Z) * b
    if _pool and R.random() < .35:
        o = R.choice(_pool); off = (R.choice([-1, 1]) * U(6.2, 8.5), U(-.3, .3))
        if safe([(off[0] - 1, -1), (off[0] + 5, -1), (off[0] - 1, 10), (off[0] + 5, 10)]): put(o[0], o[1], off); more = [dict(q, off=off) for q in o[2]]
    put(img, al, (0, 0)); _pool.append((img, al, cs)); del _pool[:-6]
    if R.random() < .25:                                                                              # menus, bees and players in front
        for _ in range(R.randint(1, 5)):
            if CLUTTER and R.random() < .6: c, a = sticker(U(.6, 2.2) * pitch, 180); paste(out, c, a, U(0, w), U(0, h))
            else: x, y, a = R.randint(0, w), R.randint(0, h), U(.5, 1); b = out.copy(); cv2.rectangle(b, (x, y), (x + R.randint(20, 200), y + R.randint(10, 40)), tuple(U(0, 255) for _ in range(3)), -1); out = out * (1 - a) + b * a
    return finish(out, min(1, pitch / 40)), H, cs, more
