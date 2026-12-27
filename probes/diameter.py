"""Probes of the diameter measure (PR 11900)."""
import sys, math, re
sys.path.insert(0, "crates/pncad-py/tests")
from pncad import *
from pncad import m, mm
from measuring import pinned
from placing import placed, plane_on
F=Selector.of(NamePat.of_kind(EntityKind.Face)); E=Selector.of(NamePat.of_kind(EntityKind.Edge))
def ask(doc,n,cell,**k):
    x=doc.insert(Node.measure(MeasurePrimitive.diameter((n,cell))))
    try: return evaluate(doc,**k).value(x).measure().length.meters
    except EvaluationError as e: return re.sub(r"Measure [0-9a-f]{12} failed: ","",f"{e.kind}: {e}")
def sweep_all(what,doc,n,**k):
    try: ask(doc,n,evaluate(doc).all_faces(n)[0])
    except EditError as e: print("  (",what,"named alone:",str(e)[:60],") read through a copy"); n=doc.place(doc.output(n,0),doc.world)
    ev=evaluate(doc,**k); seen={}
    for f in ev.all_faces(n):
        r=ask(doc,n,f,**k); seen.setdefault(("face",str(r)),0); seen[("face",str(r))]+=1
    for e in ev.all_edges(n):
        r=ask(doc,n,e,**k); seen.setdefault(("edge",str(r)),0); seen[("edge",str(r))]+=1
    print("==",what); [print("  ",c,*a) for a,c in sorted(seen.items())]
def rect(d,x0,x1,y0,y1): return d.insert(Node.polygon([(x*mm,y*mm) for x,y in ((x0,y0),(x1,y0),(x1,y1),(x0,y1))]))
def cyl(d,cx,r,h,cy=0): return d.insert(Node.extrude(d.insert(Node.profile(circle((cx*mm,cy*mm),r*mm))),Formula.length_in(h,mm)))
def world(d,b): return d.place(b,d.world)
Y=Pose2Def.moved("y"); full=Formula.angle_in(math.tau,rad)
d=Doc(); n=cyl(d,0,3.1,10); sweep_all("pin 6.2",d,n)
# plate with a hole, hole cut by a slot; pin cut to a D
d=Doc(); plate=d.insert(Node.extrude(rect(d,-10,10,-10,10),Formula.length_in(5,mm)))
hole=d.insert(Node.subtract(world(d,plate),world(d,d.insert(Node.extrude(d.insert(Node.profile(circle((0*mm,0*mm),2.05*mm))),Formula.length_in(5,mm))))))
sweep_all("plate with 4.1 hole",d,hole)
slot=d.insert(Node.extrude(rect(d,0,12,-1,1),Formula.length_in(5,mm)))
s=d.insert(Node.subtract(hole,world(d,slot))); sweep_all("hole with a slot through its wall",d,s)
d=Doc(); pin=cyl(d,0,3.1,10); flat=d.insert(Node.extrude(rect(d,1,5,-5,5),Formula.length_in(10,mm)))
s=d.insert(Node.subtract(world(d,pin),world(d,flat))); sweep_all("D pin",d,s)
# mirror and pattern
for what,nrm in (("x",(-1.,0.,0.)),("z",(0.,0.,-1.))):
    d=Doc(); pin=cyl(d,0,3.1,10); flat=d.insert(Node.extrude(rect(d,-9,-1,-5,5),Formula.length_in(10,mm)))
    try:
        mi=d.insert(Node.mirror(pin,plane_on(d,pin,(0.,0.,0.),nrm))); sweep_all("mirror "+what,d,mi)
    except Exception as e: print("mirror",what,type(e).__name__,str(e)[:200])
# revolved shapes: cone, torus, sphere
d=Doc(); cone=d.insert(Node.revolve(rect(d,1,2,0,3),Y,full)); 
tri=d.insert(Node.revolve(d.insert(Node.polygon([(x*mm,y*mm) for x,y in ((1,0),(4,0),(2,3),(1,3))])),Y,full)); sweep_all("cone",d,tri)
to=d.insert(Node.revolve(d.insert(Node.profile(circle((5*mm,0*mm),1*mm))),Y,full)); sweep_all("torus",d,to)
half=d.insert(Node.path(start((0*mm,0*mm)).line_to((1*mm,0*mm)).end())) 
# ellipse edge: cylinder cut by a leaning plane through a tilted block
d=Doc(); pin=world(d,cyl(d,0,3,20)); 
blk=d.insert(Node.extrude(rect(d,-20,20,-20,20),Formula.length_in(20,mm)))
S=0
tilt=placed(d,blk,Frame.point_at((0*mm,0*mm,10*mm),(3*mm,0*mm,20*mm),(0.,1.,0.)))
try: sweep_all("leaning cut",d,d.insert(Node.subtract(pin,tilt)))
except Exception as e: print("lean",e)
# a screw's walls
d=Doc(); w=d.insert(Node.profile([circle((5*mm,0*mm),.5*mm)])); r=d.insert(Node.sweep(w,SweepMotion.screw(ScrewStance.beside(Y),2*mm,0.25))); sweep_all("round wire spring",d,r)
p=d.insert(Node.path(start((0*mm,0*mm)).line_to((9*mm,0*mm)).end())); r=d.insert(Node.sweep(d.insert(Node.profile([circle((0*mm,0*mm),.5*mm)])),SweepMotion.path(p,Formula.zero("angle")))); sweep_all("round path sweep",d,r)
# vertices, bodies, poses, two faces
d=Doc(); pin=cyl(d,0,3,5); ev=evaluate(d); fs=ev.select_where(pin,F,[GeomPred.surface_kind(SurfaceKind.Cylinder)])
for what,mk in (("body",lambda: pin),("vertex",lambda:(pin,ev.all_vertices(pin)[0]) if hasattr(ev,'all_vertices') else (pin,'?')),("axis",lambda:PoseDef.axis(pin,fs[0])),("two",lambda:((pin,fs[0]),(pin,fs[1])))):
    try: print(what, d.insert(Node.measure(MeasurePrimitive.diameter(mk()))))
    except Exception as e: print(what,type(e).__name__,str(e)[:300])
# scatter: monte carlo
d=Doc(); d.apply(DocEdit.declare_var(VarName("r"),FreeVar.length(3*mm,Distribution.uniform(-0.1*mm,0.2*mm))))
b=d.insert(Node.extrude(d.insert(Node.profile(circle((0*mm,0*mm),d.parse_formula("r")))),Formula.length_in(5,mm))); ev=evaluate(d)
c=ev.select_where(b,F,[GeomPred.surface_kind(SurfaceKind.Cylinder)])[0]
x=d.insert(Node.measure(MeasurePrimitive.diameter((b,c)))); a=d.insert(Node.assertion(d.output(x),AssertionRelation.AtMost,d.parse_formula("6.3 mm")))
rep=monte_carlo(d,analyzed_box(d)); print("mc",rep.render()[:1200])
for f in ("stackup","tolerance_report","analyze","drive"):
    print(f, hasattr(__import__("pncad"),f))
