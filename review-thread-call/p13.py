from p10 import *
import sys
def fix(d,t):
    (ref,mt),(_,sp)=d.bundle(t.placed)
    d.set_constraints(t.placed,[Mate(mt.on,mt.to,sense=MateSense.Same,orient=Orientation("+x","-z")),MateValue(Coord.spin(),d.parse_formula("0"))if False else MateValue(Coord.spin(),Formula.zero("angle"))])
# extruded plate placed with end +y: refused as written, built with the orientation the refusal names?
doc=newdoc(); b=plate(doc,5.05,5); p=doc.output(placed(doc,b,axes_at((0,0,0),(1,0,0),(0,0,-1))),0); en=top(doc,p); t=doc.thread(p,*en,SCREW,length=6*mm,fit=.05*mm,hole=True); short("plate +y as written",doc,t); fix(doc,t); short("plate +y, orientation written by hand",doc,t)
# turned ring bored by revolve, tapped by +y with the fix
doc=newdoc(); r=doc.insert(Node.revolve(doc.insert(Node.polygon([(a*mm,b_*mm) for a,b_ in ring(2.525,8,5)])),Pose2Def.moved("y"),doc.parse_formula("turn"))); b=doc.output(r,0); ev=evaluate(doc)
F=[a for a in ev.select_where(b,Selector.of(NamePat.of_kind(EntityKind.Face)),[GeomPred.surface_kind(FLAT)]) if abs(ev.face_frame(b,a).origin[1].in_unit(mm)-5)<1e-6][0]
for g in ev.select_where(b,Selector.of(NamePat.of_kind(EntityKind.Edge)),[GeomPred.curve_kind(CurveKind.Circle)]):
    if abs(ev.edge_frame(b,g).origin[1].in_unit(mm)-5)>1e-6: continue
    dd=load(doc.save()); t=dd.thread(b,F,g,SCREW,length=6*mm,fit=.05*mm,hole=True); fix(dd,t); short("turned ring +y, fixed",dd,t)
# a turned disc drilled by an extruded cylinder
doc=newdoc(); r=doc.insert(Node.revolve(doc.insert(Node.polygon([(a*mm,b_*mm) for a,b_ in [(0,0),(8,0),(8,5),(0,5)]])),Pose2Def.moved("y"),doc.parse_formula("turn"))); b=doc.output(r,0)
# a tap put by hand, as the sweep alone: does main cut a revolved bore?
