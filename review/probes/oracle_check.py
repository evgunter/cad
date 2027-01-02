"""The oracle against itself: its gradient against an 8th order difference quotient of its values."""
import sys, random
sys.path.insert(0, __file__.rsplit('/', 1)[0])
from oracle import *
from cases import draw
random.seed(5)
W = [mpf(4)/5, -mpf(1)/5, mpf(4)/105, -mpf(1)/280]
worst = 0
for _ in range(12):
    c = draw(random)
    val, g, om = gradient(c['loops'], c['P'])
    for j in range(len(c['P'])):
        if j == 7: continue
        h = mpf(10)**-5*min(1, c['P'][1])
        d = [0, 0]
        for m, wt in enumerate(W, 1):
            for s in (1, -1):
                P = [mpf(x) for x in c['P']]; P[j] += s*m*h
                v, _, _ = gradient(c['loops'], P)
                d = [x+s*wt*y/h for x, y in zip(d, v)]
        for t in range(2):
            off = float(abs(d[t]-g[t][j])/(1+abs(val[t])+abs(g[t][j])))
            worst = max(worst, off)
            if off > 1e-15: print(c['name'], j, t, off)
print('worst', worst)
