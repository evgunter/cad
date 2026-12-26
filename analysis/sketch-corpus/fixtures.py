"""Small sketches whose verdicts are worked out by hand.  python3 fixtures.py"""
import math
from model import Model
from analyse import analyse

H, V = 0.0, math.pi / 2


def poly(m, pts, closed=True):
    n = len(pts); return [m.seg(pts[i], pts[(i + 1) % n]) for i in range(n if closed else n - 1)]


def rounded(dims=True):
    m = Model(); w, h, r = 6., 4., 1.
    q = [(r, 0), (w - r, 0), (w, r), (w, h - r), (w - r, h), (r, h), (0, h - r), (0, r)]
    p = [m.pt(*x) for x in q]
    L = [m.seg(p[i], p[i + 1]) for i in (0, 2, 4, 6)]
    for l in L: m.direc(l)
    cs = [(w - r, r), (w - r, h - r), (r, h - r), (r, r)]
    A = [m.arc(m.pt(*c), r, p[2 * i + 1], p[(2 * i + 2) % 8]) for i, c in enumerate(cs)]
    for i in range(4):
        m.tangent(('L', L[i]), ('C', A[i])); m.tangent(('C', A[i]), ('L', L[(i + 1) % 4]))
    for i in range(3): m.eqS(m.circ[A[i]][1], m.circ[A[i + 1]][1])
    if dims:
        m.dimS(m.circ[A[0]][1]); m.gap(L[0], L[2]); m.gap(L[1], L[3])
        o = m.pt(0, 0); m.fixP(o); m.on(o, L[0]); m.on(o, L[3])
    return m.finish()


def slot(equal=True):
    m = Model(); r, d = 1., 5.; o = m.pt(0, 0); m.fixP(o)
    a, b = m.pt(0, 0), m.pt(d, 0); m.coincide(o, a); m.aligned(a, b, H); m.dist(a, b)
    p = [m.pt(0, r), m.pt(d, r), m.pt(d, -r), m.pt(0, -r)]
    t, u = m.seg(p[0], p[1]), m.seg(p[2], p[3])
    A, B = m.arc(a, r, p[0], p[3]), m.arc(b, r, p[1], p[2])
    for l in (t, u):
        for c in (A, B): m.tangent(('L', l), ('C', c))
    m.dimS(m.circ[A][1])
    if equal: m.eqS(m.circ[A][1], m.circ[B][1])     # else B's radius is free and the slot tapers
    return m.finish()


def tri(ground='base'):
    m = Model(); p = [m.pt(0, 0), m.pt(5, 0) if ground != 'far' else m.pt(3, 2), m.pt(1, 3) if ground != 'far' else m.pt(-2, 2)]
    L = poly(m, p)
    for i in range(3): m.dist(p[i], p[(i + 1) % 3])
    if ground != 'none': m.fixP(p[0])
    if ground == 'base': m.direc(L[0])
    if ground == 'far': m.direc(L[1])
    return m.finish()


def chain():
    """line, arc, line, arc: each tangent to the last, radii, lengths and one angle given."""
    m = Model(); p0 = m.pt(0, 0); m.fixP(p0); p1 = m.pt(4, 0); l = m.seg(p0, p1); m.direc(l); m.dist(p0, p1)
    c = m.pt(4, 2); a = math.radians(50); p2 = m.pt(4 + 2 * math.sin(a), 2 - 2 * math.cos(a)); A = m.arc(c, 2., p1, p2)
    x, y = m.pv[p2]; p3 = m.pt(x + 3 * math.cos(a), y + 3 * math.sin(a)); k = m.seg(p2, p3)
    m.tangent(('L', l), ('C', A)); m.tangent(('C', A), ('L', k)); m.dimS(m.circ[A][1]); m.angle(l, k); m.dist(p2, p3)
    x, y = m.pv[p3]; d = m.pt(x + 1.5 * math.sin(a), y - 1.5 * math.cos(a)); b = a - 1
    p4 = m.pt(m.pv[d][0] - 1.5 * math.sin(b), m.pv[d][1] + 1.5 * math.cos(b)); B = m.arc(d, 1.5, p3, p4)
    m.tangent(('L', k), ('C', B)); m.dimS(m.circ[B][1])
    m.dist(p4, p0); return m.finish()


def k33():
    m = Model(); a = [m.pt(0, 0), m.pt(4.1, .7), m.pt(1.3, 3.9)]; b = [m.pt(3, 0), m.pt(-1.2, 2.2), m.pt(5.3, 4.4)]
    for p in a:
        for q in b: m.dist(p, q)
    m.fixP(a[0]); m.aligned(a[0], b[0], H); return m.finish()


def centred():
    m = Model(); p = [m.pt(-3, -2), m.pt(3, -2), m.pt(3, 2), m.pt(-3, 2)]; L = poly(m, p)
    for l in L: m.direc(l)
    o = m.pt(0, 0); m.fixP(o); m.mid(o, p[0], p[2]); m.dist(p[0], p[1]); m.dist(p[1], p[2]); return m.finish()


def redundant():
    m = Model(); p = [m.pt(0, 0), m.pt(6, 0), m.pt(6, 4), m.pt(0, 4)]; L = poly(m, p)
    for l in L: m.direc(l)
    m.angle(L[0], L[2]); m.fixP(p[0]); m.dist(p[0], p[1]); m.dist(p[1], p[2]); return m.finish()


def equal_arcs(shared=True):
    """Two arcs of one undimensioned radius, tangent to each other, one on each of two rails."""
    m = Model(); r = 1.3; o = m.pt(0, 0); m.fixP(o)
    f, g = m.ln(H, 0.), m.ln(H, 4.); m.fixL(f); m.fixL(g)
    s = m.pt(0, 0); m.on(s, f); m.coincide(s, o); a = m.pt(0, r)
    dx = math.sqrt((2 * r) ** 2 - (4 - 2 * r) ** 2); b = m.pt(dx, 4 - r); t = m.pt(dx, 4)
    q = m.pt(dx / 2, 2); A = m.arc(a, r, s, q); B = m.arc(b, r, q, t); m.on(t, g)
    m.tangent(('L', f), ('C', A)); m.tangent(('L', g), ('C', B)); m.tangent(('C', A), ('C', B))
    e = m.pt(dx, 0); m.fixP(e); m.aligned(e, t, V)
    if shared: m.eqS(m.circ[A][1], m.circ[B][1])
    return m.finish()


def incircle():
    m = Model(); p = [m.pt(0, 0), m.pt(4, 0), m.pt(0, 3)]; [m.fixP(x) for x in p]
    L = poly(m, p); c = m.circle(m.pt(1, 1), 1.)
    for l in L: m.tangent(('L', l), ('C', c))
    return m.finish()


# name: (sketch, dof, redundant, ordered by a, a+, b, b+)
CASES = {
    'rounded rectangle, dimensioned': (rounded, 0, 0, 1, 1, 1, 1),
    'rounded rectangle, no sizes': (lambda: rounded(False), 5, 0, 1, 1, 1, 1),
    'slot, one radius given': (slot, 0, 0, 1, 1, 1, 1),
    'slot, second radius free': (lambda: slot(False), 1, 0, 1, 1, 1, 1),
    'triangle, three lengths, base horizontal': (tri, 0, 0, 1, 1, 1, 1),
    'triangle, far side horizontal': (lambda: tri('far'), 0, 0, 0, 0, 1, 1),
    'triangle, three lengths, floating': (lambda: tri('none'), 3, 0, 1, 1, 1, 1),
    'tangent chain': (chain, 0, 0, 1, 1, 1, 1),
    'K3,3 of nine lengths': (k33, 0, 0, 0, 0, 0, 0),
    # a half diagonal alone places no corner; half widths are carried, or halved from the sizes
    'centred rectangle': (centred, 0, 0, 0, 1, 1, 1),
    'rectangle, one relation too many': (redundant, 0, 1, 1, 1, 1, 1),
    'two equal arcs, radius not given': (equal_arcs, 0, 0, 0, 1, 0, 1),
    'circle in a triangle': (incircle, 0, 0, 1, 1, 1, 1),
}

if __name__ == '__main__':
    bad = 0
    for name, (f, *want) in CASES.items():
        r = analyse(f()); got = [r['dof'], r['red']] + [int(r[k]['whole']) for k in ('a', 'a+', 'b', 'b+')]
        ok = got == want and r['res'] < 1e-9 and not any(r[k].get('unsound') for k in ('a', 'b')); bad += not ok
        print('ok  ' if ok else 'FAIL', name, 'got', got, 'want', want, 'res %.1e' % r['res'],
              'blocks', [b[:3] for b in (r['b'].get('wblocks') or [])], [r[k].get('unsound') for k in ('a', 'b')])
    print('failures', bad); raise SystemExit(bad > 0)
