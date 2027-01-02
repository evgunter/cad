"""check.py IN OUT: holds the probe's rates to the oracle's."""
import sys, json
sys.path.insert(0, __file__.rsplit('/', 1)[0])
from oracle import *
import random
inp, out = sys.argv[1:3]
verbose = len(sys.argv) > 3
rows = {}
for l in open(out):
    f = l.split(); rows.setdefault(f[0], {})[int(f[1])] = f[2:]
R = random.Random(9)
worst = []; miss = []; errs = {}; wide = []
done = 0
for l in open(inp):
    f = l.split(); i = f[0]; against = f[1] == '1'
    L = int(f[4]); loops = [int(x) for x in f[5:5+L]]
    N = 8+3*sum(loops); P = [float(x) for x in f[5+L:5+L+N]]; d = [float(x) for x in f[5+L+N:5+L+2*N]]; w = float(f[-1])
    got = rows.get(i)
    if got is None: continue
    val, g, om = gradient(loops, P)
    if om < 0 or om > 4*pi: print('OMEGA', i, om)
    sg = -1 if against else 1
    size = [P[0]**2*max(1, P[1])]; size.append(size[0]*(sum(x*x for x in P[2:5])**.5+P[0]*max(1, P[1])))
    pts = [g]
    if w > 0:
        for _ in range(4):
            Q = [x if (j == 7 or x == 0) else x+w*R.choice([-1, 1, R.uniform(-1, 1)]) for j, x in enumerate(P)]
            pts.append(gradient(loops, Q)[1])
    for s, row in got.items():
        tr = lambda g, k: (g[k][s] if s < N else sum(mpf(a)*b for a, b in zip(d, g[k])))*(sg if k == 1 else 1)
        cut = next((j for j, x in enumerate(row) if x.startswith('E:')), None)
        if row[0].startswith('E:'):
            errs.setdefault(row[0][:70], set()).add(i); dual = None; rest = row[1:]
        else:
            dual = [mpf(float(x)) for x in row[:4]]; rest = row[4:]
        per = P[1] if s == 1 and P[1] < 1 else 1
        if dual:
            for k in range(2):
                v, r = dual[2*k], dual[2*k+1]
                off = float(abs(r-tr(g, k))/size[k]*per)
                worst.append((off, i, s, 'AF'[k], float(r), float(tr(g, k)), P[1], float(om)))
                voff = float(abs(v-val[k]*(sg if k == 1 else 1))/size[k])
                if s == 0: worst.append((voff, i, 'val', 'AF'[k], float(v), float(val[k]), P[1], float(om)))
        if rest[0].startswith('E:'):
            errs.setdefault('I '+rest[0][:70], set()).add(i)
        else:
            b = [float(x) for x in rest[:4]]
            for k in range(2):
                lo, hi = b[2*k], b[2*k+1]
                if not (lo <= hi): errs.setdefault('I NaN', set()).add(i); continue
                wide.append(((hi-lo)/size[k]*per, i, s, 'AF'[k]))
                for p in pts:
                    t = tr(p, k); out_by = max(mpf(lo)-t, t-mpf(hi))
                    if out_by > 0: miss.append((float(out_by/size[k]*per), i, s, 'AF'[k], lo, hi, float(t), P[1]))
    done += 1
print('cases', done, 'rates', len(worst))
for e, s in errs.items(): print('ERR', len(s), e, sorted(s, key=int)[:6])
worst.sort(reverse=True, key=lambda x: x[0]); miss.sort(reverse=True)
print('worst Dual64:'); [print('  ', x) for x in worst[:14]]
print('outside DualInterval:', len(miss)); [print('  ', x) for x in miss[:14]]
wide.sort(reverse=True); print('widest', wide[:4], 'median', wide[len(wide)//2][0] if wide else None)
