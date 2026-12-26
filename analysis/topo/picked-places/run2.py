from r import *
section('RUN 4 split a 2x1x1 box 0.3 m along its bottom front edge, one box two recipes')
def one(doc): return box(doc,0,2,0,1,1)
def cut(doc):
    a=box(doc,0,3,0,1,1);b=box(doc,2,4,-1,2,3); return doc.insert(Node.subtract(a,against(doc,a,b,slid(0,0,-1))))
def flipd(doc):
    # same box drawn on xy with y and z the other way: placed copy is not used; intersect instead
    a=box(doc,-1,3,0,1,1);b=box(doc,0,2,-1,2,3); return doc.insert(Node.intersect([a,against(doc,a,b,slid(0,0,-1))]))
def inter2(doc):
    a=box(doc,-1,3,0,1,1);b=box(doc,0,2,-1,2,3); return doc.insert(Node.intersect([against(doc,a,b,slid(0,0,-1)),a]))
for nm,mk in (('drawn',one),('end cut off',cut),('intersect',flipd),('intersect, members swapped',inter2)):
    def f():
        doc=Doc(); n=mk(doc); ev=evaluate(doc)
        # every edge, in the direction it is read
        res=[]
        wall={o:[x for x in ev.all_faces(n) if out(ev,n,x)==o][0] for o in [(-1.0,0.0,0.0),(0.0,-1.0,0.0),(0.0,0.0,-1.0),(1.0,0.0,0.0),(0.0,0.0,1.0),(0.0,1.0,0.0)]}
        for e in ev.all_edges(n):
            p=ev.edge_frame(n,e); a=p.axis; i=max(range(3),key=lambda i:abs(a[i])); o=[c.meters for c in p.origin]
            key=('xyz'[i],)+tuple(round(o[j],6)+0.0 for j in range(3) if j!=i)
            half=1.0 if i==0 else .5
            neg=tuple(-1.0 if j==i else 0.0 for j in range(3))
            res.append((key,'+' if a[i]>0 else '-',e,neg))
        res.sort(key=lambda r:r[0]); print(' ',nm,[r[0][0]+str(r[0][1:])+r[1] for r in res])
        # plane of the x=0 wall slid 0.3 along each x edge; half volumes
        for key,s,e,neg in res:
            if key==('x',0.0,1.0) or key==('z',2.0,0.0) or key==('y',2.0,1.0):
                pl=PoseDef.slide(PoseDef.plane(n,wall[neg]),PoseDef.axis(n,e),L(0.3))
                k=doc.insert(Node.split(n,pl)); e2=evaluate(doc)
                try:
                    hs=e2.value(k).split(); print('    slide along',key,s,'halves',[None if h is None else round(vol(e2,h),6) for h in hs])
                except Exception as x: print('    slide along',key,s,'refused',str(x)[:160])
    guard(f)
section('RUN 5 two stacked rods of one radius, member order')
from pncad import circle
def rod(doc,z): return doc.insert(Node.extrude(doc.insert(Node.profile(circle((0*m,0*m),0.5*m))),L(1)))
def rods(order,flip):
    doc=Doc(); a=rod(doc,0)
    b=rod(doc,0)
    if flip:
        F=[MateValue(Coord.spin('x'),Formula.turn_over(2)),MateValue(Coord.slide('z'),L(2))]
        # after turning about x the rod runs z 0..-1; lift to 1..2
    else: F=[MateValue(Coord.slide('z'),L(1))]
    pb=doc.place(b,doc.space(a),Placed.unmated(F))
    mem=[a,pb] if order==0 else [pb,a]
    n=doc.insert(Node.union(mem)); ev=evaluate(doc)
    w=ev.select_where(n,Selector.of(NamePat.of_kind(EntityKind.Face)),[GeomPred.surface_kind(SurfaceKind.Cylinder)])
    p=ev.face_frame(n,w[0]); print('  flip',flip,'order',order,'faces',len(ev.all_faces(n)),'vol',round(vol(ev,ev.value(n).body()),6),'walls',len(w),'axis',p.axis,'origin',V(p.origin),'u_ref',p.u_ref)
    base=[f for f in ev.all_faces(n) if out(ev,n,f)==(0.0,0.0,-1.0)][0]
    print('     wall "within 0.5 m of the bottom":',len(ev.select_where(n,Selector.of(NamePat.of_kind(EntityKind.Face)),[GeomPred.surface_kind(SurfaceKind.Cylinder),GeomPred.plane_distance(base,Cmp.Greater,L(-0.5))])),
      'edges',[V(ev.edge_frame(n,e).origin)+tuple(ev.edge_frame(n,e).axis) for e in ev.all_edges(n)])
    # split the rod by its bottom plane slid 0.3 along the wall axis
    pl=PoseDef.slide(PoseDef.plane(n,base),PoseDef.axis(n,w[0]),L(0.3)); k=doc.insert(Node.split(n,pl)); e2=evaluate(doc)
    try: print('     split 0.3 along the axis from the bottom:',[None if h is None else round(vol(e2,h),6) for h in e2.value(k).split()])
    except Exception as x: print('     split refused',str(x)[:200])
for fl in (False,True):
    for o in (0,1): guard(lambda:rods(o,fl))
