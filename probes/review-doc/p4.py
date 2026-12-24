exec(open("p3.py").read().split('print("== A.')[0].replace("run_checks(ev).findings","run_checks(doc, ev).findings"))
def rows(doc,node):
    ev=evaluate(doc); r=ev.coincidences(node); from collections import Counter
    print("   rows:", dict(Counter((x.relation,x.site,x.rung) for x in r)))
    for x in r:
        if x.rung is None: print("     unproven residual:", x.residual[:400]); break
    fs=run_checks(doc,ev).findings
    print("   findings:", len(fs), dict(Counter(str(f.check) for f in fs)))
    if fs: print("     first:", str(fs[0])[:420])
print("== plate wider than the part, box vs drafted vs shelled vs filleted")
def wide(kind, z=0.0):
    doc=Doc(); box=block(doc); foot=slab(doc,(-1,5),(-1,4),0.5); part=box; ev=evaluate(doc)
    if kind=="draft": part=draft(doc,box,upright(doc,box),z,2*deg)
    if kind=="draft1": part=draft(doc,box,upright(doc,box)[:1],z,2*deg)
    if kind=="fillet": part=doc.insert(Node.fillet(box,0.2*m,[e for e in ev.all_edges(box) if abs(ev.edge_frame(box,e).axis[2])>.5]))
    if kind=="shell": part=doc.insert(Node.shell(box,0.2*m,[cap(ev,box,1)]))
    ev=evaluate(doc)
    mate=Mate(PoseDef.plane(foot,cap(ev,foot,1)),PoseDef.plane(part,cap(ev,part,-1)),sense=MateSense.Opposed)
    copy=doc.place(foot,doc.space(part),Placed.of(doc,[mate],[MateValue(Coord.slide("x"),0*m),MateValue(Coord.slide("y"),0*m)]))
    return doc,part,doc.insert(Node.union([part,copy]))
for k,z in ((None,0),("fillet",0),("shell",0),("draft",0.0),("draft",1.0),("draft1",1.0)):
    doc,part,u=wide(k,z); print(k,z); show("  vol",lambda:volume(doc,u))
    try: rows(doc,u)
    except Exception as e: print("  EXC",type(e).__name__,str(e)[:400])
print("== split of a drafted part by its own base-parallel plane; draft then draft")
doc=Doc(); box=block(doc); w=upright(doc,box)
d1=draft(doc,box,w,1.0,2*deg); show("same walls drafted twice", lambda: volume(doc,draft(doc,d1,w,1.0,2*deg))); show("back to square", lambda: volume(doc,draft(doc,d1,w,1.0,0*deg)))
show("ridge",lambda:(lambda n: evaluate(doc).value(n))(draft(doc,box,w,0.0,60*deg)))
show("89.9",lambda:(lambda n: evaluate(doc).value(n))(draft(doc,box,w,0.0,89.9*deg)))
print("== edits of a neutral slide driven by a variable")
doc=Doc(); box=block(doc); doc.apply(DocEdit.declare_var(VarName("z"),FreeVar.length(0*m)))
ev=evaluate(doc); pl=PoseDef.plane(box,cap(ev,box,1)); np=PoseDef.slide(pl,RoleRead(pl,"normal"),doc.parse_formula("z"))
n=doc.insert(Node.draft(box,upright(doc,box),np,RoleRead(pl,"normal"),2*deg))
for z in (0,-1,-2):
    doc.apply(DocEdit.set_var_value(VarName("z"),FreeValue.length(z*m))); print(z,volume(doc,n),box_volume(2+z,2))
print([x for x in dir(DocEdit) if not x.startswith("_")])
print("== STEP: a body imported, then anything a document can do with it")
b=evaluate(doc).value(box).body()
rep=import_step(product(evaluate(doc)).to_step() if hasattr(product(evaluate(doc)),"to_step") else open("x").read()) if False else None
print([x for x in dir(pncad) if "step" in x.lower()], [x for x in dir(ImportReport) if x[0]!="_"], [x for x in dir(Body) if x[0]!="_"])
