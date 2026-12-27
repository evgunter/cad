"""STEP and STL of a rod by its length and by its turns; a rod in an instanced part, and a diameter in one."""
import sys, math, re, tempfile; sys.path.insert(0,"crates/pncad-py/tests")
from pathlib import Path
from pncad import *
from measuring import pinned
UP=Pose2Def.moved("y")
def m6(d):
    return d.insert(Node.path(start((3*mm,0*mm)).line_to((3*mm,.125*mm)).line_to((2.459*mm,.4375*mm)).line_to((2.459*mm,.6875*mm)).line_to((3*mm,1*mm)).end()))
strip=lambda t: "\n".join(l for l in t.splitlines() if not l.startswith(("FILE_NAME","/*")))
for hand,L in ((1,1.5),(-1,2.0)):
    got=[]
    for far in ({"length":L*mm},{"turns":L}):
        d=Doc(); n=d.insert(Node.sweep(m6(d),SweepMotion.screw(ScrewStance.around(UP),hand*1*mm,**far)))
        ev=evaluate(d); b=ev.value(n).body()
        got.append((strip(ev.step_string(n)) if hasattr(ev,"step_string") else None, b.tessellate(.02*mm).to_stl_binary()))
    print("hand",hand,"length",L,"STEP same",got[0][0]==got[1][0],len(got[0][0] or ""),"STL same",got[0][1]==got[1][1],len(got[0][1]))
print("-- in a part")
p=Doc(); rod=p.insert(Node.sweep(m6(p),SweepMotion.screw(ScrewStance.around(UP),1*mm,length=1.5*mm)))
half=p.insert(Node.polygon([(x*mm,y*mm) for x,y in ((7,.9),(11,.9),(11,2),(7,2))]))
disc=p.insert(Node.revolve(half,Pose2Def.moved("y",(7*mm,0*mm)),Formula.angle_in(math.tau,rad)))
onto=[Mate(p.output(disc,1),p.output(rod,1),sense=MateSense.Same),MateValue(Coord.slide(),Formula.zero("length")),MateValue(Coord.spin(),Formula.zero("angle"))]
cut=p.insert(Node.subtract(p.output(rod,0),p.insert(Node.place(p.output(disc,0),p.space(rod),onto))))
p.set_product(p.place(cut,p.world)); own=pinned(evaluate(p).value(cut).body()).volume
pin=Doc(); b=pin.insert(Node.extrude(pin.insert(Node.profile(circle((0*mm,0*mm),2.05*mm))),Formula.length_in(5,mm))); pin.set_product(pin.place(b,pin.world))
W=Workspace.in_memory()
print([a for a in dir(W) if not a.startswith("_")])
refs=[]
for q in (p,pin):
    r=W.create(q,missing='refuse'); refs.append(r if isinstance(r,DocRef) else DocRef(q.id,W.current_pin(q.id)))
a=Doc()
F=Frame.rotate_then_translate((0.3,1.,.2),40*deg,(5*mm,-3*mm,2*mm))
from placing import moves
i=a.insert(Node.instantiate_part(refs[0],a.world,Placed.unmated(moves(a,F)))); j=a.insert(Node.instantiate_part(refs[1],a.world,Placed.unmated(moves(a,F))))
ev=evaluate(a,resolver=W); print("rod cut in the part",own,"instanced",pinned(ev.value(i).body()).volume)
seen={}
for f in ev.all_faces(j)+ev.all_edges(j):
    x=a.insert(Node.measure(MeasurePrimitive.diameter((j,f))))
    try: r=evaluate(a,resolver=W).value(x).measure().length
    except EvaluationError as e: r=re.sub("Measure \w+ failed: ","",str(e))[:40]
    seen[str(r)]=seen.get(str(r),0)+1
print(seen)
