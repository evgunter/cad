"""Review probe for PR 10480: every door of `ellipse_to` from Python, and
what each refusal says. Run with PYTHONPATH at a staged `pncad`."""
import math
import pncad
from pncad import *
from pncad import m, rad

O = (0 * m, 0 * m)
X = (1.0, 0.0)

def S(c=O, along=X, k=2.0, w=ArcSweep.Ccw, p=(0 * m, 1 * m)):
    return Stretched(c, along, k, w, p)

A = Open.at((2 * m, 0 * m))
wall = Open.at((2 * m, -5 * m)).line_to((2 * m, 0 * m))
cases = {
    "point draws": lambda: A.ellipse_to(S()),
    "point, long way round": lambda: A.ellipse_to(S(w=ArcSweep.Cw)),
    "wall, undeclared": lambda: wall.ellipse_to(S()),
    "wall, tangent": lambda: wall.tangent().ellipse_to(S()),
    "wall, cusp, wrong": lambda: wall.cusp().ellipse_to(S()),
    "wall, cusp, right": lambda: wall.cusp().ellipse_to(S(w=ArcSweep.Cw)),
    "wall, turn": lambda: wall.turn(0.5 * rad).ellipse_to(S()),
    "wall, tangent, reversed": lambda: wall.tangent().ellipse_to(S(w=ArcSweep.Cw)),
    "entry toward, right": lambda: A.toward(0.0, 1.0).ellipse_to(S()),
    "entry toward, off": lambda: A.toward(1.0, 1.0).ellipse_to(S()),
    "entry toward, reversed": lambda: A.toward(0.0, -1.0).ellipse_to(S()),
    "close to Start": lambda: A.ellipse_to(S()).ellipse_to(S(p=Start)),
    "close arriving tangent": lambda: A.ellipse_to(S()).tangent().ellipse_to(S(p=Start.arrives_tangent())),
    "ellipse, cusp, line": lambda: A.ellipse_to(S()).cusp().line(0.3 * m),
    "centre on tip": lambda: A.ellipse_to(S(c=(2 * m, 0 * m))),
    "factor 0": lambda: A.ellipse_to(S(k=0.0)),
    "factor 1e-10": lambda: A.ellipse_to(S(k=1e-10)),
    "factor nan": lambda: A.ellipse_to(S(k=math.nan)),
    "factor inf": lambda: A.ellipse_to(S(k=math.inf)),
    "factor 1": lambda: A.ellipse_to(S(k=1.0, p=(0 * m, 2 * m))),
    "along zero": lambda: A.ellipse_to(S(along=(0.0, 0.0))),
    "along two digits": lambda: A.ellipse_to(S(along=(0.6, 0.81))),
    "along a length": lambda: A.ellipse_to(S(along=(1 * m, 0 * m))),
    "factor a length": lambda: A.ellipse_to(S(k=2 * m)),
    "p a number": lambda: A.ellipse_to(S(p=3.0)),
    "p off": lambda: A.ellipse_to(S(p=(0 * m, 1.1 * m))),
    "end on tip": lambda: A.ellipse_to(S(p=(2 * m, 0 * m))),
    "arc_to takes no Stretched": lambda: A.arc_to(S()),
}
for name, f in cases.items():
    try:
        print(f"{name}: {type(f()).__name__}")
    except Exception as e:
        print(f"{name}: {type(e).__name__} {getattr(e, 'variant', '')}: {str(e)[:330]}")
