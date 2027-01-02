from p2_wrong import *
from p6_shapes import lathe
def one(label,pts,d,hole_,L,z,fit=.05,size="M6"):
    doc=newdoc(size); b=lathe(doc,pts); ev=evaluate(doc)
    fs=ev.select_where(b,Selector.of(NamePat.of_kind(EntityKind.Face)),[GeomPred.surface_kind(FLAT)]); es=ev.select_where(b,Selector.of(NamePat.of_kind(EntityKind.Edge)),[GeomPred.curve_kind(CurveKind.Circle)])
    fz=lambda n: ev.face_frame(b,n)
    for a in fs:
        fr=fz(a); 
        if abs(fr.origin[1].in_unit(mm)-z)>1e-6: continue
        for g in es:
            g_=ev.edge_frame(b,g) if hasattr(ev,"edge_frame") else None
            if abs(g_.origin[1].in_unit(mm)-z)>1e-6: continue
            t=doc.thread(b,a,g,SCREW,length=L*mm,fit=fit*mm,hole=hole_); ev2=evaluate(doc); c=checks(ev2,t)
            m=c[0].split("(")[1].split(" ")[0]
            if abs(float(m)-d)>1e-6: 
                doc=load(s) if False else doc; continue
            rep(label,doc,t,ev2); return
    print(label,"no such edge")
R=5.05/2
one("cone narrowing away 6 -> 4.4",[(0,0),(2.2,0),(3,12),(0,12)],6,False,5,12)
one("chamfered end, its own rim 4.8",[(0,0),(3,0),(3,11.4),(2.4,12),(0,12)],4.8,False,5,12)
one("blind hole 8 deep, tap 5",[(0,0),(8,0),(8,12),(R,12),(R,4),(0,4)],5.05,True,5,12)
one("blind hole 8 deep, tap 10",[(0,0),(8,0),(8,12),(R,12),(R,4),(0,4)],5.05,True,10,12)
one("hole widened to 8 below 1 mm of land",[(0,0),(8,0),(8,12),(R,12),(R,11),(4,11),(4,2),(0,2)],5.05,True,8,12)
one("M9 tap in the hole drilled for M10 (8.5)",[(4.25,0),(8,0),(8,8),(4.25,8)],8.5,True,9,8,size="M9")
one("M7 tap in the hole drilled for M8 (6.8)",[(3.4,0),(8,0),(8,8),(3.4,8)],6.8,True,9,8,size="M7")
