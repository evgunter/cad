"""Shared builders for the Python probes."""
import math, time, traceback
import pncad
from pncad import *
Y = Pose2Def.moved("y")
SQ = [(4.5, -0.5), (5.5, -0.5), (5.5, 0.5), (4.5, 0.5)]
def poly(doc, pts): return doc.insert(Node.polygon([(x * mm, y * mm) for x, y in pts]))
def m6(k=1):
    pts = [(3, .125), (2.459, .4375), (2.459, .6875), (3, 1)]
    c = Open.at((3 * mm, 0 * mm))
    for x, y in pts: c = c.line_to((x * mm, k * y * mm))
    return c.end()
def spring(doc, climb=2.0, turns=0.25, sec=SQ):
    w = poly(doc, sec)
    return w, doc.insert(Node.sweep(w, SweepMotion.screw(ScrewStance.beside(Y), climb * mm, turns)))
def said(f):
    t = time.time()
    try: r = f(); out = "OK " + repr(r)[:400]
    except BaseException as e:
        out = f"{type(e).__name__} kind={getattr(e,'kind',None)} inner={getattr(e,'inner_kind',None)} variant={getattr(e,'variant',None)}: {e}"[:900]
    return f"[{time.time()-t:.1f}s] {out}"
def show(label, f): print(f"== {label}: {said(f)}", flush=True)
def vol(doc, n): return evaluate(doc).value(n).body().mass_properties(Settle.resolution(1e-3*mm).within(65536.0)).met().volume*1e9
