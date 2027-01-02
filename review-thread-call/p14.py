from p10 import *
# which part of the turned nut: outer wall turned / bore drilled, and bore turned in a two-step ring
doc=newdoc(); r=doc.insert(Node.revolve(doc.insert(Node.polygon([(a*mm,b_*mm) for a,b_ in [(0,0),(8,0),(8,5),(0,5)]])),Pose2Def.moved("y"),doc.parse_formula("turn"))); b=doc.output(r,0)
d=cyl(doc,5.05,9); a=doc.place(d,doc.space(r),Placed.unmated(__import__("placing").moves(doc,axes_at((0,.007,0),(1,0,0),(0,0,1))))); cut=doc.insert(Node.subtract(b,a)); ev=evaluate(doc); print(err(ev,cut))
F=[x for x in ev.select_where(cut,Selector.of(NamePat.of_kind(EntityKind.Face)),[GeomPred.surface_kind(FLAT)]) if abs(ev.face_frame(cut,x).origin[1].in_unit(mm))<1e-6][0]
for g in ev.select_where(cut,Selector.of(NamePat.of_kind(EntityKind.Edge)),[GeomPred.curve_kind(CurveKind.Circle)]):
    if abs(ev.edge_frame(cut,g).origin[1].in_unit(mm))>1e-6: continue
    dd=load(doc.save()); t=dd.thread(cut,F,g,SCREW,length=6*mm,fit=.05*mm,hole=True); short("turned disc, drilled, tapped from -y",dd,t)
