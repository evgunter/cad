"""The cancelling sum over n short legs by the origin: head against main."""
from drive import *
r = random.Random(1)
for n in (10, 100, 1000, 3000):
    L = []
    for _ in range(12):
        far = f(950 + r.random()); p = f'S {far} 0.25 W -1 0 L {f(float(far)-0.3)}'
        for k in range(n): p += f' U {f((-1)**k*(1+r.random()),4)} L {f(0.01+0.05*r.random(),4)}'
        L.append(p)
    T = [exact(p) for p in L]; s = f'{n} legs: '
    for t in ('base', 'rev'):
        o = probe(t, ['q|'+p for p in L]); s += f"{t} {max(float(sqrt((mpf(d(x[0]))-q[0])**2+(mpf(d(x[1]))-q[1])**2)) for x, q in zip(o, T)):.2e} "
    print(s)
