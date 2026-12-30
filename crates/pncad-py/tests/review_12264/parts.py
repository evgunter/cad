"""Three assemblies as a first-time user builds them, each with its part
loose beside its base, saved for the panel; and mated here by script."""
import math, sys
from pncad import *
import pncad
L = lambda x: Formula.length_in(x, mm)
def poly(pts): return Node.polygon([(L(x), L(y)) for x, y in pts])
def loopy(pts):
    p = start((pts[0][0]*mm, pts[0][1]*mm))
    for x, y in pts[1:]: p = p.line_to((x*mm, y*mm))
    return p.line_to(Start)
def circ(x, y, r): return circle((x*mm, y*mm), r*mm)
def ext(doc, prof, h): return doc.insert(Node.extrude(doc.insert(prof), L(h)))
def six(x=0.0,y=0.0,z=0.0):
    A = lambda: Formula.angle_in(0, deg)
    return [MateValue(Coord.slide(k), L(v)) for k, v in zip("xyz",(x,y,z))]+[MateValue(Coord.spin(k), A()) for k in "xyx"]
def lift(doc, body, z, x=0.0, y=0.0): return doc.place(body, doc.world, six(x,y,z))
def norm(ev, n, f):
    fr = ev.face_frame(n, f)
    return tuple(c if fr.sense else -c for c in fr.axis), tuple(c.meters*1e3 for c in fr.origin)
def flat(ev, n, look, off):
    out = []
    for f in ev.all_faces(n):
        if ev.face_carrier_kind(n, f) != SurfaceKind.Plane: continue
        a, o = norm(ev, n, f)
        if sum((p-q)**2 for p, q in zip(a, look)) < 1e-12 and abs(sum(p*q for p, q in zip(o, look))-off) < 1e-6: out.append(f)
    assert len(out) == 1, (look, off, [norm(ev, n, f) for f in ev.all_faces(n) if ev.face_carrier_kind(n, f) == SurfaceKind.Plane])
    return out[0]
def wall(ev, n, r=None):
    return [f for f in ev.all_faces(n) if ev.face_carrier_kind(n, f) == SurfaceKind.Cylinder]
