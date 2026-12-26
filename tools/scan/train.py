"""Trains the two small networks: python train.py slots|grid <minutes>. Continues from the last checkpoint if there is one."""
import sys, glob, time, os, numpy as np, torch, torch.nn as nn, torch.nn.functional as F
W = os.environ.get('SCAN_WORK', os.path.join(os.path.dirname(os.path.abspath(__file__)), 'work')); dev = 'mps' if torch.backends.mps.is_available() else 'cpu'
def cbr(a, b, s=1, g=1, k=3): return nn.Sequential(nn.Conv2d(a, b, k, s, k // 2, groups=g, bias=False), nn.BatchNorm2d(b), nn.ReLU(True))
class Slots(nn.Module):
    """One slot picture (72x60) to bee kind (46 bees, empty slot, no slot), gifted or not, and level 1-25."""
    def __init__(s):
        super().__init__(); s.f = nn.Sequential(cbr(3, 24, 2), cbr(24, 32), cbr(32, 48, 2), cbr(48, 64), cbr(64, 80, 2), cbr(80, 96), cbr(96, 24, 1, 1, 1)); s.a = nn.Linear(24 * 8 * 9, 160); s.o = nn.Linear(160, 48 + 1 + 26)
    def forward(s, x): x = F.relu(s.a(F.dropout(s.f(x).flatten(1), .15, s.training))); return s.o(F.dropout(x, .2, s.training))
class Grid(nn.Module):
    """A picture to a map (one quarter size) of slot centers and the steps to the next slot."""
    def __init__(s):
        super().__init__(); s.a = nn.Sequential(cbr(3, 16, 2), cbr(16, 24, 2), cbr(24, 24)); s.b = nn.Sequential(cbr(24, 40, 2), cbr(40, 40)); s.c = nn.Sequential(cbr(40, 64, 2), cbr(64, 64), cbr(64, 64)); s.u = cbr(64, 40, 1, 1, 1); s.v = cbr(40, 40); s.w = cbr(40, 24, 1, 1, 1); s.x = cbr(24, 24); s.o = nn.Conv2d(24, 5, 1)
    def forward(s, x): a = s.a(x); b = s.b(a); c = s.c(b); up = lambda t: F.interpolate(t, scale_factor=2, mode='nearest'); b = s.v(s.u(up(c)) + b); return s.o(s.x(s.w(up(b)) + a))
def load(kind, files): d = [np.load(f) for f in files]; return np.concatenate([x['X'] for x in d]), np.concatenate([x['Y'] for x in d])
def norm(x): return x.permute(0, 3, 1, 2).float() / 127.5 - 1
def score_slots(n, X, Y):
    n.eval(); o = []
    with torch.no_grad():
        for i in range(0, len(X), 1024): o.append(n(norm(torch.from_numpy(X[i:i + 1024]).to(dev))).cpu())
    o = torch.cat(o); Y = torch.from_numpy(Y); b = Y[:, 0] < 46; return ((o[:, :48].argmax(1) == Y[:, 0]).float().mean().item(), ((o[:, 48] > 0) == (Y[:, 1] > 0))[b].float().mean().item(), (o[:, 49:].argmax(1) == Y[:, 2])[b].float().mean().item())
if __name__ == '__main__':
    kind, minutes = sys.argv[1], float(sys.argv[2]); fs = sorted(glob.glob(f'{W}/{kind}_*.npz')); hold = max(1, len(fs) // 24); X, Y = load(kind, fs[hold:]); Xv, Yv = load(kind, fs[:hold]); net = (Slots if kind == 'slots' else Grid)().to(dev); ck = f'{W}/{kind}.pt'; lr0 = 3e-3
    if os.path.exists(ck): net.load_state_dict(torch.load(ck)); lr0 = 1.5e-3
    print(len(X), len(Xv), sum(p.numel() for p in net.parameters())); opt = torch.optim.AdamW(net.parameters(), lr0, weight_decay=2e-2); B = 512 if kind == 'slots' else 16; rng = np.random.default_rng(int(time.time())); t0 = time.time(); tot = minutes * 60; step = 0; run = 0
    while (el := time.time() - t0) < tot:
        for g in opt.param_groups: g['lr'] = lr0 * min(1, step / 200 + .05) * .5 * (1 + np.cos(np.pi * el / tot))
        i = np.sort(rng.integers(0, len(X), B)); x = norm(torch.from_numpy(X[i]).to(dev)); y = torch.from_numpy(Y[i]).to(dev); net.train()
        if kind == 'slots':
            y = y.long(); x = x * (1 + .15 * torch.randn(B, 3, 1, 1, device=dev)) + .12 * torch.randn(B, 1, 1, 1, device=dev); o = net(x); b = (y[:, 0] < 46).float(); loss = F.cross_entropy(o[:, :48], y[:, 0], label_smoothing=.03) + .5 * (F.binary_cross_entropy_with_logits(o[:, 48], y[:, 1].float(), reduction='none') * b).mean() + (F.cross_entropy(o[:, 49:], y[:, 2], reduction='none') * b).mean()
        else:
            y = y.float().permute(0, 3, 1, 2); x = x * (1 + .15 * torch.randn(B, 3, 1, 1, device=dev)); o = net(x); h = y[:, :1]; p = torch.sigmoid(o[:, :1]).clamp(1e-5, 1 - 1e-5); pos = (h > .9).float(); f = -(pos * (1 - p) ** 2 * p.log() + (1 - pos) * (1 - h) ** 4 * p ** 2 * (1 - p).log()); m = (h > .3).float(); loss = f.sum() / pos.sum().clamp(1) + 4 * (F.smooth_l1_loss(o[:, 1:], y[:, 1:], reduction='none', beta=.1) * m).sum() / m.sum().clamp(1)
        opt.zero_grad(); loss.backward(); torch.nn.utils.clip_grad_norm_(net.parameters(), 2.0); opt.step(); step += 1; run = .98 * run + .02 * loss.item() if step % 10 == 0 or step < 2 else run
        if step % 500 == 0: print(f'{el:.0f}s step {step} loss {loss.item():.3f}', score_slots(net, Xv[:6000], Yv[:6000]) if kind == 'slots' else '', flush=True)
    torch.save(net.state_dict(), ck); print('saved', step, score_slots(net, Xv, Yv) if kind == 'slots' else loss.item())
