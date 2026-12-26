"""Verdicts for one finished Model."""
import numpy as np
from model import nullspace
from order import Order, blocks

# name: (merge clusters, values carried, halve a known width)
MODES = {'a': (False, None, False), 'ah': (False, None, True), 'a+': (False, 'shared', True),
         'b': (True, None, True), 'b+': (True, 'shared', True), 'b*': (True, 'any', True)}


def nullof(M):
    _, s, vt = np.linalg.svd(M, full_matrices=True)
    r = int((s > 1e-6).sum()); return r, vt[r:].T


def rest(m, o, N, rows):
    """Blocks among what the ordering has not reached; spare freedoms are pinned arbitrarily."""
    un = [q for q, (k, i, j) in enumerate(m.var)
          if (k == 'P' and i not in o.G.P) or (k == 'L' and o.L.f(i) not in o.G.L)
          or (k == 'S' and o.S.f(i) not in o.known)]
    if N.shape[1]:
        done = [q for q in range(m.n) if q not in set(un)]
        N = N @ nullof(N[done])[1] if done else N
        for q in list(un):
            if N.shape[1] and np.linalg.norm(N[q]) > 1e-6:
                N = N @ nullof(N[[q]])[1]; un.remove(q)
    # equal scalars and merged lines appear once each in the engine, all of them here
    return blocks(m, o, un, rows)


def free_choices(m, o, N):
    """Order a sketch that has freedom left: a free freedom may be set to its drawn value."""
    picks = 0
    while True:
        o.run()
        left = [i for i in {o.S.f(s) for s in range(len(m.sv))} if i not in o.known]
        if o.done() and not left: return True, picks, N
        best = None
        def offer(rem, pri, key, qs, act):
            nonlocal best
            if not N.shape[1] or not qs: return
            f = nullof(N[qs])[0]
            if f >= rem and (best is None or (rem, pri, key) < best[0]): best = ((rem, pri, key), qs, act)
        for s in left:
            offer(1, 0, s, list(m.idx.get(('S', s), ())), lambda s=s: o.know(s))
        for p in o.allP - o.G.P:
            loc = o.lociP(p, o.G, o.C[1:] if o.clusters else ())
            offer(1 if loc else 2, 1, -len(o.adjP.get(p, ())), list(m.idx.get(('P', p), ())),
                  lambda p=p: o.G.P.add(p))
        for l in o.allL - o.G.L:
            loc = o.lociL(l, o.G, o.C[1:] if o.clusters else ())
            offer(1 if loc or o.dirknown(l, o.G) else 2, 2, -len(o.adjL.get(l, ())),
                  list(m.idx.get(('L', l), ())), lambda l=l: o.G.L.add(l))
        if best is None: return False, picks, N
        N = N @ nullof(N[best[1]])[1]; best[2](); picks += 1


def analyse(m, modes=MODES, whole=True):
    rows, J = m.jac()
    rank, N, amb = nullspace(J, m.n)
    fixed = [q for q in range(m.n) if not N.shape[1] or np.linalg.norm(N[q]) < 1e-6]
    fs = set(fixed)
    # which kinds of relation add nothing to those before them
    B = np.zeros((0, m.n)); extra = {}
    for r, a in zip(rows, J):
        b = a - B.T @ (B @ a); b = b - B.T @ (B @ b); w = np.linalg.norm(b)
        if w > 1e-6: B = np.vstack([B, b / w])
        else: extra[r[4]] = extra.get(r[4], 0) + 1
    out = dict(extra=extra, red0=m.red0, n=m.n, eqs=len(rows), rank=rank, dof=m.n - rank, red=len(rows) - rank + m.red0, amb=amb,
               nfixed=len(fixed), res=max([abs(r[1]) for r in rows], default=0))
    # rows that touch fixed variables only decide the fixed part
    frows = [r for r in rows if set(r[0]) <= fs]
    F = None
    for name, (cl, ca, hv) in modes.items():
        o = Order(m, cl, ca, hv)
        tP = {i for k, i in m.idx if k == 'P' and m.idx[k, i][0] in fs and m.idx[k, i][1] in fs}
        tL = {o.L.f(i) for k, i in m.idx if k == 'L' and m.idx[k, i][0] in fs and m.idx[k, i][1] in fs}
        # radii of circles whose centre is fixed (other scalars are not pieces)
        tS = {m.S.f(r) for c, r in m.circ if (c in tP or c in m.kP) and ('S', m.S.f(r)) in m.idx and m.idx['S', m.S.f(r)][0] in fs}
        o.run(tP | {~l for l in tL}, tS)
        r = dict(reach=len(tP & o.G.P) + len(tL & o.G.L), want=len(tP) + len(tL), guess=len(o.guess))
        if not o.guess:                                       # soundness of the rules
            bad = [p for p in o.G.P - m.kP if p not in tP] + [~l for l in o.G.L if l not in tL
                   and l not in {o.L.f(x) for x in m.kL}]
            r['unsound'] = len(bad)
        r['fixed_ok'] = tP <= o.G.P and tL <= o.G.L and all(o.S.f(s) in o.known for s in tS)
        if not r['fixed_ok'] and ca is None:
            vs = [q for q in fixed if (m.var[q][0] == 'P' and m.var[q][1] not in o.G.P)
                  or (m.var[q][0] == 'L' and o.L.f(m.var[q][1]) not in o.G.L)
                  or (m.var[q][0] == 'S' and o.S.f(m.var[q][1]) not in o.known)]
            r['fblocks'] = blocks(m, o, vs, frows)
        if r['fixed_ok']: r['steps'] = o.steps
        if whole:
            if out['dof'] == 0: r['whole'] = r['fixed_ok']; r['picks'] = 0; r['wblocks'] = r.get('fblocks')
            else:
                o = Order(m, cl, ca, hv)
                r['whole'], r['picks'], N2 = free_choices(m, o, N)
                r['wguess'] = len(o.guess)
                if not r['whole'] and ca is None: r['wblocks'] = rest(m, o, N2, rows)
                if r['whole']: r['wsteps'] = o.steps
        out[name] = r
    return out
