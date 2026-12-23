"""The least move of the partner that makes the pair tangent, derived apart from Form A.
A move is a shift (metres) and a turn (radians, levered at the core radius R): cost^2 = shift^2 + (R*turn)^2.
The torus's tube touches at x = p(phi) - L*nu, nu a unit vector square to p'(phi) (angle psi about p').
 line:   the line must pass through x with its direction square to nu:  residual [x - o - d((x-o).d),  R*(d.nu)]
 circle: some circle point f(theta) must reach x with its tangent square to nu: [x - f(theta), R*(tau(theta).nu)]
 cone:   some generator must reach x with the cone's normal along nu: [x - apex - g((x-apex).g), R*(nu x N(theta))]
Least over phi, psi (theta), both levels: by Levenberg-Marquardt from a grid, in f64 (so for eps >= 1e-9)."""
import numpy as np, math, sys, pickle, random
def frame(p):
    a = np.array(p.a); a /= np.linalg.norm(a); u = np.array(p.u); u -= a * (u @ a); u /= np.linalg.norm(u)
    d = np.array(p.d); d /= np.linalg.norm(d); return a, u, np.cross(a, u), d
def perp(d):
    e = np.eye(3)[np.argmin(abs(d))]; x = np.cross(d, e); x /= np.linalg.norm(x); return x, np.cross(d, x)
def make(p, L):
    a, u, v, d = frame(p); R = p.R; e = np.array(p.c) - np.array(p.o); X, Y = perp(d)
    def base(phi, psi):
        rad = math.cos(phi) * u + math.sin(phi) * v; tan = -math.sin(phi) * u + math.cos(phi) * v
        nu = math.cos(psi) * rad + math.sin(psi) * a          # unit, square to p'
        return e + R * rad - L * nu, nu                       # x relative to the partner's anchor
    if p.kind == 'LINE':
        def res(q):
            x, nu = base(q[0], q[1]); return np.append(x - d * (x @ d), R * (d @ nu))
        def start(phi, psi): return [(phi, psi)]
    elif p.kind == 'CIRCLE':
        def res(q):
            x, nu = base(q[0], q[1]); r = math.cos(q[2]) * X + math.sin(q[2]) * Y; tau = -math.sin(q[2]) * X + math.cos(q[2]) * Y
            return np.append(x - p.r2 * r, R * (tau @ nu))
        def start(phi, psi):
            x, _ = base(phi, psi); th = math.atan2(x @ Y, x @ X); return [(phi, psi, th), (phi, psi, th + math.pi)]
    else:
        cs, sn = p.cs, p.sn
        def res(q):
            x, nu = base(q[0], q[1]); r = math.cos(q[2]) * X + math.sin(q[2]) * Y
            g = sn * r + cs * d; N = cs * r - sn * d
            return np.concatenate([x - g * (x @ g), R * np.cross(nu, N)])
        def start(phi, psi):
            x, _ = base(phi, psi); th = math.atan2(x @ Y, x @ X); return [(phi, psi, th), (phi, psi, th + math.pi)]
    return res, start
def lm(res, q, it=400):
    q = np.array(q, float); r = res(q); c = r @ r; lam = 1e-3
    for _ in range(it):
        J = np.empty((len(r), len(q)))
        for k in range(len(q)):
            h = 1e-7; qq = q.copy(); qq[k] += h; qm = q.copy(); qm[k] -= h; J[:, k] = (res(qq) - res(qm)) / (2 * h)
        A = J.T @ J; g = J.T @ r
        for _ in range(30):
            try: st = np.linalg.solve(A + lam * np.diag(np.diag(A) + 1e-300), -g)
            except np.linalg.LinAlgError: lam *= 10; continue
            r2 = res(q + st); c2 = r2 @ r2
            if c2 < c: q, r, c, lam = q + st, r2, c2, lam / 3; break
            lam *= 4
        else: break
        if np.linalg.norm(st) < 1e-15: break
    return math.sqrt(c)
def least_move(p, nphi=360, npsi=24, keep=40):
    best = float('inf')
    for L in {p.ra + p.rb, abs(p.ra - p.rb)}:
        res, start = make(p, L); nb = len(start(0.0, 0.0)); seeds = []
        cost = np.empty((nb, nphi, npsi)); qs = {}
        for i in range(nphi):
            for j in range(npsi):
                for b_, q in enumerate(start(2 * math.pi * i / nphi, 2 * math.pi * j / npsi)):
                    r = res(np.array(q)); cost[b_, i, j] = r @ r; qs[(b_, i, j)] = q
        for b_ in range(nb):                       # the grid's local minima, not its lowest points
            c = cost[b_]; low = np.ones_like(c, bool)
            for di in (-1, 0, 1):
                for dj in (-1, 0, 1):
                    if di or dj: low &= c <= np.roll(np.roll(c, di, 0), dj, 1)
            for i, j in zip(*np.nonzero(low)): seeds.append((c[i, j], qs[(b_, i, j)]))
        seeds.sort(key=lambda s: s[0])
        for _, q in seeds[:keep]: best = min(best, lm(res, q))
    return best
if __name__ == '__main__':
    name, n = sys.argv[1], int(sys.argv[2]); kinds = sys.argv[3].split(',')
    rows = pickle.load(open(name + '.pkl', 'rb')); A = [l.split() for l in open(name + '.A')]
    random.seed(2); pick = [i for i, r in enumerate(rows) if r['p'].kind in kinds and not r.get('tag', '').startswith(('merging', 'cone, core')) and 'far1e+06' not in r.get('tag', '')]
    random.shuffle(pick); out = []
    for i in pick[:n]:
        p = rows[i]['p']; out.append((i, p.kind, A[i][1], rows[i]['v'], least_move(p) / p.zero, float(rows[i]['gap']) / p.zero))
        pickle.dump(out, open('move_%s_%s.pkl' % (name, kinds[0]), 'wb'))
