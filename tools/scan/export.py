"""Writes the trained networks into data/scan as small 16-bit files the app can read: python export.py"""
import json, os, numpy as np, torch, torch.nn as nn, train
OUT = os.environ.get('SCAN_OUT', os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'data', 'scan')); os.makedirs(OUT, exist_ok=True)
def fold(b): c, n = b[0], b[1]; k = n.weight / torch.sqrt(n.running_var + n.eps); return [c.weight * k[:, None, None, None], n.bias - n.running_mean * k]
def blocks(m): return [b for b in m if isinstance(b, nn.Sequential)]
def save(name, tag, ts): open(f'{OUT}/{name}.bin', 'wb').write(tag + b''.join(t.detach().cpu().numpy().astype('<f2').tobytes() for t in ts)); print(name, os.path.getsize(f'{OUT}/{name}.bin'))
s = train.Slots(); s.load_state_dict(torch.load(f'{train.W}/slots.pt', map_location='cpu')); save('slots', b'BSSSLOT1', [t for b in blocks(s.f) for t in fold(b)] + [s.a.weight, s.a.bias, s.o.weight, s.o.bias])
g = train.Grid(); g.load_state_dict(torch.load(f'{train.W}/grid.pt', map_location='cpu')); save('grid', b'BSSGRID1', [t for b in [*blocks(g.a), *blocks(g.b), *blocks(g.c), g.u, g.v, g.w, g.x] for t in fold(b)] + [g.o.weight, g.o.bias])
json.dump([b['id'] for b in json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'data', 'bees.json')))], open(f'{OUT}/bees.json', 'w'))
