from r import *
def fdesc(ev,n,f): return out(ev,n,f)
def angle_case():
    section('RUN 1 angle between the floor and a slanted wall, one part made two ways')
    for how in ('drawn','cut'):
        doc=Doc()
        if how=='drawn':
            # side profile drawn in xy, extruded z: quadrilateral with a slanted right side
            n=prism(doc,[(0,0),(2,0),(1,1),(0,1)],1)
        else:
            b=box(doc,0,2,0,1,1)
            w=prism(doc,[(2,0),(2.5,1.5),(0.5,1.5)],2)
            n=doc.insert(Node.subtract(b,against(doc,b,w,slid(0,0,-0.5))))
        ev=evaluate(doc)
        fl=[f for f in ev.all_faces(n) if out(ev,n,f)==(0.0,-1.0,0.0)][0]
        sl=[f for f in ev.all_faces(n) if abs(out(ev,n,f)[0]-math.sqrt(.5))<1e-5][0]
        k=doc.insert(Node.measure(MeasurePrimitive.angle((n,fl),(n,sl))))
        e2=evaluate(doc)
        print(' ',how,'faces',len(ev.all_faces(n)),'vol',vol(ev,ev.value(n).body()),'outward of slant',out(ev,n,sl),'sense',ev.face_frame(n,sl).sense,'angle deg',math.degrees(e2.value(k).measure().value))
guard(angle_case)
def pd_case():
    section('RUN 2 faces and edges of a 2x1x1 box at more than 0.5 m from its x=0 wall')
    def one(doc): return box(doc,0,2,0,1,1)
    def lr(doc):
        a=box(doc,0,1,0,1,1);b=box(doc,1,2,0,1,1); return doc.insert(Node.union([a,against(doc,a,b,slid(0,0,0))]))
    def rl(doc):
        a=box(doc,0,1,0,1,1);b=box(doc,1,2,0,1,1); return doc.insert(Node.union([against(doc,a,b,slid(0,0,0)),a]))
    def cut(doc):
        a=box(doc,0,3,0,1,1);b=box(doc,2,4,-1,2,3); return doc.insert(Node.subtract(a,against(doc,a,b,slid(0,0,-1))))
    for nm,mk in (('one box',one),('left u right',lr),('right u left',rl),('long box, end cut off',cut)):
        def f():
            doc=Doc(); n=mk(doc); ev=evaluate(doc)
            wall=[f for f in ev.all_faces(n) if out(ev,n,f)==(-1.0,0.0,0.0)][0]
            got=ev.select_where(n,Selector.of(NamePat.of_kind(EntityKind.Face)),[GeomPred.plane_distance(wall,Cmp.Less,L(-0.5))])
            ge=ev.select_where(n,Selector.of(NamePat.of_kind(EntityKind.Edge)),[GeomPred.plane_distance(wall,Cmp.Less,L(-0.5))])
            print(' ',nm,'F',len(ev.all_faces(n)),'E',len(ev.all_edges(n)),'V',len(ev.all_vertices(n)),'vol',round(vol(ev,ev.value(n).body()),9),'faces',len(got),sorted(out(ev,n,x) for x in got),'edges',len(ge))
        guard(f)
guard(pd_case)
def edge_dirs():
    section('RUN 3 directions of the straight edges of the 2x1x1 box, by recipe')
    def one(doc,s=0): return box(doc,0,2,0,1,1,s)
    def cut(doc):
        a=box(doc,0,3,0,1,1);b=box(doc,2,4,-1,2,3); return doc.insert(Node.subtract(a,against(doc,a,b,slid(0,0,-1))))
    def inter(doc):
        a=box(doc,0,2,-1,2,3);b=box(doc,-1,3,0,1,1); return doc.insert(Node.intersect([a,against(doc,a,b,slid(0,0,0))])) if hasattr(Node,'intersect') else None
    def rot(doc):
        a=box(doc,0,3,0,1,1);b=box(doc,-1,1,-1,2,3); return None
    for nm,mk in (('one box',one),('drawn from another corner',lambda d:one(d,2)),('end cut off',cut),('intersect',inter)):
        def f():
            doc=Doc(); n=mk(doc); ev=evaluate(doc); r=[]
            # name each edge by its two adjacent outward normals via nearest: use edge line foot
            for e in ev.all_edges(n):
                p=ev.edge_frame(n,e); a=p.axis; o=V(p.origin)
                ax=max(range(3),key=lambda i:abs(a[i])); key=('xyz'[ax],tuple(o[i] for i in range(3) if i!=ax))
                r.append((key,'+' if a[ax]>0 else '-'))
            r.sort(); print(' ',nm,' '.join(f"{k[0]}{k[1]}{s}" for k,s in r))
        guard(f)
guard(edge_dirs)
