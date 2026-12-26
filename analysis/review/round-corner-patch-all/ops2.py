from ops import *
from pncad import import_step
import json
for nm in SH:
    t0=time.time(); doc,n,ev,O,ch,r=start(nm); v0=vol(O); F=[str(f) for f in ev.all_faces(n)]
    kinds=[(str(ev.face_carrier_kind(n,f)),f) for f in F]; print(nm,'v',round(v0,6),collections.Counter(k for k,_ in kinds))
    try: st=ev.step_string(n); I=import_step(st); b=I.body() if hasattr(I,'body') else I; print('  step',type(b).__name__,[x for x in dir(b) if 'olume' in x or 'body' in x or x in('enclosure','solid','solids')][:6], len(st))
    except Exception as e: print('  step EXC',type(e).__name__,str(e)[:200])
    # flat faces to open
    fl=[f for k,f in kinds if 'lane' in k]; bottom=None
    for f in fl:
        p=ev.face_frame(n,f); 
        if abs(p.axis[2])>.99 and abs(num(p.origin[2]))<1e-9: bottom=f
    for th in(r*.4,r*1.3):
        try: h=doc.insert(Node.shell(n,L(th),[bottom])); print('  shell %.2f r'%(th/r),stat(doc,h))
        except Exception as e: print('  shell EXC',str(e)[:160])
    # a second blend: the bottom rim, arcs of the uprights among it
    ev=evaluate(doc); E=[]
    for e in ev.all_edges(n):
        f=ev.edge_frame(n,e)
        if abs(num(f.origin[2]))<1e-9: E.append(e)
    for rr in(r*.4,r*.9):
        for kind in(Node.fillet,Node.chamfer):
            k=doc.insert(kind(n,L(rr),E)); q=stat(doc,k); print('  bottom rim',len(E),kind.__name__,round(rr/r,2),q)
    # cut the corner by a plane through the patch, then blend the cut's edges
    C=ch[-1].P[0]; p=complex(*SH[nm][0][0][:2]); u=(p-C)/abs(p-C); fr=placing.axes_at((C.real+u.real*.35*r,C.imag+u.imag*.35*r,1-r+.35*r),(-u.imag,u.real,0),(-u.real*.707,-u.imag*.707,.707))
    big=doc.insert(Node.extrude(doc.insert(Node.polygon([(Formula.length_in(x,m),Formula.length_in(y,m)) for x,y in((-9,-9),(9,-9),(9,9),(-9,9))])),L(9)))
    fz=placing.axes_at((0,0,0),(1,0,0),(0,1,0))
    for sg in(1,):
        c_=sub(doc,n,doc.place(big,doc.space(n),Placed.unmated(placing.moves(doc,fr)))); q=stat(doc,c_); print('  cut by a plane',q)
        ev=evaluate(doc)
        try:
            new=[e for e in ev.all_edges(c_) if '"Seam"' in str(e)[:140] or 'Seam' in str(e)]; print('   seam edges',len(new))
            k=doc.insert(Node.fillet(c_,L(r*.05),new)); print('   second fillet on it',stat(doc,k))
        except Exception as e: print('   EXC',str(e)[:160])
    print('  %.0f s'%(time.time()-t0),flush=True)
