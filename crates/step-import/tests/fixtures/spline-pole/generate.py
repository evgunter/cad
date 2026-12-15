#!/usr/bin/env python3
"""Hand-authored AP214 fixture: a dome whose wall is a full revolution of a
cubic profile that ends on the axis, stated as two rational B-spline
half-bands that meet at the pole.

    dome.step  the profile, in (rho, z), is one cubic Bezier span from the
               rim (1, 0) to the pole (0, 1) through (1.2, 0.5) and
               (0.6, 1), level where it meets the axis, so the dome is
               smooth at its pole and no analytic kind. Each half-band is
               degree 2 in u (two quarter-circle spans joined at a double
               knot) and degree 3 in v; its v-high row is the pole, one
               stored point, and the file states no edge there. The two
               meridians are B-spline curves from the rim to the pole, and
               the floor is a plane disc bounded by two CIRCLE arcs.

    dome30.step  the same dome turned 30 degrees about z: every point and
               direction is rotated before it is written, so its meridians
               lie at 30 and 210 degrees and its knot-line meridians at 120
               and 300, and their stored control points are one plane only
               to rounding.

Regenerate with `python3 generate.py <dir>`; the output is committed so
the test does not need a Python interpreter.
"""
import math
import sys

TURN = 0.0


def turned(p):
    """`p` turned `TURN` radians about z; the identity at no turn."""
    if TURN == 0.0:
        return p
    x, y, z = p
    c, s = math.cos(TURN), math.sin(TURN)
    return (x * c - y * s, x * s + y * c, z)


class Step:
    def __init__(self):
        self.lines = []

    def add(self, text):
        self.lines.append(text)
        return len(self.lines)

    def pt(self, p):
        return self.add("CARTESIAN_POINT('',(%s))" % fmt(turned(p)))

    def dr(self, d):
        return self.add("DIRECTION('',(%s))" % fmt(turned(d)))

    def ax2(self, origin, axis, ref):
        return self.add("AXIS2_PLACEMENT_3D('',#%d,#%d,#%d)"
                        % (self.pt(origin), self.dr(axis), self.dr(ref)))


def num(c):
    t = "%.17g" % c
    if not any(ch in t for ch in ".eE"):
        t += "."
    return t


def fmt(v):
    return ",".join(num(c) for c in v)


PROFILE = [(1.0, 0.0), (1.2, 0.5), (0.6, 1.0), (0.0, 1.0)]


def finish(s, name, faces):
    shell = s.add("CLOSED_SHELL('',(%s))" % ",".join("#%d" % f for f in faces))
    msb = s.add("MANIFOLD_SOLID_BREP('%s',#%d)" % (name, shell))
    world = s.ax2((0, 0, 0), (0, 0, 1), (1, 0, 0))
    lu = s.add("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($,.METRE.) )")
    pau = s.add("( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) )")
    sau = s.add("( NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT() )")
    unc = s.add("UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-09),#%d,"
                "'distance_accuracy_value','confusion accuracy')" % lu)
    ctx = s.add("( GEOMETRIC_REPRESENTATION_CONTEXT(3) "
                "GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#%d)) "
                "GLOBAL_UNIT_ASSIGNED_CONTEXT((#%d,#%d,#%d)) "
                "REPRESENTATION_CONTEXT('Context #1','3D Context with UNIT and UNCERTAINTY') )"
                % (unc, lu, pau, sau))
    rep = s.add("ADVANCED_BREP_SHAPE_REPRESENTATION('',(#%d,#%d),#%d)" % (world, msb, ctx))
    app = s.add("APPLICATION_CONTEXT('core data for automotive mechanical design processes')")
    s.add("APPLICATION_PROTOCOL_DEFINITION('international standard','automotive_design',2000,#%d)" % app)
    pc = s.add("PRODUCT_CONTEXT('',#%d,'mechanical')" % app)
    prod = s.add("PRODUCT('%s','%s','',(#%d))" % (name, name, pc))
    pdf = s.add("PRODUCT_DEFINITION_FORMATION('','',#%d)" % prod)
    pdc = s.add("PRODUCT_DEFINITION_CONTEXT('part definition',#%d,'design')" % app)
    pd = s.add("PRODUCT_DEFINITION('design','',#%d,#%d)" % (pdf, pdc))
    pds = s.add("PRODUCT_DEFINITION_SHAPE('','',#%d)" % pd)
    s.add("SHAPE_DEFINITION_REPRESENTATION(#%d,#%d)" % (pds, rep))

    head = """ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('spline pole probe'),'2;1');
FILE_NAME('%s','2026-12-10T00:00:00',('hand'),('hand'),'hand','hand','');
FILE_SCHEMA(('AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'));
ENDSEC;
DATA;
""" % name
    body = "\n".join("#%d = %s;" % (i + 1, t) for i, t in enumerate(s.lines))
    return head + body + "\nENDSEC;\nEND-ISO-10303-21;\n"


def build_dome(name):
    s = Step()
    r2 = 2 ** -0.5
    pos = {"A": (1, 0, 0), "B": (-1, 0, 0), "P": (0, 0, 1)}
    V = {k: s.add("VERTEX_POINT('',#%d)" % s.pt(p)) for k, p in pos.items()}
    E = {}

    def rim(n, a, b):
        c = s.add("CIRCLE('',#%d,1.)" % s.ax2((0, 0, 0), (0, 0, 1), (1, 0, 0)))
        E[n] = (s.add("EDGE_CURVE('',#%d,#%d,#%d,.T.)" % (V[a], V[b], c)), a, b)

    def meridian(n, a, x):
        pts = ",".join("#%d" % s.pt((x * rho, 0, z)) for rho, z in PROFILE)
        c = s.add("B_SPLINE_CURVE_WITH_KNOTS('',3,(%s),.UNSPECIFIED.,.F.,.F.,(4,4),(0.,1.),"
                  ".UNSPECIFIED.)" % pts)
        E[n] = (s.add("EDGE_CURVE('',#%d,#%d,#%d,.T.)" % (V[a], V["P"], c)), a, "P")

    rim("r1", "A", "B")
    rim("r2", "B", "A")
    meridian("mA", "A", 1.0)
    meridian("mB", "B", -1.0)

    faces = []

    def face(surf, loop, sense="T"):
        oes = []
        for n, frm in loop:
            eid, a, _ = E[n]
            oes.append(s.add("ORIENTED_EDGE('',*,*,#%d,.%s.)" % (eid, "T" if frm == a else "F")))
        el = s.add("EDGE_LOOP('',(%s))" % ",".join("#%d" % i for i in oes))
        fb = s.add("FACE_OUTER_BOUND('',#%d,.T.)" % el)
        faces.append(s.add("ADVANCED_FACE('',(#%d),#%d,.%s.)" % (fb, surf, sense)))

    def half_band(ring):
        rows = [["#%d" % s.pt((x * rho, y * rho, z)) for rho, z in PROFILE] for x, y in ring]
        w = [1.0, r2, 1.0, r2, 1.0]
        weights = ",".join("(%s)" % ",".join(num(wi) for _ in PROFILE) for wi in w)
        return s.add(
            "( BOUNDED_SURFACE() B_SPLINE_SURFACE(2,3,(%s),.UNSPECIFIED.,.F.,.F.,.F.) "
            "B_SPLINE_SURFACE_WITH_KNOTS((3,2,3),(4,4),(0.,1.,2.),(0.,1.),.UNSPECIFIED.) "
            "GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_SURFACE((%s)) "
            "REPRESENTATION_ITEM('') SURFACE() )"
            % (",".join("(%s)" % ",".join(r) for r in rows), weights))

    north = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0)]
    south = [(-1, 0), (-1, -1), (0, -1), (1, -1), (1, 0)]
    face(half_band(north), [("r1", "A"), ("mB", "B"), ("mA", "P")])
    face(half_band(south), [("r2", "B"), ("mA", "A"), ("mB", "P")])
    floor = s.add("PLANE('',#%d)" % s.ax2((0, 0, 0), (0, 0, -1), (1, 0, 0)))
    face(floor, [("r2", "A"), ("r1", "B")])
    return finish(s, name, faces)


d = sys.argv[1] if len(sys.argv) > 1 else "."
for name, degrees in (("dome", 0.0), ("dome30", 30.0)):
    TURN = math.radians(degrees)
    with open("%s/%s.step" % (d, name), "w") as f:
        f.write(build_dome(name))
