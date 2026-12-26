from r import *
section('RUN 13 edges more than 0.5 m from the x=0 wall, one intersect, two member orders; and a row of 2 copies along one edge')
for sw in (0,1):
    def f():
        doc=Doc();a=box(doc,-1,3,0,1,1);b=box(doc,0,2,-1,2,3);p=against(doc,a,b,slid(0,0,-1)); n=doc.insert(Node.intersect([p,a] if sw else [a,p])); ev=evaluate(doc)
        w=[x for x in ev.all_faces(n) if out(ev,n,x)==(-1.0,0.0,0.0)][0]
        for k in (EntityKind.Face,EntityKind.Edge,EntityKind.Vertex): print('  order',sw,k,len(ev.select_where(n,Selector.of(NamePat.of_kind(k)),[GeomPred.plane_distance(w,Cmp.Less,L(-0.5))])),end='')
        print()
        w=[x for x in ev.all_faces(n) if out(ev,n,x)==(0.0,-1.0,0.0)][0]
        for k in (EntityKind.Face,EntityKind.Edge): print('  y: order',sw,k,len(ev.select_where(n,Selector.of(NamePat.of_kind(k)),[GeomPred.plane_distance(w,Cmp.Less,L(-0.5))])),end='')
        print()
    guard(f)
