from r import *
section('RUN 6 names of the two crossings of a member seam edge, by the order of an inner union')
# inner: union of block A and a block B standing on/through it; its seam edge runs along x where B's front meets A's top.
# outer: subtract a slot crossing that seam edge
def go(order):
    doc=Doc()
    a=box(doc,0,4,0,2,1); b=box(doc,-1,5,1,3,2)     # B sticks out both ends
    pb=against(doc,a,b,slid(0,0,0.5))
    inner=doc.insert(Node.union([a,pb] if order==0 else [pb,a]))
    t=box(doc,1,3,0.5,1.5,1)                         # slot across the seam y=1,z=1, x 1..3
    pt=against(doc,a,t,slid(0,0,0.75))
    n=doc.insert(Node.subtract(inner,pt))
    ev=evaluate(doc)
    i=[(ev.edge_frame(inner,e).axis) for e in ev.all_edges(inner) if ev.edge_frame(inner,e).u_ref is None and V(ev.edge_frame(inner,e).origin)[1:]==(1.0,1.0)]
    print('  order',order,'seam edge direction',i,'vol',round(vol(ev,ev.value(n).body()),6))
    at={v:V(ev.vertex_position(n,v)) for v in ev.all_vertices(n)}
    return at,n,ev
def f():
    A,n,ea=go(0);B,k,eb=go(1)
    print('  vertices',len(A),len(B),'names in common',len(set(A)&set(B)),'names that moved',[(A[v],B[v],v[:400]) for v in A if v in B and A[v]!=B[v]])
    for v in A:
        if A[v][1:]==(1.0,1.0): print('  0',A[v],v[:600])
    for v in B:
        if B[v][1:]==(1.0,1.0): print('  1',B[v],v[:600])
guard(f)
section('RUN 7 split by a plane leaning under eps a metre')
def g(lean):
    doc=Doc(); b=box(doc,-1,1,0,1,1)
    eps=doc.epsilon; print('  eps',eps)
    ev=evaluate(doc)
guard(lambda:g(0.3))
