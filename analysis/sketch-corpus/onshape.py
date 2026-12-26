"""One compacted Onshape sketch (extract_onshape.py) to a Model.

An external reference does not say whether it is a vertex or an edge.  Reading 'strong' takes
a point coincident with one as pinned to a vertex; 'weak' as sliding on an edge.  By default
a point at the origin is pinned, a point on one axis slides on it, and the rest are pinned.
"""
import math
from model import Model

H, V = 0.0, math.pi / 2
SPLINE = ('Spline', 'InterpolatedSpline', 'Ellipse', 'Conic')
TOL = 1e-9
NEED = ('COINCIDENT', 'CONCENTRIC', 'PARALLEL', 'PERPENDICULAR', 'NORMAL', 'ANGLE', 'EQUAL', 'TANGENT', 'DISTANCE',
        'CENTERLINE_DIMENSION')
ONE = ('HORIZONTAL', 'VERTICAL', 'LENGTH', 'DIAMETER', 'RADIUS')
ALIAS = {'local0': 'localFirst', 'local1': 'localSecond', 'external0': 'externalFirst', 'external1': 'externalSecond'}


class Skip(Exception): pass


def build(s, ext='mixed'):
    m = Model(); ref = {}; ends = {}; m.ent = []
    def P(name, x, y):
        i = m.pt(x, y)
        if name: ref.setdefault(name, ('P', i))
        return i
    for e in s['e']:
        g, t, i = e['g'], e['t'], e['id']
        if t in ('TextEntity', 'ImageEntity'): m.flags.add('text'); continue
        if t == 'Point': P(i, e['x'], e['y']); m.ent.append(('Point', e['k'])); continue
        if t in SPLINE: m.flags.add('spline'); m.ent.append((t, e['k'])); continue
        if t == 'Line':
            q = [(g['pntX'] + u * g['dirX'], g['pntY'] + u * g['dirY']) for u in (e['a'], e['b'])]
            if math.dist(*q) < TOL: raise Skip('degenerate')
            a, b = P(e['s'] or i + '.start', *q[0]), P(e['e'] or i + '.end', *q[1])
            l = m.seg(a, b); ref[i] = ('L', l); ends['L', l] = (a, b)
            for n, z in (('.start', a), ('.end', b)): ref.setdefault(i + n, ('P', z))
            m.ent.append(('Line', e['k']))
        elif t == 'Circle':
            c = P(e['c'] or i + '.center', g['xCenter'], g['yCenter']); r = g['radius']
            if r < TOL: raise Skip('degenerate')
            ref.setdefault(i + '.center', ('P', c))
            if e['a'] is None: k = m.circle(c, r); m.ent.append(('Circle', e['k']))
            else:
                w = -1 if g['clockwise'] else 1; th = math.atan2(g['yDir'], g['xDir']); q = []
                for u in (e['a'], e['b']):
                    q.append((g['xCenter'] + r * math.cos(th + w * u), g['yCenter'] + r * math.sin(th + w * u)))
                if math.dist(*q) < TOL: raise Skip('degenerate')
                a, b = P(e['s'] or i + '.start', *q[0]), P(e['e'] or i + '.end', *q[1])
                k = m.arc(c, r, a, b); ends['C', k] = (a, b); m.ent.append(('Arc', e['k']))
                for n, z in (('.start', a), ('.end', b)): ref.setdefault(i + n, ('P', z))
            ref[i] = ('C', k)
        else: raise Skip('entity ' + str(t))
    if 'spline' in m.flags or not m.ent: return m
    m.used = []; m.entL = [i for i in range(len(m.lv))]
    copies = []
    for c in s['c']:
        p = {ALIAS.get(k, k): v for k, v in c['p'].items()}; t = c['t']
        if 'driven' in p: m.used.append(('driven', t)); continue
        loc = {}; xs = 0
        for k, v in p.items():
            if k.startswith('external'): xs += 1
            elif k.startswith('local') and v:
                if v not in ref:
                    if 'Instance' in k or 'Direction' in k or 'Pivot' in k: continue
                    raise Skip('text' if 'text' in m.flags else 'dangling')
                loc[k] = ref[v]
        m.used.append((t, 'ext' if xs else 'local'))
        relate(m, t, p, loc, xs, ends, ext, copies)
    mirrored(m, copies)
    return m.finish()


def aux_axis(m, x, y):
    """A known line through (x, y): along the axis that the point lies on, or horizontal."""
    th = V if abs(x) < TOL else H
    l = m.at(m.pt(x, y), th); m.fixL(l); m.kP.add(len(m.pv) - 1); return l


def known(m, z, ends, whole=True):
    k, i = z
    if k == 'P': m.fixP(i)
    elif k == 'L': m.fixL(i)
    else: m.fixP(m.circ[i][0]); m.fixS(m.circ[i][1])


def cen(m, z):
    if z[0] == 'C': return m.circ[z[1]][0]
    if z[0] == 'P': return z[1]
    raise Skip('type')


def relate(m, t, p, loc, xs, ends, ext, copies):
    A, B = loc.get('localFirst'), loc.get('localSecond')
    one = A or B
    k = tuple(sorted(z[0] for z in (A, B) if z))
    if not xs and t in NEED and not (A and B): raise Skip('dangling')
    if xs and not one and t not in ('MIDPOINT', 'MIRROR', 'OFFSET') or not xs and t in ONE and not one: raise Skip('dangling')
    def two():
        a, b = (A, B) if A[0] <= B[0] else (B, A)
        return a, b                                   # sorted C < L < P
    if t in ('PROJECTED', 'FIX', 'INTERSECTED', 'SILHOUETTED', 'PIERCE'):
        z = one or loc.get('localCurve') or loc.get('localEntity')
        if not z: raise Skip('dangling')
        known(m, z, ends); return
    if t == 'COINCIDENT':
        if xs:
            if not one: raise Skip('dangling')
            if one[0] == 'P':
                x, y = m.pv[one[1]]; o = (abs(x) < TOL) + (abs(y) < TOL)
                if o == 2 or ext == 'strong' or (ext == 'mixed' and o == 0): m.fixP(one[1])
                else: m.on(one[1], aux_axis(m, x, y))
            else: known(m, one, ends)
            return
        a, b = two()
        if k == ('P', 'P'): m.coincide(a[1], b[1])
        elif k == ('L', 'P'): m.on(b[1], a[1])
        elif k == ('C', 'P'): m.onc(b[1], a[1])
        elif k == ('L', 'L'): m.collinear(a[1], b[1])
        elif k == ('C', 'C'):
            m.coincide(m.circ[a[1]][0], m.circ[b[1]][0]); m.lin(((1, m.circ[a[1]][1]), (-1, m.circ[b[1]][1])))
        else: raise Skip('type')
        return
    if t == 'CONCENTRIC':
        if xs: m.fixP(cen(m, one))
        else: m.coincide(cen(m, A), cen(m, B))
        return
    if t in ('HORIZONTAL', 'VERTICAL'):
        th = H if t == 'HORIZONTAL' else V
        if one[0] == 'L' and not (A and B) and not xs: m.direc(one[1]); return
        if xs:
            q = cen(m, one); l = m.at(q, th); m.fixL(l); m.on(q, l); return
        m.aligned(cen(m, A), cen(m, B), th); return
    if t in ('PARALLEL', 'PERPENDICULAR'):
        if xs: m.direc(one[1]) if one[0] == 'L' else bad()
        elif k == ('L', 'L'): m.angle(A[1], B[1])
        else: bad()
        return
    if t == 'NORMAL':
        if xs: bad()
        if k == ('C', 'L'):
            a, b = two(); m.on(m.circ[a[1]][0], b[1])
        else: bad()
        return
    if t == 'ANGLE':
        if one[0] != 'L': bad()
        if xs: m.direc(one[1])
        elif k == ('L', 'L'): m.angle(A[1], B[1])
        else: bad()
        return
    if t in ('DIAMETER', 'RADIUS'):
        if not one or one[0] != 'C': bad()
        m.dimS(m.circ[one[1]][1]); return
    if t == 'LENGTH':
        if one[0] != 'L': bad()
        m.dist(*ends[one]); return
    if t == 'EQUAL':
        if xs:
            if one[0] == 'C': m.dimS(m.circ[one[1]][1])
            elif one[0] == 'L': m.dist(*ends[one])
            else: bad()
        elif k == ('C', 'C'): m.eqS(m.circ[A[1]][1], m.circ[B[1]][1])
        elif k == ('L', 'L'):
            s = m.sc(math.dist(*(m.pv[q] for q in ends[A]))); m.shared.add(s)
            for z in (A, B): m.dist(*ends[z], ((1, s),))
        else: bad()
        return
    if t == 'TANGENT':
        if xs:
            if one[0] == 'C':                          # to a known line touching it at some height
                c, r = m.circ[one[1]]; l = m.ln(H, m.pv[c][1] + m.sv[r], True); m.fixL(l)
                m.distL(c, l, ((1, r),))
            elif one[0] == 'L':
                x, y = m.pv[ends[one][0]]; q = m.pt(x + 1, y + 1); m.fixP(q); m.distL(q, one[1])
            else: bad()
        elif k in (('C', 'L'), ('C', 'C')): m.tangent(A, B)
        else: bad()
        return
    if t == 'MIDPOINT':
        a, b, c = loc.get('localEntity1'), loc.get('localEntity2'), loc.get('localMidpoint')
        if xs and not c:
            z = a or b
            if z[0] == 'L' and (z in ends):
                u, v = ends[z]; q = m.pt((m.pv[u][0] + m.pv[v][0]) / 2, (m.pv[u][1] + m.pv[v][1]) / 2)
                m.fixP(q); m.mid(q, u, v)
            else: m.fixP(cen(m, z))
            return
        if c is None:
            if not (a and b): raise Skip('dangling')
            if a[0] != 'P': a, b = b, a
            if a[0] != 'P' or b not in ends or b[0] != 'L': bad()
            m.mid(a[1], *ends[b])
        elif xs:
            z = a or b
            if not z: m.fixP(c[1]); return
            x, y = m.pv[cen(m, z)]; u, v = m.pv[c[1]]; q = m.pt(2 * u - x, 2 * v - y); m.fixP(q)
            m.mid(c[1], cen(m, z), q)
        else: m.mid(cen(m, c), cen(m, a), cen(m, b))
        return
    if t == 'MIRROR':
        x = loc.get('localMirror')
        if x and x[0] != 'L': bad()
        if not (A and B): bad()
        copies.append((A, B, x[1] if x else None)); return
    if t in ('DISTANCE', 'CENTERLINE_DIMENSION'):
        d = p.get('direction')
        if d in ('HORIZONTAL', 'VERTICAL') and t == 'DISTANCE':
            th = V if d == 'HORIZONTAL' else H
            def carrier(z):
                if z[0] == 'L' and abs(math.sin(m.lv[z[1]][0] - th)) < 1e-6: return z[1]
                q = cen(m, z); l = m.at(q, th); m.on(q, l); m.direc(l); return l
            if xs:
                q = one
                l = carrier(q); u, w = m.lv[l]; e = m.ln(u, w + 1e-2, True); m.fixL(e); m.gap(l, e); return
            m.gap(carrier(A), carrier(B)); return
        if xs:
            if one[0] == 'L':
                if 'alignment' in p:
                    u, w = m.lv[one[1]]; e = m.ln(u, w + 1e-2, True); m.fixL(e); m.direc(one[1]); m.gap(one[1], e)
                else:
                    x, y = m.pv[ends[one][0]]; q = m.pt(x + 1, y + 1); m.fixP(q); m.distL(q, one[1])
            else:
                c = cen(m, one); x, y = m.pv[c]; v = metres(p.get('length'))
                if 'halfSpace0' in p or 'halfSpace1' in p:
                    vert = v is not None and abs(abs(x) - v) < 1e-7 and abs(abs(y) - v) > 1e-7
                    e = m.at(m.pt(x + 1e-2, y + 1e-2), V if vert else H); m.fixL(e); m.kP.add(len(m.pv) - 1)
                    m.distL(c, e)
                else:
                    q = m.pt(0, 0) if math.hypot(x, y) > TOL else m.pt(1, 1); m.fixP(q); m.dist(c, q)
            return
        a, b = two()
        if k == ('L', 'L'):
            if a[1] == b[1] or abs(math.sin(m.lv[a[1]][0] - m.lv[b[1]][0])) > 1e-6: bad()
            m.need = getattr(m, 'need', []) + [(a[1], b[1])]     # parallel, if nothing else says so
            m.gap(a[1], b[1])
        elif k == ('L', 'P'): m.distL(b[1], a[1])
        elif k == ('P', 'P'): m.dist(a[1], b[1])
        elif k == ('C', 'P') or k == ('C', 'C'):
            c, e = cen(m, a), cen(m, b)
            if math.dist(m.pv[c], m.pv[e]) > 1e-7: bad()        # rim distances: reading not certain
            if k == ('C', 'P'): bad()
            r, q = m.circ[a[1]][1], m.circ[b[1]][1]
            if m.sv[r] < m.sv[q]: r, q = q, r
            g = m.sc(m.sv[r] - m.sv[q]); m.dimS(g); m.lin(((1, r), (-1, q), (-1, g)))
        else: bad()
        return
    if t == 'OFFSET':
        def off(z, w):
            """The offset distance of a pair as a scalar."""
            if z is None:                              # from an external curve
                if w[0] == 'L':
                    u, d = m.lv[w[1]]; e = m.ln(u, d + 1e-2, True); m.fixL(e); m.direc(w[1])
                    s = m.sc(1e-2); m.gap(w[1], e, ((1, s),)); return s
                if w[0] == 'C':
                    c, r = m.circ[w[1]]; m.fixP(c); m.shared.add(r); return r
                bad()
            if z[0] != w[0] or z[0] == 'P': bad()
            if z[0] == 'L':
                if abs(math.sin(m.lv[z[1]][0] - m.lv[w[1]][0])) > 1e-6: bad()
                m.need = getattr(m, 'need', []) + [(z[1], w[1])]
                f = abs(gapv(m, z[1], w[1])); s = m.sc(f); m.gap(z[1], w[1], ((1, s),)); return s
            (c, r), (d, q) = m.circ[z[1]], m.circ[w[1]]
            if math.dist(m.pv[c], m.pv[d]) > 1e-7: bad()
            m.cc = getattr(m, 'cc', []) + [(c, d)]
            if m.sv[r] < m.sv[q]: r, q = q, r
            s = m.sc(m.sv[r] - m.sv[q]); m.lin(((1, r), (-1, q), (-1, s))); return s
        done = m.__dict__.setdefault('off', {})
        def once(z, w):
            if (z, w) not in done or z is None: done[z, w] = off(z, w)
            return done[z, w]
        w1, w2 = loc.get('localOffset'), loc.get('localSecondOffset')
        if not w1: raise Skip('dangling')
        two_ = 'localSecondOffset' in p
        s1 = once(loc.get('localMaster'), w1)
        if two_:
            if xs and (w1[0] == 'C' or w2[0] == 'C'): return     # radius against distance: unknown sign
            s2 = once(B, w2)
            if s1 != s2: m.eqS(s1, s2)
        return
    if t in ('CIRCULAR_PATTERN', 'LINEAR_PATTERN'): pattern(m, t, p, loc, copies); return
    bad()


def metres(e):
    try:
        a, u = str(e).replace('*', ' ').split()
        return abs(float(a)) * {'mm': 1e-3, 'cm': 1e-2, 'm': 1, 'in': .0254, 'inch': .0254, 'millimeter': 1e-3,
                                'meter': 1, 'ft': .3048, 'centimeter': 1e-2}[u]
    except (ValueError, KeyError): return None


def bad(): raise Skip('relation')


def gapv(m, a, b):
    (t, d), (u, h) = m.lv[a], m.lv[b]; return d - h * (1 if math.cos(t - u) > 0 else -1)


def reflect_axis(m, a, b):
    """A known mirror line, as the perpendicular bisector of a pair."""
    (x, y), (u, v) = m.pv[a], m.pv[b]
    if math.dist((x, y), (u, v)) < TOL: return None
    l = m.at(m.pt((x + u) / 2, (y + v) / 2), math.atan2(v - y, u - x) + math.pi / 2)
    m.fixL(l); m.kP.add(len(m.pv) - 1); return l


def inc_pairs(m):
    s = {}
    for i, (k, a, e, dv) in enumerate(m.rel):
        if k in ('on', 'onc') and not dv: s[k, a] = i
    return s


def mirrored(m, copies):
    """Mirror: a tool mirrors a curve and its ends, so the copy's ends lie on it already."""
    for a, b in getattr(m, 'need', []):
        u = same(m)
        if u.f(a) != u.f(b): m.angle(a, b)
    for c, d in getattr(m, 'cc', []):
        if m.P.f(c) != m.P.f(d): m.coincide(c, d)
    if not copies: return
    # several external mirrors look alike: take for each pair a known axis that fits it
    axes = []
    def fits(l, A, B):
        t, d = m.lv[l]; n = (-math.sin(t), math.cos(t))
        def r(p): h = n[0] * p[0] + n[1] * p[1] - d; return (p[0] - 2 * h * n[0], p[1] - 2 * h * n[1])
        if A[0] == 'L':
            q = [r((-math.sin(u) * w + z * math.cos(u), math.cos(u) * w + z * math.sin(u)))
                 for u, w in [m.lv[A[1]]] for z in (0, .05)]
            u, w = m.lv[B[1]]; return all(abs(m._n(u, *x) - w) < 1e-7 for x in q)
        return math.dist(r(m.pv[cen(m, A)]), m.pv[cen(m, B)]) < 1e-7
    for A, B, x in copies:
        if x is None and A[0] != 'L' and not any(fits(l, A, B) for l in axes):
            l = reflect_axis(m, cen(m, A), cen(m, B))
            if l is not None: axes.append(l)
    pts = {}; done = []
    for A, B, x in copies:
        if A[0] != B[0]: bad()
        if x is None:
            x = next((l for l in axes if fits(l, A, B)), None)
            if x is None: bad()
        done.append((A, B, x))
        if A[0] != 'L': pts.setdefault((cen(m, A), cen(m, B), x), 0)
    copies = done
    for a, b, x in pts: m.sym(a, b, x)
    img = {(b, x): a for a, b, x in pts}
    for A, B, x in copies:
        if A[0] == 'L': m.symL(A[1], B[1], x)
        if A[0] == 'C': m.eqS(m.circ[A[1]][1], m.circ[B[1]][1])
        if A[0] != 'P': implied(m, A, B, {b: a for (b, y), a in img.items() if y == x})


def implied(m, A, B, img):
    k = 'on' if A[0] == 'L' else 'onc'; inc = inc_pairs(m)
    for (kk, (p, c)), i in inc.items():
        if kk == k and c == B[1] and p in img and (k, (img[p], A[1])) in inc:
            r = m.rel[i]; m.rel[i] = (r[0], r[1], r[2], True)


def same(m):
    from model import UF
    u = UF(); [u.add() for _ in m.lv]; z = u.add()
    for i in range(len(m.lv)): u.u(i, m.L.f(i))
    for k, a, e, dv in m.rel:
        if k == 'dir': u.u(a[0], z)
        if k == 'ang': u.u(a[0], a[1])
    for l in m.kL: u.u(l, z)
    return u


def pattern(m, t, p, loc, copies):
    inst = {}
    for k, z in loc.items():
        if 'Instance' in k: i = tuple(map(int, k.replace('localInstance', '').split(','))); inst[i] = z
    ents = {i[0] for i in inst}
    if t == 'CIRCULAR_PATTERN':
        c = loc.get('localPivot')
        n = metres_n(p.get('patternc1'))
        if not c or not n or p.get('openPattern'): bad()
        fr = (cen(m, c),)
    else:
        d = [loc.get('localDirection1'), loc.get('localDirection2')]
        if not d[0]: bad()
        fr = ()
    cen_listed = {z for z in inst.values()}
    m.rot = 1
    if fr:                                            # the sense of the pattern, from its points
        for i, z in inst.items():
            o = inst.get((i[0], 0))
            if o and z[0] != 'L' and i[1] == 1 and n > 2 and math.dist(m.pv[cen(m, o)], m.pv[fr[0]]) > TOL:
                best_rot(m, o, z, fr[0], n, 1); break
    pairs = []
    for i, z in inst.items():
        o = inst.get((i[0],) + (0,) * (len(i) - 1))
        if o is None or not any(i[1:]): continue
        if o[0] != z[0]: bad()
        if t == 'CIRCULAR_PATTERN': T = ('rot', best_rot(m, o, z, fr[0], n, i[1])); f = fr
        else:
            f = m.__dict__.setdefault('dirs', {}); T, f = trans(m, d, i[1:], o, z)
        pairs.append((o, z, f, T))
    img = {}
    for o, z, f, T in pairs:
        a, b = (o[1], z[1]) if o[0] != 'C' else (m.circ[o[1]][0], m.circ[z[1]][0])
        if o[0] == 'L': m.add('cpL', (a, b, f, T))
        elif (b, T) not in img: m.add('cpP', (a, b, f, T)); img[b, T] = a
        if o[0] == 'C': m.eqS(m.circ[o[1]][1], m.circ[z[1]][1])
    for o, z, f, T in pairs:
        if o[0] != 'P': implied(m, o, z, {b: a for (b, y), a in img.items() if y == T})


def metres_n(v):
    try: return int(float(v))
    except (TypeError, ValueError): return None


def best_rot(m, o, z, c, n, i):
    if o[0] == 'L': return 2 * math.pi * i / n * m.__dict__.get('rot', 1)
    a, b = (o[1], z[1]) if o[0] == 'P' else (m.circ[o[1]][0], m.circ[z[1]][0])
    cx, cy = m.pv[c]; x, y = m.pv[a][0] - cx, m.pv[a][1] - cy; w = 2 * math.pi * i / n; e = {}
    for s in (1, -1):
        q = (cx + math.cos(w) * x - math.sin(s * w) * y, cy + math.sin(s * w) * x + math.cos(w) * y)
        e[s] = math.dist(q, m.pv[b])
    if i == 1: m.rot = min(e, key=e.get)
    return m.rot * w


def trans(m, d, ij, o, z):
    f = []; T = ['tr']
    for k, i in enumerate(ij):
        if d[k] and d[k][0] == 'L' and i:
            pts = [a[0] for kk, a, e, dv in m.rel if kk == 'on' and a[1] == d[k][1]][:2]
            f += pts; T.append(i)
        elif i: bad()
    return tuple(T), tuple(f)
