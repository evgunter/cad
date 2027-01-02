from p10 import *
# the turned nut tapped from its bottom, by size and by bore and by spin
def go(size,ri,ro,h,spin=None,L=None,seam=None):
    doc=newdoc(size); r=doc.insert(Node.revolve(doc.insert(Node.polygon([(a*mm,b*mm) for a,b in ring(ri,ro,h)])),Pose2Def.moved("y"),doc.parse_formula("turn"))); b=doc.output(r,0); ev=evaluate(doc)
    F=[a for a in ev.select_where(b,Selector.of(NamePat.of_kind(EntityKind.Face)),[GeomPred.surface_kind(FLAT)]) if abs(ev.face_frame(b,a).origin[1].in_unit(mm))<1e-6][0]
    for g in ev.select_where(b,Selector.of(NamePat.of_kind(EntityKind.Edge)),[GeomPred.curve_kind(CurveKind.Circle)]):
        if abs(ev.edge_frame(b,g).origin[1].in_unit(mm))>1e-6: continue
        dd=load(doc.save()); t=dd.thread(b,F,g,SCREW,length=(L or h+1)*mm,fit=.05*mm,hole=True)
        if spin: dd.set_constraints(t.placed,[m if isinstance(m,Mate) else MateValue(Coord.spin(),dd.parse_formula(spin)) for _,m in dd.bundle(t.placed)])
        e2=evaluate(dd); c=checks(e2,t)
        if abs(float(c[0].split("(")[1].split(" ")[0])-2*ri)>1e-6: continue
        e=err(e2,t.body); print(size,ri,h,"spin",spin,"L",L,"->",(e[-230:] if e else "built"),[x[:4] for x in c],flush=True); return
go("M6",2.525,8,5); go("M6",2.525,8,5,"turn/8"); go("M6",2.525,8,5,"turn/3"); go("M6",2.55,8,5); go("M6",2.525,8,4.7); go("M6",2.525,8,5,None,3); go("M8",3.4,10,6); go("M10",4.275,12,8)
