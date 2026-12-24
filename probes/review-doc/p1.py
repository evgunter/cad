import math, sys
sys.path.insert(0, "crates/pncad-py/tests")
import pncad
from pncad import *
from test_draft import *
from placing import *
def show(tag, f):
    try:
        print(tag, "->", f())
    except Exception as e:
        print(tag, "-> EXC", type(e).__name__, getattr(e, "kind", getattr(e,"variant",None)), getattr(e, "inner_kind", None), "|", e)
print("== pocket + boss, all 2 deg, one draft from mid plane")
doc = Doc()
part = pocketed(doc)
boss = slab(doc, (3.2, 3.8), (0.5, 2.5), 1.0)
part = doc.insert(Node.union([part, against(doc, part, boss, Frame.translation((0*m, 0*m, 2*m)))]))
ev = evaluate(doc)
walls = upright(doc, part)
print(len(walls), "upright walls")
show("one plane z=1 all", lambda: volume(doc, draft(doc, part, walls, 1.0, 2*deg)))
# two drafts: body+pocket at z=1.0, boss at z=2.0
bosswalls = [w for w in walls if ev.face_frame(part, w).origin[2].meters >= 2 - 1e-9]
rest = [w for w in walls if w not in bosswalls]
print("boss", len(bosswalls), "rest", len(rest))
def z(doc, node, w):
    pass
show("rest z=2", lambda: volume(doc, draft(doc, part, rest, 2.0, 2*deg)))
show("boss z=2", lambda: volume(doc, draft(doc, part, bosswalls, 2.0, 2*deg)))
