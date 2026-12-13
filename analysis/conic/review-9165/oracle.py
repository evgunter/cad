import sys, struct
from mpmath import mp, mpf, sin, cos, sqrt, findroot
mp.dps = 50
def f(hx): return mpf(struct.unpack('>d', bytes.fromhex(hx))[0])
def parse(line):
    toks = line.split()
    d = {}; i = 2
    while i < len(toks):
        k, v = toks[i].split('=')
        vals = [v]; i += 1
        while i < len(toks) and '=' not in toks[i]:
            vals.append(toks[i]); i += 1
        d.setdefault(k, []).append(vals)
    return toks[1], d
def minimize(g, t0, t1, want_max=False):
    # dense grid then golden refine around every local grid extreme
    N = 600
    sgn = -1 if want_max else 1
    ts = [t0 + (t1 - t0) * mpf(i) / N for i in range(N + 1)]
    vs = [sgn * g(t) for t in ts]
    best = min(vs)
    cands = sorted(range(N + 1), key=lambda i: vs[i])[:4]
    gr = (sqrt(mpf(5)) - 1) / 2
    for i in cands:
        lo, hi = ts[max(i - 1, 0)], ts[min(i + 1, N)]
        x1 = hi - gr * (hi - lo); x2 = lo + gr * (hi - lo)
        f1, f2 = sgn * g(x1), sgn * g(x2)
        for _ in range(110):
            if f1 < f2:
                hi, x2, f2 = x2, x1, f1
                x1 = hi - gr * (hi - lo); f1 = sgn * g(x1)
            else:
                lo, x1, f1 = x1, x2, f2
                x2 = lo + gr * (hi - lo); f2 = sgn * g(x2)
        best = min(best, f1, f2)
    return sgn * best
def main(path):
    worst = {}
    def note(kind, key, over, rel, idx, extra=''):
        k = (kind, key)
        w = worst.get(k)
        if w is None or over > w[0]:
            worst[k] = (over, rel, idx, extra)
    cnt = 0
    for line in open(path):
        idx, d = parse(line)
        arc = d['arc'][0][0] == '1'
        a, b = f(d['a'][0][0]), f(d['b'][0][0])
        S = [f(x) for x in d['S'][0]]; u = [f(x) for x in d['u'][0]]; v = [f(x) for x in d['v'][0]]
        t0, t1 = f(d['t0'][0][0]), f(d['t1'][0][0])
        c = [f(x) for x in d['c'][0]]
        def P(t):
            k = cos(t) - (1 if arc else 0); s = sin(t)
            if arc: k = -2 * sin(t / 2) ** 2
            return [S[i] + a * u[i] * k + b * v[i] * s for i in range(3)]
        def d2(t):
            p = P(t); return sum((p[i] - c[i]) ** 2 for i in range(3))
        lo, hi = min(t0, t1), max(t0, t1)
        tn = sqrt(minimize(d2, lo, hi)); tf = sqrt(minimize(d2, lo, hi, True))
        near, far = f(d['near'][0][0]), f(d['far'][0][0])
        size = 'a<1e3' if a < 1e3 else ('a<1e5' if a < 1e5 else 'a>=1e5')
        key = ('arc' if arc else 'ctr') + ' ' + size
        note('near_over', key, near - tn, (near - tn) / (tn if tn > 0 else 1), idx)
        note('near_short', key, tn - near, 0, idx, f'truth {mp.nstr(tn,6)} a {mp.nstr(a,4)}')
        note('far_under', key, tf - far, (tf - far) / tf, idx)
        note('far_long_rel', key, (far - tf) / tf, 0, idx)
        for j, (sa, sb) in enumerate([(1, 1), (2, 1)]):
            def r2(t):
                p = P(t); return ((p[0] - c[0]) / sa) ** 2 + ((p[1] - c[1]) / sb) ** 2
            rl = sqrt(minimize(r2, lo, hi)); rh = sqrt(minimize(r2, lo, hi, True))
            glo, ghi = f(d['sc'][j][0]), f(d['sc'][j][1])
            note('rho_lo_over', key, glo - rl, 0, idx)
            note('rho_hi_under', key, rh - ghi, 0, idx)
            note('rho_lo_short', key, rl - glo, 0, idx, f'truth {mp.nstr(rl,6)}')
        dr = [f(x) for x in d['dir'][0]]; s0, s1 = f(d['s0'][0][0]), f(d['s1'][0][0])
        dn = sqrt(sum(x * x for x in dr))
        e0 = [c[i] + dr[i] * s0 for i in range(3)]; e1 = [c[i] + dr[i] * s1 for i in range(3)]
        def sd2(t):
            p = P(t)
            w = [p[i] - e0[i] for i in range(3)]; L = [e1[i] - e0[i] for i in range(3)]
            LL = sum(x * x for x in L); tt = sum(w[i] * L[i] for i in range(3)) / LL
            tt = max(mpf(0), min(mpf(1), tt))
            return sum((w[i] - tt * L[i]) ** 2 for i in range(3))
        ts = sqrt(minimize(sd2, lo, hi))
        got = f(d['seg'][0][0])
        note('seg_over', key, got - ts, 0, idx, f'truth {mp.nstr(ts,6)} got {mp.nstr(got,6)} a {mp.nstr(a,4)}')
        note('seg_short', key, ts - got, 0, idx, f'truth {mp.nstr(ts,6)} got {mp.nstr(got,6)} a {mp.nstr(a,4)}')
        cnt += 1
    print('cases', cnt)
    for k in sorted(worst):
        w = worst[k]
        print(f'{k[0]:14s} {k[1]:12s} worst {mp.nstr(w[0],4):>12s} rel {mp.nstr(w[1],3):>10s} case {w[2]} {w[3]}')
if __name__ == "__main__":
    main(sys.argv[1])
