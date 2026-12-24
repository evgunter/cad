exec(open("p1.py").read().split('print("== pocket')[0])
def cap(ev, node, z):
    (f,) = [f for f in ev.all_faces(node) if tuple(round(c,9) for c in normal(ev,node,f)) == (0,0,float(z))]
    return f
def rows(doc, node):
    ev = evaluate(doc)
    r = ev.coincidences(node)
    print("   rows:", [(x.relation, x.site, x.rung) for x in r])
    for x in r:
        if x.rung is None: print("     residual:", x.residual[:230]); break
    print("   findings:", [(f.check, f.evidence.variant) if hasattr(f,'evidence') else str(f)[:150] for f in run_checks(ev).findings] if True else 0)
print("== A. foot mated to the base cap, box vs drafted box (neutral = base, and mid)")
def scene(kind):
    doc = Doc(); box = block(doc); foot = slab(doc,(1,3),(1,2),0.5)
    doc.apply(DocEdit.declare_var(VarName("lean"), FreeVar.angle(2*deg)))
    part = box
    if kind: part = draft(doc, box, upright(doc,box), {"base":0.0,"mid":1.0}[kind], doc.parse_formula("lean"))
    ev = evaluate(doc)
    mate = Mate(PoseDef.plane(foot, cap(ev,foot,1)), PoseDef.plane(part, cap(ev,part,-1)), sense=MateSense.Opposed)
    copy = doc.place(foot, doc.space(part), Placed.of(doc,[mate],[MateValue(Coord.slide("x"),0*m),MateValue(Coord.slide("y"),0*m)]))
    u = doc.insert(Node.union([part, copy]))
    return doc, box, part, u
for k in (None,"base","mid"):
    doc, box, part, u = scene(k)
    print(k); show("  vol", lambda: volume(doc,u))
    try: rows(doc,u)
    except Exception as e: print("   EXC", type(e).__name__, str(e)[:300])
    if k:
        for a in (3,-1,0.5):
            doc.apply(DocEdit.set_var_value(VarName("lean"), FreeValue.angle(a*deg)))
            show(f"  mate survives lean={a}", lambda: volume(doc,u))
print("== B. fillet a drafted part, move angle/plane/dimension; compare with fresh")
def build(h=2.0, lean=2.0, z=1.0, r=0.2, order="df"):
    doc = Doc("same")
    for n,v in (("h",FreeVar.length(h*m)),("lean",FreeVar.angle(lean*deg))): doc.apply(DocEdit.declare_var(VarName(n),v))
    out = doc.insert(Node.polygon([(Formula.length_in(a,m),Formula.length_in(b,m)) for a,b in [(0,0),(4,0),(4,3),(0,3)]]))
    box = doc.insert(Node.extrude(out, doc.parse_formula("h")))
    d = doc.insert(Node.draft(box, upright(doc,box), level(doc,box,z), RoleRead(level(doc,box,0.0),"normal"), doc.parse_formula("lean")))
    ev = evaluate(doc)
    # selection made on the BOX before draft, used on the draft
    es = [e for e in ev.all_edges(box) if abs(ev.edge_frame(box,e).axis[2])>.5]
    f = doc.insert(Node.fillet(d, r*m, es))
    return doc, box, d, f, es
doc,box,d,f,es = build(); print(len(es),"edges selected on the box"); show("fillet", lambda: volume(doc,f))
show("save size", lambda: len(doc.save()))
doc.apply(DocEdit.set_var_value(VarName("lean"),FreeValue.angle(5*deg))); a=volume(doc,f); b=volume(*[build(lean=5.0)[i] for i in (0,3)]); print("lean 5", a, b, a==b)
doc.apply(DocEdit.set_var_value(VarName("h"),FreeValue.length(3*m))); a=volume(doc,f); print("h=3", a)
t=doc.save(); bk=load(t); print("loaded same", volume(bk,f)==a, bk.save()==t)
bk.apply(DocEdit.set_param(d,"draft_angle",bk.parse_formula("-lean"))); show("negated", lambda: volume(bk,f))
show("move neutral to fresh plane posedef", lambda: bk.apply(DocEdit.set_param(d,"neutral",level(bk,box,2.0))))
show("replace walls", lambda: bk.apply(DocEdit.set_param(d,"walls",upright(bk,box)[:2])))
show("reselect", lambda: [n for n in dir(DocEdit) if "select" in n or "wall" in n or "open" in n])
print("== C. deletes")
show("delete draft (raw)", lambda: bk.apply(DocEdit.delete_node(d)))
show("then fillet", lambda: volume(bk,f))
bk2=load(t); show("Doc delete doors", lambda: [n for n in dir(bk2) if "del" in n or "splice" in n or "remove" in n])
show("delete box", lambda: bk2.apply(DocEdit.delete_node(box))); show("then draft", lambda: volume(bk2,d))
print("== D. sketch on untouched face of the drafted part + boss mm")
doc,box,d,f,es=build(); ev=evaluate(doc)
show("faces", lambda: ev.all_faces(d)[0])
from pncad import *
sq=[(1,1),(2,1),(2,2),(1,2)]
def sk():
    loop=Node.polygon
    start=Start((1*m,1*m)) if callable(Start) else None
    return start
print([n for n in dir(pncad) if "Loop" in n or n in("Start","Path","polygon","closed")])
print("== E. STEP")
show("import nodes", lambda: [n for n in dir(Node) if not n.startswith("_")])
show("kernel draft doors", lambda: [n for n in dir(pncad) if "draft" in n.lower()])
