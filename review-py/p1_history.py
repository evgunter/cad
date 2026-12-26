from common import *
FV = lambda name, v: FreeValue.scalar(v) if name == "n" else FreeValue.length(v)
import json, random
d = Doc(); d.apply(DocEdit.declare_var(VarName("n"), FreeVar.scalar(0.25) if hasattr(FreeVar,"scalar") else 0.25)); d.apply(DocEdit.declare_var(VarName("c"), FreeVar.length(2*mm)))
w = poly(d, SQ)
n = d.insert(Node.sweep(w, SweepMotion.screw(ScrewStance.beside(Y), d.parse_formula("c"), d.parse_formula("n"))))
base = d.save(); print("base", vol(d, n), .25*math.tau*5)
for name, val, k in (("n", 0.5, .5), ("c", 3*mm, .25), ("c", -2*mm, .25)):
    e = load(base); show(f"{name}={val}", lambda: (e.apply(DocEdit.set_var_value(VarName(name), FV(name, val))), vol(e, n), k*math.tau*5))
show("reload", lambda: load(d.save()).save() == d.save())

from placing import placed
p = Doc("part"); pw, pn = spring(p); copy = placed(p, pn, None) if False else p.place(pn, p.world)
print("kinds", p.node_kind(copy) if not isinstance(copy, tuple) else copy)
try: p.set_product(p.output(copy, 0) if not isinstance(copy, tuple) else copy)
except Exception as e: print("product:", str(e)[:300])
ws = Workspace.in_memory()
def inl():
    ws.create(p); ref = DocRef(p.id, content_pin(p)); host = Doc("host"); i = host.insert(Node.instantiate_part(ref, host.world))
    out = pncad.inline(host, i, ws); m = dict(out.node_map); new = m[pn]
    return [out.doc.node_kind(b) for b in m.values()], vol(out.doc, new), [str(out.doc.eval(out.doc.slot(new, s))) for s in ("climb", "turns", "axis_slide_x")]
show("inline", inl)
def splits():
    out = pncad.split(p, [pw, pn, copy], random_document_id()); return [out.part.node_kind(b) for b in dict(out.node_map).values()]
show("split", splits)
