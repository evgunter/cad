"""Review probe for PR 10553: wrong dimensions, and what a document says."""
from pncad import *
from pncad import m
import pncad
O = (0 * m, 0 * m)
R = (0 * m, 0 * m)
for name, f in {
    "ellipse along lengths": lambda: ellipse(O, (1 * m, 0 * m), 2 * m, 1 * m),
    "ellipse a number": lambda: ellipse(O, (1, 0), 2.0, 1 * m),
    "circle r number": lambda: circle(O, 2.0),
    "rectangle w number": lambda: rectangle(O, 2.0, 1 * m),
}.items():
    try:
        loop = f()
        print(name, "-> loop")
        d = Doc()
        n = d.insert(Node.profile(loop))
        print("   inserted")
    except Exception as e:
        print("  ", name, type(e).__name__, getattr(e, "variant", ""), str(e)[:260])
for name, loops in {"alone": [ellipse(O, (3, 4), 2 * m, 1 * m)], "in a rectangle": [rectangle(O, 9 * m, 9 * m), ellipse(O, (3, 4), 2 * m, 1 * m)]}.items():
    d = Doc()
    n = d.insert(Node.profile(loops))
    ev = pncad.evaluate(d)
    try:
        print(name, [x for x in dir(ev) if not x.startswith("_")] if name == "alone" else "")
        print("  ", ev.error(n) if hasattr(ev, "error") else ev.value(n))
    except Exception as e:
        print("  ", type(e).__name__, str(e)[:300])
