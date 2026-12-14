# REVIEW-9238 oracle: the true sup of |S(P(t)) - C(t)| over the span, at 50 digits, every double read from its bits.
import sys, struct
from multiprocessing import Pool
from mpmath import mp, mpf, cos, sin, sqrt, atan2
mp.dps = 80
def f(hexs): return mpf(struct.unpack('>d', bytes.fromhex(hexs))[0])
def vec(s): return [f(x) for x in s.split(',')]
def work(line):
    kv = dict(x.split('=', 1) for x in line.split()[1:])
    apex = vec(kv['apex']); al = f(kv['alpha']); S = vec(kv['S']); U = vec(kv['U']); V = vec(kv['V'])
    a, b = vec(kv['ab']); held = kv['held'] == '1'; c0, s0 = vec(kv['ph'])
    u0, t0, beta, sense = f(kv['u0']), f(kv['t0']), f(kv['beta']), f(kv['sense'])
    sec = kv['second'].split(',')
    tl, th = vec(kv['span'])
    sa, ca = sin(al), cos(al)
    if sec[0] == 'A':
        simg = mpf(0)
        hh, p, q = f(sec[1]), f(sec[2]), f(sec[3]); fheld = sec[4] == '1'; fc, fs = f(sec[5]), f(sec[6])
        def v(t):
            return hh + p * (cos(t) - (fc if fheld else 0)) + q * (sin(t) - (fs if fheld else 0))
    else:
        c_, a_, b_, l_ = [f(x) for x in sec[1:5]]
        simg = abs(c_) + abs(a_) + abs(b_)
        def v(t): return c_ + a_ * cos(t) + b_ * sin(t) + l_ * t
    sc = [mpf(0), mpf(0)]
    def dist(t):
        k = cos(t) - (c0 if held else 0); s = sin(t) - (s0 if held else 0)
        C = [S[j] + U[j] * a * k + V[j] * b * s for j in range(3)]
        vv = v(t); E = t - t0
        uu = u0 + sense * (E + 2 * atan2(beta * sin(E), 1 - beta * cos(E)))
        P = [apex[0] + cos(uu) * sa * vv, apex[1] + sin(uu) * sa * vv, apex[2] + ca * vv]
        sc[0] = max(sc[0], sqrt(sum((C[j] - apex[j]) ** 2 for j in range(3)))); sc[1] = max(sc[1], max(abs(x) for x in C))
        return sqrt(sum((P[j] - C[j]) ** 2 for j in range(3)))
    N = 2000
    ts = [tl + (th - tl) * i / N for i in range(N + 1)]
    ds = [dist(t) for t in ts]
    best = max(ds)
    order = sorted(range(N + 1), key=lambda i: -ds[i])[:2]
    for i in order:
        lo, hi = ts[max(i - 1, 0)], ts[min(i + 1, N)]
        for _ in range(12):
            m1 = lo + (hi - lo) / 3; m2 = hi - (hi - lo) / 3
            d1, d2 = dist(m1), dist(m2)
            best = max(best, d1, d2)
            if d1 < d2: lo = m1
            else: hi = m2
    env, own, mean = f(kv['env']), f(kv['own']), f(kv['mean']); envq = f(kv['envq'])
    apexn = sqrt(sum(x * x for x in apex))
    return '%s %s true=%.12e env=%.12e own=%.12e mean=%.12e envq=%.12e a=%.3e far=%.1e w=%.3e rel=%.3e abs=%.3e simg=%.3e verdict=%s' % (
        kv['id'], kv['tag'], best, env, own, mean, envq, a, apexn, (th - tl) / 2, sc[0], sc[1], simg, kv['verdict'].split(':')[0])
if __name__ == '__main__':
    lines = [l for l in open(sys.argv[1]) if l.startswith('CASE')]
    if len(sys.argv) > 2: lines = lines[:int(sys.argv[2])]
    with Pool(4) as p:
        for r in p.imap(work, lines, chunksize=8): print(r, flush=True)
