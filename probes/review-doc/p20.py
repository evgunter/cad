exec(open("p4.py").read().split('print("== plate')[0])
def rr(doc,node):
    ev=evaluate(doc); r=ev.coincidences(node)
    for x in r: print("    ",x.relation,x.site,"| rung",x.rung,"|",(x.residual or "")[:150])
    print("     unproven findings:",sum("oincid" in str(f.check) for f in run_checks(doc,ev).findings))
def scene(kind,s):
    doc=Doc(); doc.apply(DocEdit.declare_var(VarName("s"),FreeVar.length(s*m)))
    bolt=block(doc); plate=slab(doc,(10,12),(0,1),1)
    b=doc.place(bolt,doc.world,Placed.identity()); p=doc.place(plate,doc.world,Placed.identity())
    inner=doc.insert(Node.assemble([b,p]))
    one=doc.place(inner,doc.world,Placed.identity())
    two=doc.place(inner,doc.world,Placed.unmated([MateValue(Coord.slide("y"),3*m),MateValue(Coord.slide("z"),doc.parse_formula("s"))]))
    outer=doc.insert(Node.assemble([one,two])); copy=doc.place(outer,doc.world,Placed.identity())
    P=lambda c: doc.pick(copy,[doc.output(c),doc.output(b)])
    if kind=="pick": u=[P(one),P(two)]
    if kind=="copy of pick": u=[doc.place(P(one),doc.world,Placed.identity()),doc.place(P(two),doc.world,Placed.identity())]
    if kind in("split of pick","chamfer of pick"):
        u=[]
        for c in (one,two):
            k=doc.place(P(c),doc.world,Placed.identity()); ev=evaluate(doc)
            if kind=="split of pick":
                w=[f for f in ev.all_faces(k) if normal(ev,k,f)[0]>.5][0]; pl=PoseDef.plane(k,w)
                sp=doc.insert(Node.split(P(c),PoseDef.slide(pl,RoleRead(pl,"normal"),-1*m)))
                u.append(doc.output(sp,0))
            else:
                es=[e for e in ev.all_edges(k) if abs(ev.edge_frame(k,e).axis[2])>.5 and abs(ev.edge_frame(k,e).origin[0].meters-4)<1e-9]
                u.append(doc.insert(Node.chamfer(P(c),0.2*m,es)))
    return doc,doc.insert(Node.union(u))
import sys
for kind in ("pick","copy of pick","split of pick","chamfer of pick"):
    print("==",kind)
    try:
        doc,u=scene(kind,0.0); print("  s=0 vol",volume(doc,u)); rr(doc,u)
        doc,u=scene(kind,0.5); print("  s=0.5 vol",volume(doc,u))
    except Exception as e: print("  EXC",type(e).__name__,str(e)[:400])
