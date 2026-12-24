from mug import *
from pncad import SurfaceKind
seam=float(sys.argv[1]); d=Doc()
tube=d.insert(Node.tube(L(.025),TubeWindow.full(),L(.005)))
c,s=(1.,0.) if seam==0 else (-1.,0.)
h=placed(d,tube,axes_at((.04,0,.045),(c,0,0),(0,0,c)))
outer=cyl(d,.04,.09); inner=cyl(d,.037,.09,slid(0,0,.004)); v=S(d,U(d,outer,h),inner)
ev=evaluate(d); print('ok',ev.succeeded(v))
tor=[f for f in ev.all_faces(v) if ev.face_carrier_kind(v,f)==SurfaceKind.Torus]
def fr(e):
    try: ev.edge_frame(v,e); return False
    except Exception: return True
es=[e for e in ev.all_edges(v) if fr(e)]
f=d.insert(Node.fillet(v,L(.001),es[:1])); ev2=evaluate(d,prior=ev)
try: ev2.value(f)
except Exception as x: print('fillet:',re.sub(r'\s+',' ',str(x))[-420:])
for x in ('DocEdit',):
    d.apply(DocEdit.set_param(tube,'tube_major_radius',L(.028)))
ev3=evaluate(d); print('edited ok',ev3.succeeded(v),[repr(ev3.resolve(v,t))[:60] for t in tor],[repr(ev3.resolve(v,t))[:30] for t in es])
