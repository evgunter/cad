from r import *
from pncad import circle
section('RUN 11 a 4x4x1 plate with a round hole; the drill placed as drawn, or turned a quarter about its own axis')
def go(turn):
    doc=Doc(); a=box(doc,0,4,0,4,1); d=doc.insert(Node.extrude(doc.insert(Node.profile(circle((0*m,0*m),0.5*m))),L(3)))
    F=([MateValue(Coord.spin('z'),Formula.turn_over(4))] if turn else [])+[MateValue(Coord.slide(c),L(v)) for c,v in (('x',2),('y',2),('z',-1))]
    n=doc.insert(Node.subtract(a,doc.place(d,doc.space(a),Placed.unmated(F)))); ev=evaluate(doc)
    vs={V(ev.vertex_position(n,v)):v for v in ev.all_vertices(n)}
    rim=sorted(p for p in vs if 1<p[0]<3 and p[2]==1.0); print('  turned' if turn else '  as drawn','V',len(vs),'E',len(ev.all_edges(n)),'F',len(ev.all_faces(n)),'rim vertices',rim)
    if not rim: return
    c=vs[(0.0,0.0,1.0)]
    wall=[f for f in ev.all_faces(n) if out(ev,n,f)==(-1.0,0.0,0.0) and ev.face_carrier_kind(n,f)==SurfaceKind.Plane][0]
    vg=ev.select_where(n,Selector.of(NamePat.of_kind(EntityKind.Vertex)),[GeomPred.plane_distance(wall,Cmp.Less,L(-1.8)),GeomPred.plane_distance(wall,Cmp.Greater,L(-2.2))])
    print('    vertices 1.8 to 2.2 m from the x=0 wall',len(vg))
    k=doc.insert(Node.measure(MeasurePrimitive.distance((n,c),(n,vs[rim[0]]))))
    print('    distance corner to rim vertex',evaluate(doc).value(k).measure().value)
for t in (0,1): guard(lambda:go(t))
section('RUN 12 STEP round trip and export')
