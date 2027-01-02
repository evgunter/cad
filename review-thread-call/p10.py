import sys; sys.path.insert(0,"cad/crates/pncad-py/tests")
from p2_wrong import *
from placing import axes_at, placed
def short(label,doc,t):
    ev=evaluate(doc); e=err(ev,t.body); c=checks(ev,t); print(f"[{label}]","built" if not e else "NO: "+e[-330:],"" if not e and not all(x.startswith("OK") for x in c) else ("ALL HOLD" if not e else ""),[x[:30] for x in c], "" if e else round(mvol(*mesh(ev,t.body,.005)),3),flush=True); return ev
# turned parts: revolved about y
def ring(ri,ro,h,lo=0): return [(ri,lo),(ro,lo),(ro,h),(ri,h)]
def turned(label,pts,z,hole_,L,size="M6",d=None):
    for base in (None,):
        doc=newdoc(size); r=doc.insert(Node.revolve(doc.insert(Node.polygon([(a*mm,b*mm) for a,b in pts])),Pose2Def.moved("y"),doc.parse_formula("turn"))); b=doc.output(r,0); ev=evaluate(doc)
        F=[a for a in ev.select_where(b,Selector.of(NamePat.of_kind(EntityKind.Face)),[GeomPred.surface_kind(FLAT)]) if abs(ev.face_frame(b,a).origin[1].in_unit(mm)-z)<1e-6]
        E_=[g for g in ev.select_where(b,Selector.of(NamePat.of_kind(EntityKind.Edge)),[GeomPred.curve_kind(CurveKind.Circle)]) if abs(ev.edge_frame(b,g).origin[1].in_unit(mm)-z)<1e-6]
        for g in E_:
            dd=load(doc.save()); t=dd.thread(b,F[0],g,SCREW,length=L*mm,fit=.05*mm,hole=hole_); c=checks(evaluate(dd),t)
            if abs(float(c[0].split("(")[1].split(" ")[0])-d)<1e-6: short(label,dd,t); return
    print(label,"none",len(F),len(E_))
if "y" in sys.argv:
    turned("turned nut blank, tapped from its top (+y)",ring(2.525,8,5),5,True,6,d=5.05)
    turned("turned nut blank, tapped from its bottom (-y)",ring(2.525,8,5),0,True,6,d=5.05)
    turned("turned bar, its top (+y)",[(0,0),(3,0),(3,12),(0,12)],12,False,5,d=6)
    turned("turned bar, its bottom (-y)",[(0,0),(3,0),(3,12),(0,12)],0,False,5,d=6)
    for nm,x,y in (("+y",(1,0,0),(0,0,-1)),("-y",(1,0,0),(0,0,1)),("+x",(0,1,0),(0,0,1)),("z",(1,0,0),(0,1,0))):
        for h in (True,False):
            doc=newdoc(); b=plate(doc,5.05,5) if h else cyl(doc,6,12); p=doc.output(placed(doc,b,axes_at((0,0,0),x,y)),0); ev=evaluate(doc)
            en=top(doc,p,ev=ev); n=ev.face_frame(p,en[0]).axis
            t=doc.thread(p,*en,SCREW,length=(6 if h else 5)*mm,fit=.05*mm,hole=h); short(f"extruded {'plate' if h else 'bar'} placed, end's normal {nm} (x,y,z of the end {[round(float(c),3) for c in n]})",doc,t)
if "h" in sys.argv:
    for size,d in (("M9",8.5),("M7",6.8),("M4.5",4.2),("M4",3.75),("M18",17.5),("M22",21)):
        doc=newdoc(size); D,Pt=TABLE[size]; b=plate(doc,d,2*Pt,side=2*D); t=doc.thread(b,*top(doc,b),SCREW,length=3*Pt*mm,fit=.05*mm,hole=True); short(f"{size} in a hole of {d}: overlap {(D-.05-d)/2:.3f} of {DEPTH*Pt:.3f} = {100*(D-.05-d)/2/(DEPTH*Pt):.0f}%",doc,t)
    def blind(d,deep,L,land=None):
        doc=newdoc(); blk=doc.insert(Node.extrude(doc.insert(Node.profile([rectangle(ZERO,20*mm,20*mm)])),12*mm)); ev=evaluate(doc)
        a=doc.place(cyl(doc,d,deep+3),blk,Placed.unmated([MateValue(Coord.slide("z"),(12-deep)*mm)])); cut=doc.insert(Node.subtract(blk,a))
        if land: a=doc.place(cyl(doc,land,11-2),blk,Placed.unmated([MateValue(Coord.slide("z"),2*mm)])); cut=doc.insert(Node.subtract(cut,a))
        ev=evaluate(doc); F=[x for x in ev.select_where(cut,Selector.of(NamePat.of_kind(EntityKind.Face)),[GeomPred.surface_kind(FLAT)]) if abs(ev.face_frame(cut,x).origin[2].in_unit(mm)-12)<1e-6]
        G=[x for x in ev.select_where(cut,Selector.of(NamePat.of_kind(EntityKind.Edge)),[GeomPred.curve_kind(CurveKind.Circle)]) if abs(ev.edge_frame(cut,x).origin[2].in_unit(mm)-12)<1e-6]
        t=doc.thread(cut,F[0],G[0],SCREW,length=L*mm,fit=.05*mm,hole=True); ev=short(f"blind hole {d} x {deep}, tap {L}, widened below to {land}",doc,t); 
        if not err(ev,t.body):
            V,T=mesh(ev,t.body,.01); r=np.hypot(V[:,0],V[:,1]); print("    lowest point inside r<3.1:",V[(r<3.1)&(V[:,2]>.01)][:,2].min())
    blind(5.05,8,5); blind(5.05,8,10); blind(5.05,8,7,None); blind(5.05,1.5,8,None)
    doc=newdoc(); blk=plate(doc,5.05,1); 
