"""Many lengths and climbs: the far cap stands at exactly the length written (beside), and the volume is the turns' own."""
import sys, math, random; sys.path.insert(0,"crates/pncad-py/tests")
from pncad import *
from measuring import pinned
UP=Pose2Def.moved("y"); random.seed(7); bad=0; n_=0; worst=0
for i in range(40):
    L=random.uniform(.05,24); c=random.choice([1,-1])*random.uniform(1.4,6)
    d=Doc(); s=d.insert(Node.polygon([(x*mm,y*mm) for x,y in ((4.5,-.5),(5.5,-.5),(5.5,.5),(4.5,.5))]))
    n=d.insert(Node.sweep(s,SweepMotion.screw(ScrewStance.beside(UP),c*mm,length=L*mm)))
    ev=evaluate(d)
    try: b=ev.value(n).body()
    except EvaluationError as e: print(L,c,str(e)[:160]); bad+=1; continue
    out=set()
    for f in ev.all_faces(n):
        try: out.add(ev.face_frame(n,f).origin[1].meters)
        except Exception: pass
    n_+=1; ok=sorted(out)==[0.0,(L*mm).meters]; bad+=not ok
    v=pinned(b).volume*1e9; w=5*math.tau*L/abs(c); worst=max(worst,abs(v-w)/w)
    if not ok: print("INEXACT",L,c,sorted(out))
print(n_,"built, bad",bad,"worst volume error, relative",worst)
