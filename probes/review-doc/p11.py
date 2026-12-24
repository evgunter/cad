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
    foot=slab(doc,(1,2),(1,2),0.5); ev=evaluate(doc)
    mate=Mate(PoseDef.plane(foot,cap(ev,foot,-1)),PoseDef.plane(src(),side[0]),sense=MateSense.Opposed,orient=Orientation("+y","+x"))
    fc=doc.place(foot,doc.space(d),Placed.of(doc,[mate],[MateValue(Coord.slide("y"),0*m),MateValue(Coord.slide("z"),0*m)]))
    u=doc.insert(Node.union([d, fc]))
    return doc,d,side[0],u

for member in (False,True):
    print("== a member of a family" if member else "== a plain box")
    for a in (0,2):
        try:
            doc,d,w,u=scene(member,a); ev=evaluate(doc); print("  lean",a,"solids/vol",volume(doc,u))
            for x in ev.coincidences(u): print("    ",x.relation,x.site,"| rung:",x.rung)
            fs=[f for f in run_checks(doc,ev).findings if "oincid" in str(f.check)]; print("   unproven findings:",len(fs))
        except Exception as e: print("  lean",a,"EXC",type(e).__name__,str(e)[:500])
