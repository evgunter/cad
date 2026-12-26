import re, sys, math
import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from oracle import dist, mp
mp.mp.dps = 30
f, eps = sys.argv[1], float(sys.argv[2])
cases = {'equator': (0.0, 'par', (0, 1)), 'parallel 0.3': (0.3, 'par', (0, 1)), 'parallel 0.9': (0.9, 'par', (0, 1)),
         'parallel 0.9999': (0.9999, 'par', (0, 1)), 'meridian': (0, 'mer', (0.2, 1.0)), 'meridian over a pole': (0, 'mer', (1.0, 2.5))}
rows = []
for l in open(f):
    m = re.match(r'\(([\d.e-]+), ([\d.e-]+)\) \| (.*?) (grown|lifted) ([+-][\d.]+)eps \| (.*?) \|', l)
    if not m: continue
    a, c, name, how, mult, flag = float(m[1]), float(m[2]), m[3], m[4], float(m[5]), m[6].strip()
    k, kind, span = cases[name]
    d = mult * eps
    grow, lift = (d, 0) if how == 'grown' else (0, d)
    worst = 0
    if kind == 'par':
        r = math.sqrt(1 - k * k)
        worst = float(dist(a, c, a * r + grow, c * k + lift))
    else:
        for i in range(41):
            t = span[0] + (span[1] - span[0]) * i / 40
            worst = max(worst, float(dist(a, c, abs((a + grow) * math.cos(t)), (c + grow) * math.sin(t) + lift)))
    rows.append((a, c, name, how, mult, flag, worst / eps))
print('accepted by both doors, true worst distance over the span in eps:')
acc = [r for r in rows if r[5] == 'BOTH ACCEPT']
print('  max over accepted: %.3f eps' % max(r[6] for r in acc))
for r in sorted(acc, key=lambda r: -r[6])[:12]: print('  ', r)
print('accepted by one door only (pcurve / limbs), worst:')
for flag in ('pcurve accepts', 'limbs accept'):
    s = [r for r in rows if r[5] == flag]
    if s:
        print('  %s: %d rows, max %.3f eps' % (flag, len(s), max(r[6] for r in s)))
        for r in sorted(s, key=lambda r: -r[6])[:8]: print('    ', r)
print('refused although within 1 eps:')
s = [r for r in rows if r[5] == 'refused' and r[6] < 1.0]
print('  %d rows' % len(s))
for r in sorted(s, key=lambda r: r[6])[:12]: print('    ', r)
print('refused with least distance:', min((r[6] for r in rows if r[5]=='refused'), default=None))
