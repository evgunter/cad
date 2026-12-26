from r import *
import re
section('RUN 6c vertex names on seam edges of an intersect, members reordered by an edit')
def f():
    doc=Doc()
    a=box(doc,-1,3,0,1,1);b=box(doc,0,2,-1,2,3); pb=against(doc,a,b,slid(0,0,-1))
    inner=doc.insert(Node.intersect([a,pb]))
    t=box(doc,-1,3,0.3,0.6,4); pt=against(doc,a,t,slid(0,0,0.5))   # slot across y edges at z=1
    t2=box(doc,-1,3,-1,2,0.3); pt2=against(doc,a,t2,slid(0,0,0.2)) # slot across the z edges
    n1=doc.insert(Node.subtract(inner,pt)); n2=doc.insert(Node.subtract(inner,pt2))
    r=[]
    for o in ([a,pb],[pb,a]):
        doc.apply(DocEdit.set_members(inner,o)); ev=evaluate(doc)
        d={V(ev.edge_frame(inner,e).origin):tuple(ev.edge_frame(inner,e).axis) for e in ev.all_edges(inner)}
        r.append([{v:V(ev.vertex_position(n,v)) for v in ev.all_vertices(n)} for n in (n1,n2)]+[sorted(ev.edge_frame(inner,e).axis for e in ev.all_edges(inner))])
    for i in (0,1):
        A,B=r[0][i],r[1][i]; print('  names',len(A),len(B),'both',len(set(A)&set(B)),'moved',[(A[v],B[v]) for v in A if v in B and A[v]!=B[v]][:8])
    print('  edge dirs same',r[0][2]==r[1][2])
    print([v for v in r[0][0] if 'Crossing' in v][0])
guard(f)
section('RUN 5b picks through edits: wall origin and axis, union order')
def scan(nm,mk):
    def g():
        doc=Doc();n=mk(doc);ev=evaluate(doc)
        s=[ev.face_frame(n,f).sense for f in ev.all_faces(n) if ev.face_carrier_kind(n,f)==SurfaceKind.Plane]
        print('  ',nm,'planes',len(s),'against',s.count(False))
    guard(g)
def b(doc): return box(doc,0,2,0,1,1)
def sh(doc):
    n=b(doc);ev=evaluate(doc);return doc.insert(Node.shell(n,L(.1),[ev.all_faces(n)[0]]))
def ch(doc):
    n=b(doc);ev=evaluate(doc);return doc.insert(Node.chamfer(n,L(.1),[ev.all_edges(n)[0]]))
def rv(ang):
    def g(doc):
        p=doc.insert(Node.polygon([(L(x),L(y)) for x,y in [(1,0),(2,0),(2,1),(1,1)]])); return doc.insert(Node.revolve(p,Pose2Def.moved('y',[L(0),L(0)]) if False else Pose2Def.axis('y') ,ang))
    return g
print([x for x in dir(Pose2Def) if x[0]!='_'])
for nm,mk in (('shell',sh),('chamfer',ch),('revolve full',rv(360*deg)),('revolve -90',rv(-90*deg)),('revolve 90',rv(90*deg))): scan(nm,mk)
