import breakers as b, gapform as g, ref, random, math, copy
rng = random.Random(3); eps = 1e-12
for kind in ('LINE',):
    while True:
        P = b.random_pose(kind, rng, eps); mv = b.unit([rng.gauss(0,1) for _ in range(3)])
        at = lambda t: (lambda Q: (setattr(Q, 'o', g.add(P.o, g.mul(mv, t))), Q)[1])(copy.copy(P))
        count = lambda t: sum(1 for c in ref.reference(at(t))['crit'] if c[2] == 'G1')
        ts = [P.R * 0.05 * i for i in range(60)]; cs = [count(t) for t in ts]
        hit = next((i for i in range(59) if cs[i] != cs[i+1]), None)
        if hit is not None: break
    a_, b_, ca = ts[hit], ts[hit+1], cs[hit]
    for _ in range(60):
        m = (a_ + b_) / 2
        if count(m) == ca: a_ = m
        else: b_ = m
    hi, lo = (a_, b_) if ca > cs[hit+1] else (b_, a_)
    r = ref.reference(at(hi)); roots = sorted(c[1] for c in r['crit'] if c[2] == 'G1')
    i = min(range(len(roots)), key=lambda i: (roots[(i+1) % len(roots)] - roots[i]) % (2*math.pi))
    phif = roots[i]; v = g.Ctx(at(hi), g.FA).read(False, phif)['D']
    print('R %.4g, pair side t=%r, other side t=%r, apart %.3g m; fold value D=%.15g; roots %d vs %d' % (P.R, hi, lo, abs(hi-lo), v, ca, cs[hit+1]))
    sgn = (lo - hi) / abs(lo - hi)       # + is the side where the pair is gone
    def fold_level(Q):
        s_ = g.Ctx(Q, g.FA); a, c = phif - 1e-3, phif + 1e-3; gr = (math.sqrt(5) - 1) / 2
        for _ in range(80):
            c1, c2 = c - gr * (c - a), a + gr * (c - a)
            if abs(s_.read(False, c1)['G1']) < abs(s_.read(False, c2)['G1']): c = c2
            else: a = c1
        r_ = s_.read(False, (a + c) / 2); return r_['D'], abs(r_['G1']) / r_['C']
    for dlt in (-1e-9, -1e-11, -1e-12, -1e-13, 1e-13, 1e-12, 1e-11, 3e-11, 1e-10, 1e-9):
        Q = at(hi + sgn * dlt); v, hmin = fold_level(Q); Q.ra, Q.rb = v * 0.4, v - v * 0.4
        rr = ref.reference(Q); ver, info = g.sweep(Q); vm, _ = g.sweep(Q, g.MA)
        near = [x for x in rr['vals'] if abs(x - v) < 1e-3]
        print('  spine moved %+.0e m: %d critical values near the level, gap* = %.3g eps; least slope length %.3g eps; new %s (60 digits %s) %s reads %d' % (dlt, len(near), float(rr['gap'])/eps, hmin/eps, ver, vm, info.get('why') or info.get('rule') or '', info['reads']))
