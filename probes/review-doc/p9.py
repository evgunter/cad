exec(open("p4.py").read().split('print("== plate')[0])
import json
def scene(member, lean=0.0):
    doc=Doc(); doc.apply(DocEdit.declare_var(VarName("lean"),FreeVar.angle(lean*deg)))
    out=doc.insert(Node.polygon([(Formula.length_in(a,m),Formula.length_in(b,m)) for a,b in [(0,0),(4,0),(4,3),(0,3)]]))
    if member:
        with doc.each(2,name=VarName("j")) as j: x=doc.insert(Node.extrude(out, doc.parse_formula("2 m + scalar(j) * 0.5 m")))
        src=lambda: x[0]
    else:
        x=doc.insert(Node.extrude(out,2*m)); src=lambda: x
    c=doc.place(src(),doc.world,Placed.identity()); ev=evaluate(doc)
    strip=(lambda n: json.dumps(json.loads(n)["path"][0]["Member"]["of"],separators=(",",":"))) if member else (lambda n:n)
    fr={strip(n):normal(ev,c,n) for n in ev.all_faces(c)}
    side=[n for n,nn in fr.items() if nn[0]>.5]; bt=[n for n,nn in fr.items() if nn[2]<-.5][0]
    pl=PoseDef.plane(src(),bt)
    d=doc.insert(Node.draft(src(),side,pl,RoleRead(PoseDef.flip(pl),"normal"),doc.parse_formula("lean")))
    # the drafted copy, and an undrafted copy of the same body
    u=doc.insert(Node.union([doc.place(d,doc.world,Placed.identity()), c]))
    return doc,d,side[0],u
for member in (False,True):
    doc,d,w,u=scene(member); print("== a member of a family" if member else "== a plain box", "| lean = 0 by value; vol",volume(doc,u))
    ev=evaluate(doc); step=json.loads(w)["path"][0]
    for x in ev.coincidences(u):
        if x.site=="plane_ladder" and all(json.dumps(step,separators=(",",":")) in c[1] for c in x.cells):
            print("   the DRAFTED wall against the box's own wall:",x.relation,"| rung:",x.rung,"|",(x.residual or "")[:200])
    fs=[f for f in run_checks(doc,ev).findings if "oincid" in str(f.check)]; print("   unproven findings:",len(fs)); 
    for f in fs[:1]: print("     ",str(f)[:400])
    for a in (2,-2):
        doc,d,w,u=scene(member,a); print("   lean =",a,"vol",volume(doc,u))
