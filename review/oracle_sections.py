"""Reads sections.txt (review_h7::dump_sections) and checks each row at 50 digits."""
import sys
from mpmath import mp, mpf, sqrt
from collections import Counter
mp.dps = 50
eps = mpf(sys.argv[2])
def dot(a, b): return sum(x*y for x, y in zip(a, b))
def sub(a, b): return [x-y for x, y in zip(a, b)]
def unit(a):
    n = sqrt(dot(a, a)); return [x/n for x in a]
tab, bad = Counter(), []
worst = {}
for no, line in enumerate(open(sys.argv[1])):
    f = line.split()
    v = [mpf(float(x)) for x in f[:14]]
    a, c, o, ax, po, n = v[0], v[1], v[2:5], unit(v[5:8]), v[8:11], unit(v[11:14])
    d = dot(sub(po, o), n); up = dot(n, ax); across2 = max(mpf(0), 1-up*up)
    # |n x axis| without cancellation
    cr = [n[1]*ax[2]-n[2]*ax[1], n[2]*ax[0]-n[0]*ax[2], n[0]*ax[1]-n[1]*ax[0]]
    across = sqrt(dot(cr, cr))
    h = sqrt(a*a*across**2 + c*c*up*up)
    gap = h-abs(d)
    size = max(a, c) + max(abs(x) for x in o) + max(abs(x) for x in po)
    round_ = 8*mpf(2)**-53*size
    kind = f[14]
    if kind == 'Err':
        want = eps-round_ <= abs(gap) <= 10*eps+round_
        tab['Err ' + ('gap in band' if want else 'OTHER')] += 1
        if not want: bad.append((no, 'Err', float(gap/eps), float(a), float(c), f[15]))
        continue
    if kind == 'Emp': ok = gap < -10*eps+round_
    elif kind == 'Tan': ok = abs(gap) <= eps+round_
    else: ok = gap > 10*eps-round_
    tab[kind+(' '+f[16] if len(f) > 16 else '')+('' if ok else ' MISCLASSED')] += 1
    if not ok: bad.append((no, kind, float(gap/eps), float(a), float(c)))
    if kind == 'Emp': continue
    k = sqrt(max(gap*(h+abs(d)), 0))/h
    rim = across*a*k
    if kind == 'Par' and rim > eps*(1+mpf(10)**-6)+round_: bad.append((no, 'Par though leaning by', float(rim/eps), float(a), float(c)))
    if kind == 'Asl' and rim < eps*(1-mpf(10)**-6)-round_: bad.append((no, 'Asl though square', float(rim/eps)))
    long = abs(a*k-a*c*k/h)
    if kind == 'Asl':
        if (f[16] == 'C') != (long <= eps) and abs(long/eps-1) > mpf(10)**-6 and abs(long-eps) > round_: bad.append((no, 'shape', f[16], float(long/eps)))
    pts = [mpf(float(x)) for x in f[17:]]
    for i in range(0, len(pts), 3):
        p = sub(pts[i:i+3], o); hh = dot(p, ax); rr = sqrt(max(dot(p, p)-hh*hh, 0))
        pl = abs(dot(p, n)-d)
        lev = sqrt((rr/a)**2+(hh/c)**2); rate = sqrt((rr/a**2)**2+(hh/c**2)**2)/lev
        sp = abs((lev-1)/rate)
        rests = kind in ('Par', 'Tan') or f[16] == 'C'
        for nm, off in (('plane', pl), ('spheroid', sp)):
            key = (kind, f[16], nm)
            m = off/eps if rests else off/size/mpf(2)**-53
            if m > worst.get(key, (0,))[0]: worst[key] = (m, no, float(a), float(c), float(off), float(size))
for k, n in sorted(tab.items()): print(n, k)
print('bad', len(bad)); [print(b) for b in bad[:40]]
for k, w in worst.items(): print(k, 'eps' if k[0] in ('Par', 'Tan') or k[1] == 'C' else 'ulps of size', [float(x) for x in w])
