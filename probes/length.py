"""Probes of a screw written by its length (PR 11899)."""
import sys, math, os
sys.path.insert(0, "crates/pncad-py/tests")
import pncad
from pncad import *
from measuring import pinned
UP = Pose2Def.moved("y")
def thread(doc, hand=1, side=1):
    pts=[(3,0),(3,.125),(2.459,.4375),(2.459,.6875),(3,1)]
    c=start((side*3*mm,0*mm))
    for x,y in pts[1:]: c=c.line_to((side*x*mm,hand*y*mm))
    return doc.insert(Node.path(c.end()))
def rod(doc, hand=1, **far):
    return doc.insert(Node.sweep(thread(doc,1), SweepMotion.screw(ScrewStance.around(UP), hand*1*mm, **far)))
def wire(doc):
    return doc.insert(Node.polygon([(x*mm,y*mm) for x,y in ((4.5,-.5),(5.5,-.5),(5.5,.5),(4.5,.5))]))
def spring(doc, climb, **far):
    return doc.insert(Node.sweep(wire(doc), SweepMotion.screw(ScrewStance.beside(UP), climb, **far)))
def bar(doc, climb, **far):
    s=doc.insert(Node.polygon([(x*mm,y*mm) for x,y in ((-4,-4),(4,-4),(4,4),(-4,4))]))
    return doc.insert(Node.sweep(s, SweepMotion.screw(ScrewStance.across((1*mm,0*mm)), climb, **far)))
def ends(ev, n, k):
    out=set()
    for f in ev.all_faces(n):
        try: fr=ev.face_frame(n,f)
        except Exception: continue
        out.add(fr.origin[k].meters)
    return sorted(out)
def msg(doc,n):
    try: evaluate(doc).value(n); return "BUILDS"
    except EvaluationError as e: return f"{e.kind}/{getattr(e,'inner_kind',None)}: {e}"
print("-- exact ends")
bad=0
for name,mk,k in (("rod",lambda d,L,h: rod(d,h,length=L),1),("spring",lambda d,L,h: spring(d,h*1.7*mm,length=L),1),("bar",lambda d,L,h: bar(d,h*83*mm,length=L),2)):
    for L in (0.1,0.37,1.0,1/3,2.0,5.0,7.3,30.0):
        for h in (1,-1):
            d=Doc(); n=mk(d,L*mm,h); r=msg(d,n)
            if r!="BUILDS": print(name,L,h,r[:300]); continue
            e=ends(evaluate(d),n,k); want=(L*mm).meters
            ok = e==[0.0,want]
            bad += not ok
            if not ok: print("INEXACT",name,L,h,e,want)
print("bad",bad)
print("-- against turns: volume, area, cut, stl")
for L,t,h in ((1.5,1.5,1),(3.0,3.0,-1),(0.5,0.5,1)):
    res=[]
    for far in ({"length":L*mm},{"turns":t}):
        d=Doc(); n=rod(d,h,**far)
        half=d.insert(Node.polygon([(x*mm,y*mm) for x,y in ((0,.9*L),(4,.9*L),(4,2*L),(0,2*L))]))
        disc=d.insert(Node.revolve(half,UP,Formula.angle_in(math.tau,rad)))
        cut=d.insert(Node.subtract(d.place(d.output(n,0),d.world),d.place(d.output(disc,0),d.world)))
        ev=evaluate(d); 
        try:
            b=ev.value(n).body(); c=ev.value(cut).body(); p,q=pinned(b),pinned(c)
            stl=len(b.tessellate(0.05*mm).to_stl_binary()) if hasattr(b,'tessellate') else None
            res.append((p.volume,p.surface_area,q.volume,stl))
        except Exception as e: res.append(repr(e)[:300])
    print(L,h,res)
print("-- refusals")
for far in ({"length":0*mm},{"length":-3*mm},{"length":1e-9*mm},{"length":1e-6*mm},{"length":3e-6*mm},{"length":1e-5*mm},{"length":5*m},{"length":0.69*m},{"turns":690},{"length":1e300*m},{"turns":0},{"turns":-1},{"turns":1e300}):
    d=Doc(); n=rod(d,1,**far); print(far, "->", msg(d,n)[:420])
for v in (float("nan"),float("inf")):
    try: d=Doc(); n=rod(d,1,length=v*mm); print(v,msg(d,n))
    except Exception as e: print(v,type(e).__name__,e)
for far in ({"length":3.0},{"length":3},{"length":True},{"turns":3*mm},{"turns":None},{"turns":1,"length":None}):
    try: d=Doc(); n=rod(d,1,**far); print(far,msg(d,n)[:100])
    except Exception as e: print(far,type(e).__name__,str(e)[:300])
print("-- formula and variable")
d=Doc(); d.apply(DocEdit.declare_var(VarName("L"),FreeVar.length(2*mm)))
n=spring(d,2*mm,length=d.parse_formula("L * 2 - 1 mm")); print(ends(evaluate(d),n,1))
d.apply(DocEdit.set_var_value(VarName("L"),FreeValue.length(3*mm))) if hasattr(FreeValue,'length') else None
print(ends(evaluate(d),n,1)); d.apply(DocEdit.set_param(n,"climb",4*mm)); print(ends(evaluate(d),n,1), pinned(evaluate(d).value(n).body()).volume*1e9, 5*5/4*math.tau)
print("repr", SweepMotion.screw(ScrewStance.around(UP),1*mm,length=3*mm), d.slot(n,"length"), d.slot(n,"turns"))
try: d.apply(DocEdit.set_param(n,"turns",3)); print("SET turns ACCEPTED")
except Exception as e: print("set turns on a length screw:",e)
