from r import *
from pncad import circle
section('RUN 9 one washer (r 1 to 2, 1 thick), turned and extruded: angle between its two flat faces, and floor to bore axis')
def ang(doc,n,sel):
    ev=evaluate(doc); a,b=sel(ev); k=doc.insert(Node.measure(MeasurePrimitive.angle((n,a),(n,b)))); return round(math.degrees(evaluate(doc).value(k).measure().value),6)
def flats(n,i):
    def f(ev):
        fs=[x for x in ev.all_faces(n) if ev.face_carrier_kind(n,x)==SurfaceKind.Plane]; fs.sort(key=lambda x:out(ev,n,x)[i]); print('    flat faces, outward',[out(ev,n,x) for x in fs],'chart sense',[ev.face_frame(n,x).sense for x in fs]); return fs[0],fs[-1]
    return f
def turned(pts):
    doc=Doc(); p=doc.insert(Node.polygon([(L(x),L(y)) for x,y in pts])); return doc,doc.insert(Node.revolve(p,Pose2Def.moved('y'),360*deg)),1
def extruded():
    doc=Doc(); a=doc.insert(Node.extrude(doc.insert(Node.profile(circle((0*m,0*m),2*m))),L(1))); b=doc.insert(Node.extrude(doc.insert(Node.profile(circle((0*m,0*m),1*m))),L(3)))
    return doc,doc.insert(Node.subtract(a,against(doc,a,b,slid(0,0,-1)))),2
R=[(1,0),(2,0),(2,1),(1,1)]
for nm,mk in (('turned',lambda:turned(R)),('turned, drawn the other way round',lambda:turned(R[::-1])),('extruded and bored',extruded)):
    def f():
        doc,n,i=mk(); ev=evaluate(doc); print(' ',nm,'vol',round(vol(ev,ev.value(n).body()),6)); print('    angle deg',ang(doc,n,flats(n,i)))
    guard(f)
section('RUN 9b a claim about it: a wedge cap at 80 deg, turned')
section('RUN 10 split at y=0 below a step, the ledge before the step climbing 0.3 eps/m through y=0 at x=0')
def g(x0,xs):
    doc=Doc(); e=float(getattr(doc.epsilon,'meters',doc.epsilon)); s=0.3*e
    n=prism(doc,[(x0,-1),(xs+1,-1),(xs+1,1),(xs,1),(xs,s*xs),(x0,s*x0)],1); ev=evaluate(doc)
    fl=[f for f in ev.all_faces(n) if out(ev,n,f)==(0.0,-1.0,0.0)][0]
    pl=PoseDef.slide(PoseDef.plane(n,fl),RoleRead(PoseDef.plane(n,fl),'normal'),L(-1.0))
    k=doc.insert(Node.split(n,pl)); ev=evaluate(doc)
    try: h=ev.value(k).split()
    except Exception as x: print('  ledge',x0,'to',xs,'refused:',str(x)[:260]); return
    for i in (0,1):
        o=doc.output(k,i); print('  ledge',x0,'to',xs,'half',i,'x of corners at y=0:',sorted({round(ev.vertex_position(o,v)[0].meters,4) for v in ev.all_vertices(o) if abs(ev.vertex_position(o,v)[1].meters)<1e-6}),'area',round(h[i].mass_properties(Settle.resolution(1e-6*m).within(4096.0)).enclosure.surface_area,6))
for a in ((-40,1),(-40,3),(-3,1),(-40,40),(-400,1),(-400,40)): guard(lambda:g(*a))
