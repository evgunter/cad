"""Prisms (1 deep in y) with one side a piece of one spline, as STEP, with the volumes by shapely.
usage: prisms.py OUTDIR. Writes NAME_a.step, NAME_b.step, NAME.want (union common a-less-b b-less-a)."""
import sys, os
import numpy as np
from shapely.geometry import Polygon

def basis_eval(k, p, c, w, t):
    n = len(c); s = p
    while s + 1 < n and t >= k[s + 1]: s += 1
    d = [np.array([w[i]*c[i][0], w[i]*c[i][1], w[i]]) for i in range(s-p, s+1)]
    for r in range(1, p+1):
        for j in range(p, r-1, -1):
            i = j + s - p
            a = (t - k[i]) / (k[i+p-r+1] - k[i])
            d[j] = (1-a)*d[j-1] + a*d[j]
    return d[p][:2] / d[p][2]

class Net:
    def __init__(s, c, p, k=None, w=None):
        s.c, s.p = [tuple(map(float, q)) for q in c], p
        n = len(c)
        s.k = k or [0.]*(p+1) + [i/(n-p) for i in range(1, n-p)] + [1.]*(p+1)
        s.w = w or [1.]*n
    def at(s, t): return basis_eval(s.k, s.p, s.c, s.w, t)

def step(net, u0, u1, rest, lean=0., size=1.):
    """The loop: the net from u0 to u1, then the straight points `rest`; either way round."""
    o, n = [], [100]
    def put(t):
        n[0] += 1; o.append(f"#{n[0]} = {t};"); return n[0]
    f = lambda x: repr(float(x))
    pt = lambda x, y, z: put(f"CARTESIAN_POINT('',({f(size*(x+lean*y))},{f(size*y)},{f(size*z)}))")
    def dr(x, y, z):
        d = np.array([x, y, z]); d = d / np.linalg.norm(d)
        return put(f"DIRECTION('',({f(d[0])},{f(d[1])},{f(d[2])}))")
    line = lambda a, d: put(f"LINE('',#{pt(*a)},#{put(f'VECTOR({chr(39)*2},#{dr(*d)},1.)')})")
    pts = [tuple(net.at(u0)), tuple(net.at(u1))] + [tuple(map(float, q)) for q in rest]
    pts = [p for i, p in enumerate(pts) if i < 2 or np.hypot(*np.subtract(p, pts[i-1])) > 1e-9]
    ts = np.linspace(u0, u1, 40001)
    prof = [tuple(net.at(t)) for t in ts] + pts[2:]
    area = Polygon(prof).exterior
    ccw = area.is_ccw
    m = len(pts)
    mult = {}
    for x in net.k: mult[x] = mult.get(x, 0) + 1
    ks = sorted(mult)
    kl, ml = ",".join(f(x) for x in ks), ",".join(str(mult[x]) for x in ks)
    N, rat = len(net.c), any(x != 1. for x in net.w)
    V = [[put(f"VERTEX_POINT('',#{pt(x, y, z)})") for x, z in pts] for y in (-.5, .5)]
    def curve(y):
        q = ",".join(f"#{pt(x, y, z)}" for x, z in net.c)
        if not rat:
            return put(f"B_SPLINE_CURVE_WITH_KNOTS('',{net.p},({q}),.UNSPECIFIED.,.F.,.F.,({ml}),({kl}),.UNSPECIFIED.)")
        w = ",".join(map(f, net.w))
        return put(f"( BOUNDED_CURVE() B_SPLINE_CURVE({net.p},({q}),.UNSPECIFIED.,.F.,.F.) B_SPLINE_CURVE_WITH_KNOTS(({ml}),({kl}),.UNSPECIFIED.) CURVE() GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE(({w})) REPRESENTATION_ITEM('') )")
    E = []
    for s, y in enumerate((-.5, .5)):
        row = []
        for i in range(m):
            a, b = pts[i], pts[(i+1) % m]
            if i == 0: g = curve(y)
            else:
                d = np.subtract(b, a); d = d / np.hypot(*d); g = line((a[0], y, a[1]), (d[0], 0., d[1]))
            row.append(put(f"EDGE_CURVE('',#{V[s][i]},#{V[s][(i+1)%m]},#{g},.T.)"))
        E.append(row)
    up = [put(f"EDGE_CURVE('',#{V[0][i]},#{V[1][i]},#{line((pts[i][0], -.5, pts[i][1]), (lean, 1., 0.))},.T.)") for i in range(m)]
    T = lambda b: ".T." if b else ".F."
    def loop(es):
        q = ",".join(f"#{put(f'ORIENTED_EDGE({chr(39)*2},*,*,#{e},{T(s)})')}" for e, s in es)
        return put(f"FACE_OUTER_BOUND('',#{put(f'EDGE_LOOP({chr(39)*2},({q}))')},.T.)")
    def plane(p, nrm, x):
        return put(f"PLANE('',#{put(f'AXIS2_PLACEMENT_3D({chr(39)*2},#{pt(*p)},#{dr(*nrm)},#{dr(*x)})')})")
    F = []
    for s, y in enumerate((-.5, .5)):
        fwd = (s == 0) == ccw
        es = [(e, True) for e in E[s]] if fwd else [(e, False) for e in reversed(E[s])]
        F.append(put(f"ADVANCED_FACE('',(#{loop(es)}),#{plane((0., y, 0.), (0., -1. if s == 0 else 1., 0.), (1., 0., 0.))},.T.)"))
    for i in range(m):
        j = (i+1) % m
        es = [(E[0][i], False), (up[i], True), (E[1][i], True), (up[j], False)]
        if not ccw: es = [(e, not s) for e, s in reversed(es)]
        if i == 0:
            q = [(pt(x, -.5, z), pt(x, .5, z)) for x, z in net.c]
            q = ",".join(f"(#{a},#{b})" for a, b in q)
            if rat:
                w = ",".join(f"({f(x)},{f(x)})" for x in net.w)
                g = put(f"( BOUNDED_SURFACE() B_SPLINE_SURFACE({net.p},1,({q}),.UNSPECIFIED.,.F.,.F.,.F.) B_SPLINE_SURFACE_WITH_KNOTS(({ml}),(2,2),({kl}),(0.,1.),.UNSPECIFIED.) GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_SURFACE(({w})) REPRESENTATION_ITEM('') SURFACE() )")
            else:
                g = put(f"B_SPLINE_SURFACE_WITH_KNOTS('',{net.p},1,({q}),.UNSPECIFIED.,.F.,.F.,.F.,({ml}),(2,2),({kl}),(0.,1.),.UNSPECIFIED.)")
            # S_u x S_v = (dx,0,dz) x (0,1,0) = (-dz, 0, dx): inward of a ccw loop.
            F.append(put(f"ADVANCED_FACE('',(#{loop(es)}),#{g},{T(not ccw)})"))
        else:
            d = np.subtract(pts[j], pts[i]); d = d / np.hypot(*d)
            nrm = (d[1], -lean*d[1], -d[0]) if ccw else (-d[1], lean*d[1], d[0])
            F.append(put(f"ADVANCED_FACE('',(#{loop(es)}),#{plane((pts[i][0], 0., pts[i][1]), nrm, (lean, 1., 0.))},.T.)"))
    sol = put(f"MANIFOLD_SOLID_BREP('',#{put('CLOSED_SHELL(' + chr(39)*2 + ',(' + ','.join(f'#{x}' for x in F) + '))')})")
    l = put("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($,.METRE.) )"); a = put("( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) )"); st = put("( NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT() )")
    u = put(f"UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-09),#{l},'distance_accuracy_value','confusion accuracy')")
    cx = put(f"( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{u})) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{l},#{a},#{st})) REPRESENTATION_CONTEXT('','') )")
    rep = put(f"ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{sol}),#{cx})")
    ac = put("APPLICATION_CONTEXT('core data for automotive mechanical design processes')")
    pr = put(f"PRODUCT('a','a','',(#{put(f'PRODUCT_CONTEXT({chr(39)*2},#{ac},{chr(39)}mechanical{chr(39)})')}))")
    pd = put(f"PRODUCT_DEFINITION('design','',#{put(f'PRODUCT_DEFINITION_FORMATION({chr(39)*2},{chr(39)*2},#{pr})')},#{put(f'PRODUCT_DEFINITION_CONTEXT({chr(39)}part definition{chr(39)},#{ac},{chr(39)}design{chr(39)})')})")
    put(f"SHAPE_DEFINITION_REPRESENTATION(#{put(f'PRODUCT_DEFINITION_SHAPE({chr(39)*2},{chr(39)*2},#{pd})')},#{rep})")
    poly = Polygon(prof)
    if not poly.is_valid: print("   profile not valid")
    return ("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\nFILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'));\nENDSEC;\nDATA;\n" + "\n".join(o) + "\nENDSEC;\nEND-ISO-10303-21;\n"), poly

out = sys.argv[1]; os.makedirs(out, exist_ok=True)
def pose(name, net, a, b, **how):
    (ta, pa), (tb, pb) = step(net, *a, **how), step(net, *b, **how)
    if not (pa.is_valid and pb.is_valid): print("SKIPPED", name, pa.is_valid, pb.is_valid); return
    open(f"{out}/{name}_a.step", "w").write(ta); open(f"{out}/{name}_b.step", "w").write(tb)
    w = [pa.union(pb).area, pa.intersection(pb).area, pa.difference(pb).area, pb.difference(pa).area]
    w = [x * how.get('size', 1.)**3 for x in w]
    open(f"{out}/{name}.want", "w").write(" ".join(map(repr, w)))
    print(name, pa.area, pb.area, w)

# A crossing loop: the two legs' walls cross; materials opposed.
loop = Net([(0,0),(0.5,1),(2.2,3),(-1.2,3),(0.5,1),(1,0)], 3)
loop = Net([(0,0),(2,1),(-1,1),(1,0)], 3)
pose("loop", loop, (0.05, 0.4, []), (0.6, 0.95, [(-.5, 0.1), (-.5, .8)]))
# A crease (a knot of full multiplicity): V, a's side left of it, b's right, materials overlapping.
def vee(d):  # out along +x to the origin, then away at an angle
    return Net([(-1,0),(-.5,0),(0,0),(.5*np.cos(d),.5*np.sin(d)),(np.cos(d),np.sin(d))], 2, [0.,0.,0.,.5,.5,1.,1.,1.])
for name, d in [("crease up", 1.2), ("crease down", -1.2), ("crease back", 2.6)]:
    n = vee(d); e = (np.cos(d), np.sin(d)); q = (-np.sin(d), np.cos(d))
    # a: above the left half; b: on the other side of the right half.
    pose(name + " opposed", n, (0., .5, [(0.8, 0.9), (-1., 1.)]), (.5, 1., [(e[0]-.9*q[0], e[1]-.9*q[1]), (-.9*q[0]-.5*e[0], -.9*q[1]-.5*e[1])]))
    pose(name + " inside", n, (0.1, .4, [(-.3, 1.), (-1., 1.)]), (.6, .9, [(.9*e[0]-.3*q[0], .9*e[1]-.3*q[1]), (.1*e[0]-.3*q[0], .1*e[1]-.3*q[1])]))
# A teardrop: closed, with a crease at its seam. a inside it at the start, b outside it at the end.
tear = Net([(0,0),(2,1),(-2,1),(0,0)], 3)
pose("tear seam", tear, (0., .3, [(-.3, .05)]), (.7, 1., [(-1., -.3), (-1.2, .8)]))
pose("tear seam inside", tear, (0., .3, [(.1, .3)]), (.7, 1., [(-1., -.3), (-1.2, .8)]))
pose("tear apart", tear, (.1, .4, [(0.0, .5)]), (.6, .9, [(-1.4, -.1), (-1.4, .9)]))
# A round smooth closed net, a inside, b outside, over the seam and beside it.
r = [(1,0),(1,1),(0,1),(-1,1),(-1,0),(-1,-1),(0,-1),(1,-1),(1,0)]; h = 2**-.5
ring = Net(r, 2, [0.,0.,0.,.25,.25,.5,.5,.75,.75,1.,1.,1.], [1.,h,1.,h,1.,h,1.,h,1.])
pose("ring seam", ring, (0., .2, [(0., 0.)]), (.75, 1., [(2., 0.), (2., -2.), (0., -2.)]))
pose("ring same", ring, (0.05, .2, [(0., 0.)]), (.0, .25, [(0., 2.), (2., 2.), (2., 0.)]))
# A lapped net: two far parts, 0.4 apart, of a net that crosses itself elsewhere.
lap = Net([(1.2*(1+.4*i/16)*np.cos(np.pi*i/4), (1.2*(1+.4*i/16))*np.sin(np.pi*i/4)) for i in range(16)] + [(0.2, -1.2), (0.0, 1.0)], 3)
pose("lapped", lap, (0.02, .1, [(0., 0.)]), (.5, .58, [(3., 3.)]))
# A U, its legs' walls 0.5 apart: a in the slot fills it, b is the bar outside.
u = Net([(-.25,0),(-.25,1),(-.25,2),(.25,2),(.25,1),(.25,0)], 2)
pose("u", u, (0., 1., []), (0., 1., [(1.,0.),(1.,3.),(-1.,3.),(-1.,0.)]))
pose("u legs", u, (0.05, .2, [(.0, .5)]), (.8, .95, [(1., .1), (1., 1.)]))
pose("u leg other leg overlap", u, (0.05, .2, [(.6, .5)]), (.8, .95, [(1., .1), (1., 1.)]))

# One body in two, put back: a wall with a corner of 90 and 60 degrees; walls that lean.
bow = Net([(0,0),(.5,.3),(1,.3),(1.5,0)], 3)
for deg in (60, 75, 90, 110):
    d = np.radians(deg); n = vee(d)
    m = (np.cos((d+np.pi)/2), np.sin((d+np.pi)/2)); c = (.9*m[0]/abs(np.sin((np.pi-d)/2)), .9*m[1]/abs(np.sin((np.pi-d)/2)))
    pose(f"corner {deg}", n, (0.05, .5, [c, (-.9, c[1])]), (.5, .95, [(.9*np.cos(d)-.3*np.sin(d)*3, .9*np.sin(d)+.9*np.cos(d)), c]))
    pose(f"flat of corner {deg}", n, (0.05, .2, [(-.6, .5), (-.9, .5)]), (0.2, .45, [(-.1, .3), (-.6, .5)]))
for lean in (0., 1., 2., 2.6, 4.):
    p = tuple(bow.at(.45))
    pose(f"lean {lean}", bow, (0., .45, [(p[0], 1.), (0., 1.)]), (.45, 1., [(1.5, 1.), (p[0], 1.)]), lean=lean)
for size in (1., 10., 100., 1000.):
    pose(f"ring {size}", ring, (0., .25, [(0., 0.)]), (.25, 1., [(0., 0.)]), size=size)
for lean in (0., 2., 2.6, 4.):
    pose(f"whole {lean}", bow, (0., 1., [(1.5, 1.), (0., 1.)]), (0., 1., [(1.5, 1.), (0., 1.)]), lean=lean)
