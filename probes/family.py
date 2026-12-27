"""A family of screws, revolves and extrudes, read whole by node."""
import sys; sys.path.insert(0,"crates/pncad-py/tests")
from pncad import *
Y=Pose2Def.moved("y")
def sq(d): return d.insert(Node.polygon([(x*mm,y*mm) for x,y in ((4.5,-.5),(5.5,-.5),(5.5,.5),(4.5,.5))]))
def by(d,k,a,b): return d.parse_formula(f"{a} + scalar(k) * {b}")
KIND={"screw":lambda d,k,s: Node.sweep(s,SweepMotion.screw(ScrewStance.beside(Y),by(d,k,"2 mm","1 mm"),.25)),"revolve":lambda d,k,s: Node.revolve(s,Y,by(d,k,"90 deg","10 deg")),"extrude":lambda d,k,s: Node.extrude(s,by(d,k,"1 mm","1 mm"))}
F=Selector.of(NamePat.of_kind(EntityKind.Face))
for what,mk in KIND.items():
    d=Doc(); s=sq(d); fam=d.each(2,lambda k: d.insert(mk(d,k,s))); ev=evaluate(d)
    print("==",what,ev.value(fam).kind,[v for v in d.outputs(fam)] if hasattr(d,"outputs") else "")
    ways={"all_faces":lambda: len(ev.all_faces(fam)),"select":lambda: len(ev.select(fam,F)),"all_faces(output 0)":lambda: len(ev.all_faces(d.output(fam,0))),
      "all_faces(output 1)":lambda: len(ev.all_faces(d.output(fam,1))),"all_faces(output 2)":lambda: len(ev.all_faces(d.output(fam,2))),
      "union":lambda: (lambda u:(evaluate(d).value(u).kind))(d.insert(Node.union(d.output(fam,0)))),
      "resolve a name of the family":lambda: str(ev.resolve(fam,(evaluate(d).all_faces(d.output(fam,0)))[0]))[:90],
      "second evaluate":lambda: evaluate(d,prior=ev).value(fam).kind,
      "product":lambda: str(d.product())[:80] if hasattr(d,"product") else "no such",
      "part":lambda: load(d.save()) and "ok"}
    for w,f in ways.items():
        try: print("  ",w,"->",f())
        except BaseException as x: print("  ",w,type(x).__name__,str(x)[:230])
