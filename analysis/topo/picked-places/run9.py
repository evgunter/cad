from r import *
from pncad import circle
section('RUN 9 one washer (r 1 to 2, 1 thick), turned and extruded: angle between its two flat faces')
def go(nm,turned,pts=None):
    doc=Doc()
    if turned:
        p=doc.insert(Node.polygon([(L(x),L(y)) for x,y in pts])); n0=doc.insert(Node.revolve(p,Pose2Def.moved('y'),360*deg)); n=doc.output(n0,0); i=1
    else:
        a=doc.insert(Node.extrude(doc.insert(Node.profile(circle((0*m,0*m),2*m))),L(1))); b=doc.insert(Node.extrude(doc.insert(Node.profile(circle((0*m,0*m),1*m))),L(3)))
        n=n0=doc.insert(Node.subtract(a,against(doc,a,b,slid(0,0,-1)))); i=2
    ev=evaluate(doc); fs=[x for x in ev.all_faces(n) if ev.face_carrier_kind(n,x)==SurfaceKind.Plane]; fs.sort(key=lambda x:out(ev,n,x)[i])
    q=n[()] if turned else n
    k=doc.insert(Node.measure(MeasurePrimitive.angle((q,fs[0]),(q,fs[-1]))))
    g=doc.insert(Node.measure(MeasurePrimitive.distance((q,fs[0]),(q,fs[-1]))))
    e2=evaluate(doc)
    def rd(k):
        try: return e2.value(k).measure().value
        except Exception as x: return 'refused '+str(x)[:100]
    A=rd(k); print('  %-28s vol %.6f outward %s angle %s deg, distance %s'%(nm,vol(ev,ev.value(n0).body()),[out(ev,n,f) for f in fs],A if isinstance(A,str) else round(math.degrees(A),6),rd(g)))
R=[(1,0),(2,0),(2,1),(1,1)]
for a in (('turned',1,R),('turned, drawn other way',1,R[::-1]),('extruded and bored',0)): guard(lambda:go(*a))
