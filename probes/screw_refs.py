"""How Python names a cell of a screw's or a revolve's body once it defines several outputs."""
import sys; sys.path.insert(0,"crates/pncad-py/tests")
import math
from pncad import *
Y=Pose2Def.moved("y")
def sq(d): return d.insert(Node.polygon([(x*mm,y*mm) for x,y in ((4.5,-.5),(5.5,-.5),(5.5,.5),(4.5,.5))]))
for what,mk in (("screw",lambda d: Node.sweep(sq(d),SweepMotion.screw(ScrewStance.beside(Y),2*mm,.25))),("revolve",lambda d: Node.revolve(sq(d),Y,90*deg))):
    d=Doc(); n=d.insert(mk(d)); ev=evaluate(d); f=ev.all_faces(n)[0]; g=ev.all_faces(n)[1]; e=ev.all_edges(n)[0]
    print(what,[ (v.kind if hasattr(v,'kind') else v) for v in d.outputs(n)] if hasattr(d,'outputs') else '')
    for form,at in (("node",n),("var",d.output(n,0))):
        for name,do in (
            ("distance",lambda: Node.measure(MeasurePrimitive.distance((at,f),(at,g)))),
            ("diameter",lambda: Node.measure(MeasurePrimitive.diameter((at,e)))),
            ("solids",lambda: Node.measure(MeasurePrimitive.solids(at))),
            ("fillet",lambda: Node.fillet(at,.05*mm,[e])),
            ("shell",lambda: Node.shell(at,.05*mm,[f])),
            ("place",lambda: None),
            ("clearance",lambda: Node.clearance((at,[f]),(at,[g]),Formula.length_in(.1,mm))),
            ("union",lambda: Node.union([at])),
            ("mirror/plane",lambda: Node.mirror(at,PoseDef.plane(at,f))),
            ("axis",lambda: Node.measure(MeasurePrimitive.distance(PoseDef.axis(at,f),(at,g)))),
        ):
            try:
                if name=="place": d.place(at,d.world); print("  ",form,name,"ok"); continue
                d.insert(do()); print("  ",form,name,"ok")
            except Exception as x: print("  ",form,name,type(x).__name__,str(x)[:260])
