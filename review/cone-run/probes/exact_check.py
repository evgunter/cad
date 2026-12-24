"""C6: the closed form's numbers against 50-digit arithmetic. Reads the
dump of `review_probe::probe_dump_arith`."""
import sys
from decimal import Decimal as D, getcontext
getcontext().prec = 50

def sincos(x):
    s, c, term, n = D(0), D(0), D(1), 0
    while abs(term) > D(10) ** -60:
        if n % 2 == 0:
            c += term if (n // 2) % 2 == 0 else -term
        else:
            s += term if (n // 2) % 2 == 0 else -term
        n += 1
        term = term * x / n
    return s, c

def cross(a, b):
    return (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0])
def dot(a, b): return a[0]*b[0]+a[1]*b[1]+a[2]*b[2]
def norm(a): return dot(a, a).sqrt()

rows = []
hdr = None
for ln in open(sys.argv[1]):
    if ln.startswith('#'):
        hdr = ln.split(); continue
    rows.append(ln.split())
eps, esc, eps_min, floor = float(hdr[2]), float(hdr[4]), float(hdr[6]), float(hdr[8])
print(f"eps {eps} eps_min {eps_min} admission floor {floor} rows {len(rows)}")
worst = {}
bad = []
def note(key, cls, err, row):
    k = (key, cls)
    if k not in worst or err > worst[k][0]:
        worst[k] = (err, row[1])
for r in rows:
    cls, idx = r[0], r[1]
    f = [float(x) for x in r[2:17]]
    ap, n, a, o, d, lo, hi = f[0:3], f[3:6], f[6], f[7:10], f[10:13], f[13], f[14]
    single, sgn = r[17] == '1', float(r[18])
    dlo, dhi, free, least, lowest, elo, ehi = [float(x) for x in r[19:26]]
    rr, on, bt = r[26], r[27] == '1', r[28]
    apD, nD, oD, dD = [tuple(D(x) for x in v) for v in (ap, n, o, d)]
    # the unit vectors the stored ones stand for
    nn, dn = norm(nD), norm(dD)
    nD = tuple(x / nn for x in nD); dD = tuple(x / dn for x in dD)
    sn, cs = sincos(D(a))
    def E(t, side=None):
        p = tuple(oD[i] + dD[i] * t - apD[i] for i in range(3))
        h = dot(p, nD)
        hh = abs(h) if side is None else D(side) * h
        return norm(cross(p, nD)) * cs - hh * sn
    scale = max(abs(x) for x in ap + o) + max(abs(lo), abs(hi))
    note('end elevation (ConeLine::dist), m', cls, max(abs(D(dlo) - E(D(lo))), abs(D(dhi) - E(D(hi)))), r)
    note('end elevation (implicit_residual), m', cls, max(abs(D(elo) - E(D(lo))), abs(D(ehi) - E(D(hi)))), r)
    # true extremes over the run
    h0 = dot(tuple(oD[i] - apD[i] for i in range(3)), nD); sg = dot(dD, nD)
    cuts = [D(lo)]
    if sg != 0:
        tc = -h0 / sg
        if D(lo) < tc < D(hi): cuts.append(tc)
    cuts.append(D(hi))
    mn, mx = None, None
    for x, y in zip(cuts, cuts[1:]):
        ex, ey = E(x), E(y)
        mx = max(v for v in (mx, ex, ey) if v is not None)
        aa, bb = x, y
        for _ in range(140):
            p, q = aa + (bb - aa) / 3, bb - (bb - aa) / 3
            if E(p) < E(q): bb = q
            else: aa = p
        m = min(ex, ey, E((aa + bb) / 2))
        mn = m if mn is None else min(mn, m)
    if single and free == free and abs(free) != float('inf'):
        note('least over the run, m', cls, abs(D(least) - mn), r)
        # whole line's least from this side's nappe, by ternary about the code's free
        w = abs(D(free)) + 1000
        aa, bb = D(free) - w, D(free) + w
        for _ in range(200):
            p, q = aa + (bb - aa) / 3, bb - (bb - aa) / 3
            if E(p, sgn) < E(q, sgn): bb = q
            else: aa = p
        tm = (aa + bb) / 2
        if abs(tm - (D(free) - w)) > 1 and abs(tm - (D(free) + w)) > 1 and lowest == lowest:
            note('lowest (whole line), m', cls, abs(D(lowest) - E(tm, sgn)), r)
            if abs(E(D(hi))) <= D(esc) and abs(E(tm, sgn)) <= D(esc):
                note('lowest, the end and the least within the escalation, m', cls, abs(D(lowest) - E(tm, sgn)), r)
            if abs(E(D(hi))) <= D(esc):
                note('lowest, the end within the escalation, m', cls, abs(D(lowest) - E(tm, sgn)), r)
            note('free, m along the line', cls, abs(D(free) - tm), r)
    w = max(abs(mn), abs(mx))
    root_on = abs(E(D(lo))) <= D(eps)
    if (on or (bt == 'Stays' and root_on)) and w > D(eps):
        bad.append(('ON past zero by', float(w - D(eps)), cls, idx, rr, on, bt))
    if bt == 'Leaves' and w < D(esc):
        bad.append(('LEAVES short of escalation by', float(D(esc) - w), cls, idx, rr, on, bt))
    if w < D(eps) * D('0.5') and not on:
        bad.append(('REFUSED a run within half the zero', float(w), cls, idx, rr, on, bt))
for k in sorted(worst):
    e, i = worst[k]
    print(f"{k[0]:42} {k[1]:8} worst {float(e):.3e}  = {float(e)/eps_min:.3f} eps_min = {float(e)/floor:.3f} floor  (row {i})")
print("answers against the exact extremes:", len(bad), "to look at")
bad.sort(key=lambda b: -b[1])
for b in bad[:30]: print("  ", b)
