"""Sym<Interval>: verdict, counts and time of replay + validate on closed
loops with swept arcs, '~' numbers symbols over a box of 1e-5."""
import re
from drive import *
L = {}
arc = lambda k: ' G '.join(f"{'RL' if j % 2 else 'RR'} ~{2+j*.3:.1f} ~{.3+.05*j:.2f}" for j in range(k))
for k in (1, 2, 4, 6): L[f'{k} arcs, r+sweep boxed'] = f'S ~0.5 ~600.25 W 1 0 {arc(k)} G L 1.5 P 40 560 P -3 560 C'
L['arc at a boxed heading'] = 'S ~0.5 ~0.25 A ~0.3 RL ~2 ~1.1 C'
L['arc 3.5 rad'] = 'S ~0.5 ~0.25 W 1 0 RL ~2 ~3.5 C'
L['rounded rectangle by sweeps'] = 'S ~0 ~0 W 1 0 L ~5 G RL ~1 1.5707963267948966 G L ~4 G RL ~1 1.5707963267948966 G L ~5 G RL ~1 1.5707963267948966 C'
L['lines only'] = 'S ~0.5 ~0.25 W 1 0 L ~5 U ~1.2 L ~4 U ~1.1 L ~3 C'
L['height after lengths'] = 'S ~0.5 ~0.25 W 1 0.1 L ~5 U ~1.2 L ~4 U 0.5 Y ~9 C'
q = [n+'|'+p for n, p in L.items()]
for eps in ('1e-9', '1.37e-12'):
    o = {t: [min((probe(t, [l], MODE='sym', CAD_TOLERANCE_EPS=eps)[0] for _ in range(3)), key=lambda x: float(x[-1][3:])) for l in q] for t in ('base', 'rev')}
    for i, n in enumerate(L):
        for t in ('base', 'rev'):
            s = ' '.join(o[t][i]); print(f'{eps} {n:28} {t}', ('Ok ' if s.startswith('Ok') else s[:150]), s[s.index('SymCounts'):][10:95], s.split()[-1])
