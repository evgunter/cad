"""Does the numerical rank tell the truth?  python3 check.py onshape IN.jsonl N SEED
Pushes each under-constrained sketch along a random null direction and back onto its relations,
and compares three verdicts on each piece: rank, rules, and whether it really moved."""
import collections, json, random, signal, sys, os
os.environ.setdefault('OPENBLAS_NUM_THREADS', '1')
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from model import nullspace
from order import Order
from onshape import build, Skip
from run import triviality, Late, late

if sys.argv[1] == 'freecad': from freecad import build
S = [json.loads(l) for l in open(sys.argv[2])]
random.Random(int(sys.argv[4])).shuffle(S); rng = np.random.default_rng(1)
c = collections.Counter(); odd = []
signal.signal(signal.SIGALRM, late)
for i, s in enumerate(S[:int(sys.argv[3])]):
    try:
        signal.alarm(8); m = build(s)
        if 'spline' in m.flags or not m.ent or triviality(m, s) or m.n > 250: continue
        rows, J = m.jac(); r, N, _ = nullspace(J, m.n)
        o = Order(m, True); o.close()
        G = {('P', p) for p in o.G.P} | {('L', l) for l in range(len(m.lv)) if o.L.f(l) in o.G.L}
        c['sketches'] += 1
        if not N.shape[1]: c['rank says fixed'] += 1; continue
        mv = m.moves(N, rng)
        if mv is None: c['did not converge'] += 1; continue
        for k in m.idx:
            if k[0] == 'S': continue
            free = np.linalg.norm(N[list(m.idx[k])]) > 1e-6
            moved = mv[k] > 2e-5
            c['piece: rank %s, rules %s, %s' % ('free ' if free else 'fixed', 'pinned ' if k in G else 'reach no',
                                               'moved' if moved else 'stayed')] += 1
            if k in G and moved: odd.append((i, k))
    except (Skip, Late): c['skipped'] += 1
    finally: signal.alarm(0)
for k, v in sorted(c.items()): print(v, k)
print('pinned by the rules but moved:', len({i for i, _ in odd}), 'sketches', [x for j, x in enumerate(odd) if x[0] not in {y[0] for y in odd[:j]}][:20])
