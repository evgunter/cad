"""Where the side of a two-root step comes from: a size, or a tangency/equality.
python3 sides.py onshape|freecad IN.jsonl N    (fully constrained sketches that (b) orders)"""
import collections, json, random, signal, sys, os
os.environ.setdefault('OPENBLAS_NUM_THREADS', '1')
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from model import nullspace
from order import Order
from onshape import build, Skip
from run import triviality, Late, late, shape
if sys.argv[1] == 'freecad': from freecad import build
S = [json.loads(l) for l in open(sys.argv[2])]; random.Random(5).shuffle(S)
c = collections.Counter(); seen = set(); signal.signal(signal.SIGALRM, late)


class Spy(Order):
    def note(o, w, i):
        for t in w or ():
            if t[i] in ('side', 'gap'):
                r = t[-1]; o.by[('size' if not r[2] else 'tangent, equal or halved')] += 1
    def grow(o, K, log=None):
        o.on = log is not None; return super().grow(K, log)
    def kinds(o, p, w):
        if o.on: o.note(w, 2)
        return super().kinds(p, w)
    def pairL(o, l, loc, K):
        w = super().pairL(l, loc, K)
        if w and o.on and l not in o.did: o.did[l] = w
        return w


for s in S[:int(sys.argv[3])]:
    k = shape(s)
    if k in seen: continue
    seen.add(k)
    try:
        signal.alarm(5); m = build(s)
        if 'spline' in m.flags or not m.ent or triviality(m, s) or m.n > 250: continue
        rows, J = m.jac(); r, N, _ = nullspace(J, m.n)
        if N.shape[1]: continue
        o = Spy(m, True); o.by = collections.Counter(); o.on = False; o.did = {}; o.run()
        if not o.done(): continue
        for w in o.did.values(): o.note(w, 1)
        c.update(o.by); c['sketches'] += 1
    except (Skip, Late): c['skipped'] += 1
    finally: signal.alarm(0)
print(dict(c))
