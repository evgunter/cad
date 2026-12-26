from r import *
section('RUN 7 split at y=0 of a bar whose top climbs 0.3 eps a metre through y=0 at x=0')
def g(x1,x0=-40.0):
    doc=Doc(); e=doc.epsilon.meters if hasattr(doc.epsilon,'meters') else float(doc.epsilon)
    s=0.3*e
    n=prism(doc,[(x0,-1),(x1,-1),(x1,s*x1),(x0,s*x0)],1); ev=evaluate(doc)
    fl=[f for f in ev.all_faces(n) if out(ev,n,f)==(0.0,-1.0,0.0)][0]
    pl=PoseDef.slide(PoseDef.plane(n,fl),RoleRead(PoseDef.plane(n,fl),'normal'),L(-1.0))
    k=doc.insert(Node.split(n,pl)); ev=evaluate(doc)
    try: h=ev.value(k).split()
    except Exception as x: print('  bar to x =',x1,'refused:',str(x)[:220]); return
    for i in (0,1):
        o=doc.output(k,i)
        if h[i] is None: print('  bar to x =',x1,'half',i,'empty'); continue
        print('  bar to x =',x1,'half',i,'corners x,y/eps',sorted({(round(ev.vertex_position(o,v)[0].meters,4),round(ev.vertex_position(o,v)[1].meters/e,3)) for v in ev.all_vertices(o)}))
for x in (1.0,3.0,40.0): guard(lambda:g(x))
section('plane senses, revolves')
def rv(ang):
    def f():
        doc=Doc(); p=doc.insert(Node.polygon([(L(x),L(y)) for x,y in [(1,0),(2,0),(2,1),(1,1)]])); n=doc.insert(Node.revolve(p,Pose2Def.moved('y'),ang)); ev=evaluate(doc)
        s=[ev.face_frame(n,x).sense for x in ev.all_faces(n) if ev.face_carrier_kind(n,x)==SurfaceKind.Plane]; print('  ',ang,'planes',len(s),'against',s.count(False))
    return f
for a in (360*deg,90*deg,-90*deg): guard(rv(a))
