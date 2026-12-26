"""FreeCAD sketches.  python3 -I freecad.py DIR OUT.jsonl extracts them; build() makes a Model."""
import json, math, random, sys, zipfile
import xml.etree.ElementTree as ET
from pathlib import Path
import os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from model import Model
from onshape import Skip, bad, same

H, V = 0.0, math.pi / 2
NAME = dict(enumerate('None Coincident Horizontal Vertical Parallel Tangent Distance DistanceX DistanceY Angle Perpendicular '
                      'Radius Equal PointOnObject Symmetric InternalAlignment SnellsLaw Block Diameter Weight'.split()))


def extract(root, dst):
    rng = random.Random(1); nf = ns = kept = badf = 0
    with open(dst, 'w') as out:
        for f in sorted(Path(root).rglob('*')):
            if f.suffix.lower() != '.fcstd': continue
            nf += 1
            try:
                z = zipfile.ZipFile(f)
                if z.getinfo('Document.xml').file_size > 30e6: raise ValueError
                b = z.read('Document.xml')
                if b'<!ENTITY' in b: raise ValueError
                doc = ET.fromstring(b)
            except (zipfile.BadZipFile, KeyError, ValueError, ET.ParseError): badf += 1; continue
            sk = []
            for o in doc.iter('Object'):
                ps = o.find('Properties')
                d = {p.get('name'): p for p in ps} if ps is not None else {}
                if 'Constraints' not in d or 'Geometry' not in d: continue
                es = []
                for i, g in enumerate(d['Geometry'].iter('Geometry')):
                    t = g.get('type', '').replace('Part::Geom', ''); a = {}
                    for ch in g:
                        if ch.tag in ('LineSegment', 'ArcOfCircle', 'Circle', 'GeomPoint', 'Point'):
                            a = {k: float(v) for k, v in ch.attrib.items()}
                    k = any(c.tag == 'Construction' and c.get('value') == '1' for c in g) or \
                        any(c.get('construction') == '1' or c.get('geometryModeFlags', '')[-2:] == '10' for c in g)
                    e = dict(t=t, id=i, g=dict(a, radius=a.get('Radius', 0)), k=k)
                    if t == 'LineSegment': e['a'] = 0; e['b'] = math.hypot(a['EndX'] - a['StartX'], a['EndY'] - a['StartY'])
                    es.append(e)
                cs = []
                for c in d['Constraints'].iter('Constrain'):
                    p = {k: int(float(c.get(k, -2000 if len(k) < 7 else 0))) for k in
                         ('First', 'FirstPos', 'Second', 'SecondPos', 'Third', 'ThirdPos')}
                    p['Value'] = float(c.get('Value', 0))
                    if c.get('IsDriving', '1') == '0': p['driven'] = 1
                    cs.append(dict(t=NAME.get(int(c.get('Type')), '?'), p=p))
                if es: sk.append(dict(e=es, c=cs))
            ns += len(sk)
            for s in rng.sample(sk, min(3, len(sk))): kept += 1; out.write(json.dumps(s) + '\n')
    print(json.dumps(dict(files=nf, unreadable=badf, sketches=ns, kept=kept)))


def build(s, poly=True):
    m = Model(); m.ent = []; geo = {}; m.used = []; m.entL = []
    for e in s['e']:
        g, t, i = e['g'], e['t'], e['id']
        if t == 'LineSegment':
            q = (g['StartX'], g['StartY']), (g['EndX'], g['EndY'])
            if math.dist(*q) < 1e-7: raise Skip('degenerate')
            a, b = m.pt(*q[0]), m.pt(*q[1]); l = m.seg(a, b); geo[i] = ('L', l, a, b); m.entL.append(l)
            m.ent.append(('Line', e['k']))
        elif t in ('Circle', 'ArcOfCircle'):
            c = m.pt(g['CenterX'], g['CenterY']); r = g['Radius']
            if r < 1e-7: raise Skip('degenerate')
            if t == 'Circle': geo[i] = ('C', m.circle(c, r), None, None); m.ent.append(('Circle', e['k']))
            else:
                w = g.get('AngleXU', 0); sg = -1 if g.get('NormalZ', 1) < 0 else 1
                q = [m.pt(g['CenterX'] + r * math.cos(w + sg * u), g['CenterY'] + r * math.sin(w + sg * u))
                     for u in (g['StartAngle'], g['EndAngle'])]
                if sg < 0: q = q[::-1]
                geo[i] = ('C', m.arc(c, r, *q), *q); m.ent.append(('Arc', e['k']))
        elif t == 'Point':
            geo[i] = ('P', m.pt(g['X'], g['Y']), None, None); m.ent.append(('Point', e['k']))
        else: m.flags.add('spline'); m.ent.append((t, e['k']))
    if 'spline' in m.flags or not m.ent: return m
    o = m.pt(0., 0.); m.fixP(o); hx = m.ln(H, 0.); vx = m.ln(V, 0.); m.fixL(hx); m.fixL(vx)
    axes = {-1: ('L', hx, o, None), -2: ('L', vx, o, None)}

    def P(i, pos, near=None):
        if i in axes and pos == 1: return o
        if i <= -3:                                    # external: known, at the place its partner has
            if near is None: raise Skip('dangling')
            q = m.pt(*near); m.fixP(q); return q
        z = geo.get(i)
        if z is None: raise Skip('dangling')
        if z[0] == 'P': return z[1]
        q = m.circ[z[1]][0] if pos == 3 and z[0] == 'C' else {1: z[2], 2: z[3]}.get(pos)
        if q is None: raise Skip('dangling')
        return q
    def crv(i): return axes.get(i) or geo.get(i)

    def rel(t, p):
        a, ap, b, bp, c, cp = (p[k] for k in ('First', 'FirstPos', 'Second', 'SecondPos', 'Third', 'ThirdPos'))
        A, B = crv(a), crv(b); two = b != -2000
        if a <= -3 and b > -3 and t not in ('Symmetric',): a, ap, A, b, bp, B = b, bp, B, a, ap, A
        if a <= -3: raise Skip('external')             # both, or alone
        ext = two and b <= -3
        if t in ('InternalAlignment', 'SnellsLaw', 'Weight', '?', 'None'): bad()
        if t == 'Block':
            m.fixL(A[1]) if A[0] == 'L' else m.fixP(A[1] if A[0] == 'P' else m.circ[A[1]][0])
            if A[0] == 'C': m.fixS(m.circ[A[1]][1])
            for q in A[2:]:
                if q is not None: m.fixP(q)
            return
        if t == 'Coincident':
            q = P(a, ap); m.coincide(q, P(b, bp, m.pv[q])); return
        if t in ('Horizontal', 'Vertical'):
            th = H if t[0] == 'H' else V
            if not two or ap == 0: m.direc(A[1]) if A[0] == 'L' else bad()
            else: q = P(a, ap); m.aligned(q, P(b, bp, m.pv[q]), th)
            return
        if t == 'PointOnObject':
            q = P(a, ap)
            if ext: l = m.at(q, H); m.fixL(l); m.on(q, l)
            elif B[0] == 'L': m.on(q, B[1])
            elif B[0] == 'C': m.onc(q, B[1])
            else: bad()
            return
        if t in ('Radius', 'Diameter'):
            if A[0] != 'C': bad()
            m.dimS(m.circ[A[1]][1]); return
        if t == 'Equal':
            if ext:
                m.dist(A[2], A[3]) if A[0] == 'L' else m.dimS(m.circ[A[1]][1])
            elif A[0] == B[0] == 'C': m.eqS(m.circ[A[1]][1], m.circ[B[1]][1])
            elif A[0] == B[0] == 'L' and None not in A + B:
                u = m.sc(math.dist(m.pv[A[2]], m.pv[A[3]])); m.shared.add(u)
                for z in (A, B): m.dist(z[2], z[3], ((1, u),))
            else: bad()
            return
        if t == 'Symmetric':
            if a <= -3 or b <= -3: raise Skip('external')
            x, y = P(a, ap), P(b, bp)
            if cp: m.mid(P(c, cp, tuple((m.pv[x][j] + m.pv[y][j]) / 2 for j in (0, 1))), x, y)
            elif c <= -3:
                th = math.atan2(m.pv[y][1] - m.pv[x][1], m.pv[y][0] - m.pv[x][0]) + V
                l = m.at(m.pt((m.pv[x][0] + m.pv[y][0]) / 2, (m.pv[x][1] + m.pv[y][1]) / 2), th)
                m.kP.add(len(m.pv) - 1); m.fixL(l); m.sym(x, y, l)
            else:
                C = crv(c)
                m.sym(x, y, C[1]) if C and C[0] == 'L' else bad()
            return
        if t in ('DistanceX', 'DistanceY'):
            th = V if t[-1] == 'X' else H
            if two: x = P(a, ap); y = P(b, bp, tuple(z + 1 for z in m.pv[x]))
            elif ap == 0 and A[0] == 'L': x, y = A[2:]
            else: x, y = o, P(a, ap)
            j = 0 if t[-1] == 'X' else 1
            if abs(m.pv[x][j] - m.pv[y][j]) < 1e-7 * max(1, abs(m.pv[x][j])): m.aligned(x, y, th); return
            l, k = m.at(x, th), m.at(y, th)
            for q, w in ((x, l), (y, k)): m.on(q, w); m.direc(w)
            m.gap(l, k); return
        if t == 'Distance':
            if not two: m.dist(A[2], A[3]) if A[0] == 'L' and ap == 0 else bad()
            elif ap and bp: x = P(a, ap); m.dist(x, P(b, bp, tuple(z + 1 for z in m.pv[x])))
            elif ext: bad()
            else:
                if not ap: a, ap, A, b, bp, B = b, bp, B, a, ap, A
                if not ap or B[0] != 'L': bad()
                m.distL(P(a, ap), B[1])
            return
        if t in ('Parallel', 'Perpendicular', 'Angle', 'Tangent') and ap and bp and not ext:
            m.coincide(P(a, ap), P(b, bp))             # end to end also joins the ends
        if t == 'Angle' and not two: m.direc(A[1]) if A[0] == 'L' else bad(); return
        if t in ('Parallel', 'Perpendicular', 'Angle'):
            if ext: m.direc(A[1]) if A[0] == 'L' else bad(); return
            if A[0] == B[0] == 'L': m.angle(A[1], B[1])
            elif t == 'Perpendicular' and {A[0], B[0]} == {'L', 'C'}:
                if A[0] == 'C': A, B = B, A
                m.on(m.circ[B[1]][0], A[1])
            else: bad()
            return
        if t == 'Tangent':
            if ext:
                if A[0] != 'C': bad()
                q, r = m.circ[A[1]]; l = m.ln(H, m.pv[q][1] + m.sv[r], True); m.fixL(l); m.distL(q, l, ((1, r),))
            elif 'C' in (A[0], B[0]) and 'P' not in (A[0], B[0]): m.tangent(A[:2], B[:2])
            elif A[0] == B[0] == 'L': m.collinear(A[1], B[1])
            else: bad()
            return
        bad()
    for c in s['c']:
        p = c['p']
        if 'driven' in p: m.used.append(('driven', c['t'])); continue
        m.used.append((c['t'], 'ext' if min(p['First'], *(z for z in (p['Second'], p['Third'], 0) if z != -2000)) <= -3 else 'local'))
        rel(c['t'], p)
    if poly: polygons(m, [(c['p']['First'], c['p']['Second']) for c in s['c']
                          if c['t'] == 'Equal' and 'driven' not in c['p']], geo)
    return m.finish()


def polygons(m, eq, geo):
    """FreeCAD's polygon tool: a ring of equal segments with every corner on one circle.  It says
    'regular' by equal chords only, so name the rotation that they amount to (a derived relation)."""
    from model import UF
    ids = [i for i, z in geo.items() if z[0] == 'L']; u = UF(); at = {i: u.add() for i in ids}
    for a, b in eq:
        if a in at and b in at: u.u(at[a], at[b])
    onc = {}
    for k, a, e, dv in m.rel:
        if k == 'onc': onc.setdefault(a[1], set()).add(m.P.f(a[0]))
    grp = {}
    for i in ids: grp.setdefault(u.f(at[i]), []).append(i)
    for g in grp.values():
        for k, pts in onc.items():
            nb = {}
            for i in g:
                p, q = m.P.f(geo[i][2]), m.P.f(geo[i][3])
                if p in pts and q in pts and p != q: nb.setdefault(p, []).append((q, i)); nb.setdefault(q, []).append((p, i))
            if len(nb) < 3 or any(len(v) != 2 for v in nb.values()): continue
            p0 = min(nb); ring = [p0]; ls = []; prev = None
            while True:
                q, i = next((q, i) for q, i in nb[ring[-1]] if i != prev)
                ls.append(geo[i][1]); prev = i
                if q == p0: break
                ring.append(q)
            n = len(ring)
            if n != len(nb): continue
            c = m.circ[k][0]; (x, y), a, b = m.pv[c], m.pv[ring[0]], m.pv[ring[1]]
            w = math.copysign(2 * math.pi / n, (a[0] - x) * (b[1] - y) - (a[1] - y) * (b[0] - x))
            for j in range(1, n):
                m.add('cpP', (ring[0], ring[j], (c,), ('rot', j * w)), (), True)
                m.add('cpL', (ls[0], ls[j], (c,), ('rot', j * w)), (), True)
            m.flags.add('polygon'); return


if __name__ == '__main__': extract(sys.argv[1], sys.argv[2])
