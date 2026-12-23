"""Offline check of part_gap's low end against a closed form.

Reads the stderr of the probe's slab_f64_extruded_turned row run with
PROBE_GAP=1 on the 'trace' build. Each GAP line holds the piece's two ends,
the cell's four chart corners on its plane, and the gap's low end. The true
distance is from the segment between the ends to (the slab's face polygon,
known in closed form in the turned frame) met with the cell's rectangle.
"""
import sys, re, math
import numpy as np

EPS = float(sys.argv[2]) if len(sys.argv) > 2 else 1e-9
K = 10.0

def rot():
    a = np.array([1.0, 2.0, 3.0]); a /= np.linalg.norm(a)
    t = 0.7
    Kx = np.array([[0, -a[2], a[1]], [a[2], 0, -a[0]], [-a[1], a[0], 0]])
    return np.eye(3) + math.sin(t) * Kx + (1 - math.cos(t)) * Kx @ Kx

R = rot()

def faces(f, h, lean):
    w = f * K * EPS
    a = np.array([lean * EPS, 0.0, h * K * EPS])
    P = lambda x, y: np.array([x, y, 0.0])
    b = [P(0, 0), P(2, 0), P(2, w), P(0, w)]
    t = [p + a for p in b]
    quads = [b, t,
             [b[0], b[1], t[1], t[0]], [b[3], b[2], t[2], t[3]],
             [b[0], b[3], t[3], t[0]], [b[1], b[2], t[2], t[1]]]
    return [[R @ p for p in q] for q in quads]

def plane_of(q):
    n = np.cross(q[1] - q[0], q[3] - q[0]); n /= np.linalg.norm(n)
    return n, q[0]

def clip(poly, a, b, inside_pt):
    """Clip a convex 2D polygon by the half-plane of edge a->b holding inside_pt."""
    d = b - a; nrm = np.array([-d[1], d[0]])
    if nrm @ (inside_pt - a) < 0: nrm = -nrm
    out = []
    for i in range(len(poly)):
        p, q = poly[i], poly[(i + 1) % len(poly)]
        sp, sq = nrm @ (p - a), nrm @ (q - a)
        if sp >= 0: out.append(p)
        if (sp > 0 and sq < 0) or (sp < 0 and sq > 0):
            out.append(p + (q - p) * (sp / (sp - sq)))
    return out

def dist_pt_seg2(p, a, b):
    d = b - a; L = d @ d
    s = 0.0 if L == 0 else min(1.0, max(0.0, (p - a) @ d / L))
    return np.linalg.norm(p - (a + s * d))

def dist_pt_poly(p3, poly2, n, o, e1, e2):
    hgt = n @ (p3 - o)
    p = np.array([(p3 - o) @ e1, (p3 - o) @ e2])
    # inside test (convex)
    sign = 0; inside = True
    for i in range(len(poly2)):
        a, b = poly2[i], poly2[(i + 1) % len(poly2)]
        c = (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
        if c != 0:
            if sign == 0: sign = 1 if c > 0 else -1
            elif (c > 0) != (sign > 0): inside = False; break
    din = 0.0 if inside else min(dist_pt_seg2(p, poly2[i], poly2[(i + 1) % len(poly2)]) for i in range(len(poly2)))
    return math.hypot(hgt, din)

def seg_poly(e0, e1_, poly2, n, o, u, v):
    f = lambda s: dist_pt_poly(e0 + s * (e1_ - e0), poly2, n, o, u, v)
    lo, hi = 0.0, 1.0
    g = (math.sqrt(5) - 1) / 2
    for _ in range(80):
        a, b = hi - g * (hi - lo), lo + g * (hi - lo)
        if f(a) < f(b): hi = b
        else: lo = a
    return min(f(0.0), f(1.0), f(0.5 * (lo + hi)))

case = None; cur = None
n_checked = n_skip = n_bad = 0; worst = 0.0; tight = []; straight = curved = 0
bad = []
for line in open(sys.argv[1], errors='replace'):
    if line.startswith('PROBE-CASE'):
        m = re.search(r'slab\(([\d.]+), ([\d.]+), ([\d.]+)\)', line)
        cur = faces(*map(float, m.groups())) if m else None
        case = line.strip()
        continue
    if not line.startswith('GAP ') or cur is None: continue
    parts = [x.split() for x in line[4:].split('|')]
    try:
        e0 = np.array(list(map(float, parts[0][0:3]))); e1 = np.array(list(map(float, parts[0][3:6])))
        wd = max(float(parts[0][6]), float(parts[0][7]))
        corners = [np.array(list(map(float, parts[i]))) for i in range(1, 5)]
        gap = float(parts[5][0])
    except Exception:
        n_skip += 1; continue
    if np.array_equal(e0, e1): curved += 1
    else: straight += 1
    # the face whose plane holds the cell's corners
    best = None
    for q in cur:
        n, o = plane_of(q)
        off = max(abs(n @ (c - o)) for c in corners)
        if best is None or off < best[0]: best = (off, q, n, o)
    off, q, n, o = best
    if off > 1e-13: n_skip += 1; continue
    u = q[1] - q[0]; u /= np.linalg.norm(u); v = np.cross(n, u)
    to2 = lambda p: np.array([(p - o) @ u, (p - o) @ v])
    poly = [to2(p) for p in q]
    cell = [to2(c) for c in corners]
    cen = sum(cell) / 4
    for i in range(4):
        poly = clip(poly, cell[i], cell[(i + 1) % 4], cen)
        if len(poly) < 1: break
    if len(poly) < 1: n_skip += 1; continue
    true = seg_poly(e0, e1, poly, n, o, u, v)
    n_checked += 1
    slack = 4e-15 + 2 * wd
    if gap > true + slack:
        n_bad += 1; bad.append((gap, true, case, line[:200]))
    worst = max(worst, gap - true)
    if true > 0: tight.append(gap / true)
print('checked', n_checked, 'skipped', n_skip, 'straight', straight, 'point-or-curved', curved)
print('violations (gap > true + 4e-15 + 2*end width):', n_bad, ' worst gap-true:', worst)
if tight:
    t = np.array(tight)
    print('gap/true: min %.4f median %.6f max %.9f' % (t.min(), np.median(t), t.max()))
for b in bad[:5]: print(' BAD', b)
