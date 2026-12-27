"""Diameter: spheres whole and cut, ellipses, a fillet's faces, a family, and a cylinder of radius near the tolerance."""
import sys, math, re; sys.path.insert(0,"crates/pncad-py/tests")
from pncad import *
from pncad import m, mm
def sweep_all(what,d,n):
    seen={}; ev=evaluate(d)
    try: fs=ev.all_faces(n); es=ev.all_edges(n)
    except EvaluationError as e: print("==",what,str(e)[:300]); return
    for k,cells in (("face",fs),("edge",es)):
        for f in cells:
            x=d.insert(Node.measure(MeasurePrimitive.diameter((n,f))))
            try: r=repr(evaluate(d).value(x).measure().length.meters)
            except EvaluationError as e: r=re.sub(r"Measure [0-9a-f]{12} failed: | Recourse.*","",str(e))
            seen[k,r]=seen.get((k,r),0)+1
    print("==",what); [print("  ",c,*a) for a,c in sorted(seen.items())]
Y=Pose2Def.moved("y")
d=Doc(); semi=start((0*mm,-3*mm)).arc_to(Center(c=(0*mm,0*mm),winding=ArcSweep.Ccw,p=(0*mm,3*mm))).line_to(Start)
b=d.insert(Node.revolve(d.insert(Node.profile(semi)),Y,Formula.angle_in(2*math.pi,rad))); ball=d.place(d.output(b,0),d.world)
sweep_all("ball of radius 3 mm",d,ball)
box=d.insert(Node.extrude(d.insert(Node.polygon([(x*mm,y*mm) for x,y in ((0,0),(9,0),(9,9),(0,9))])),Formula.length_in(9,mm)))
sweep_all("ball with an octant cut",d,d.insert(Node.subtract(ball,d.place(box,d.world))))
d=Doc(); o=d.insert(Node.extrude(d.insert(Node.profile(ellipse((0*mm,0*mm),(1,0),3*mm,2*mm))),Formula.length_in(5,mm))); sweep_all("elliptic cylinder",d,o)
d=Doc(); box=d.insert(Node.extrude(d.insert(Node.polygon([(x*mm,y*mm) for x,y in ((0,0),(9,0),(9,9),(0,9))])),Formula.length_in(9,mm)))
f=d.insert(Node.fillet(box,1*mm,evaluate(d).all_edges(box))); sweep_all("box, every edge rounded 1 mm",d,f)
d=Doc(); c=d.insert(Node.extrude(d.insert(Node.profile(circle((0*mm,0*mm),2*mm))),Formula.length_in(5,mm)))
s=d.insert(Node.shell(c,.5*mm,[x for x in evaluate(d).all_faces(c) if "Cap" in x][:1])); sweep_all("cup",d,s)
