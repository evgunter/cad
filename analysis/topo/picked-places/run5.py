from r import *
import re
strip=lambda v:re.sub(r'(\d+):[0-9a-f]+',r'\1',v)
def go(order):
    doc=Doc()
    a=box(doc,0,4,0,2,1); b=box(doc,-1,5,1,3,2)
    pb=against(doc,a,b,slid(0,0,0.5))
    inner=doc.insert(Node.union([a,pb] if order==0 else [pb,a]))
    t=box(doc,1,3,0.5,1.5,1); pt=against(doc,a,t,slid(0,0,0.75))
    n=doc.insert(Node.subtract(inner,pt)); ev=evaluate(doc)
    return {strip(v):V(ev.vertex_position(n,v)) for v in ev.all_vertices(n)}
section('RUN 6b vertex names, node ids kept, content hashes dropped')
A=go(0);B=go(1)
print('  names',len(A),len(B),'in both',len(set(A)&set(B)))
for v in A:
    if v in B and A[v]!=B[v]: print('  MOVED',A[v],'->',B[v],re.findall(r'"sense":[^}]*',v)[-1:], [k for k in ('Seam','Crossing') if k in v])
print('  only in one order:',[A[v] for v in A if v not in B],[B[v] for v in B if v not in A])
section('plane senses over other operations')
def scan(nm,mk):
    def f():
        doc=Doc();n=mk(doc);ev=evaluate(doc)
        s=[ev.face_frame(n,f).sense for f in ev.all_faces(n) if ev.face_carrier_kind(n,f)==SurfaceKind.Plane]
        print('  ',nm,'planes',len(s),'against',s.count(False))
    guard(f)
print([x for x in dir(Node) if not x.startswith('_')])
def b(doc): return box(doc,0,2,0,1,1)
import inspect
