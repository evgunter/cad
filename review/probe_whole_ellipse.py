"""Review probe for PR 10553: `ellipse` from Python, what draws and what
each refusal says. Run with PYTHONPATH at a staged `pncad`."""
import math
import pncad
from pncad import *
from pncad import m

O = (0 * m, 0 * m)

def E(c=O, along=(3, 4), a=2 * m, b=1 * m):
    return ellipse(c, along, a, b)

class Odd:
    def __float__(self):
        return 1.0

cases = {
    "whole numbers": lambda: E(),
    "floats": lambda: E(along=(0.6, 0.8)),
    "bool": lambda: E(along=(True, False)),
    "tall": lambda: E(a=1 * m, b=2 * m),
    "round": lambda: E(a=1 * m, b=1 * m),
    "zero direction": lambda: E(along=(0, 0)),
    "flat": lambda: E(b=0 * m),
    "negative": lambda: E(a=-1 * m),
    "nan": lambda: E(a=math.nan * m),
    "along lengths": lambda: E(along=(1 * m, 0 * m)),
    "a number": lambda: E(a=2.0),
    "along text": lambda: E(along=("1", "0")),
    "along float-like": lambda: E(along=(Odd(), 0)),
    "circle_split takes a Formula as n": lambda: circle_split(O, 1 * m, Var(VarName("n")), 0 * rad),
}
for name, f in cases.items():
    try:
        r = f()
        print(f"{name}: {type(r).__name__} vertices {r.vertex_count}")
    except Exception as e:
        print(f"{name}: {type(e).__name__} {getattr(e, 'variant', '')}: {str(e)[:260]}")

def built(loops):
    doc = Doc()
    n = doc.insert(Node.profile(loops))
    back = load(doc.save())
    print("  bit equal after a save:", doc.bit_eq(back))
    try:
        ev = doc.evaluate()
        ev.value(n) if hasattr(ev, "value") else None
        print("  evaluated", [x for x in dir(ev) if not x.startswith("_")][:0])
    except Exception as e:
        print("  ", type(e).__name__, str(e)[:260])

built(E())
built([rectangle(O, 9 * m, 9 * m), E()])
