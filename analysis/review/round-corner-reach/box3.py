from run import *
import numpy as np
def cut(u,v,r,verb):   # removed: u,v distances in from the two faces of an edge
    return (u<r)&(v<r)&((r-u)**2+(r-v)**2>r*r) if verb=='fillet' else (u+v<r)
def want(h,r,verb,X=1.2,Y=1.2,n=240):
    # the union of the three over a corner cell X by Y, plus the straight runs beyond it
    g=lambda m,L_: ((np.arange(m)+.5)*L_/m)
    x,y,z=np.meshgrid(g(n,r),g(n,r),g(int(n*h/r),h),indexing='ij')      # x from the right face, y from the front
    m=cut(y,h-z,r,verb)|cut(x,y,r,verb)|cut(x,z,r,verb); v=m.sum()*(r/n)**2*h/int(n*h/r)
    a=r*r*(1-math.pi/4) if verb=='fillet' else r*r/2
    return v+a*(4-r)+a*(3-r)
for r,verb in((.5,'fillet'),(.5,'chamfer')):
    for h in(.45,.51,.55,.7,.9,.98,1.1):
        doc=Doc(); b=poly(doc,[(0,0),(4,0),(4,3),(0,3)],h); ev=evaluate(doc); B=ev.value(b).body(); num=lambda l: float(re.search(r'-?[\d.]+(e-?\d+)?',str(l))[0]); E=[]
        for e in ev.all_edges(b):
            f=ev.edge_frame(b,e); o=[num(c) for c in f.origin]; a=[abs(q) for q in f.axis]
            if (a[0]>.9 and abs(o[1])<1e-9 and abs(o[2]-h)<1e-9) or (a[2]>.9 and abs(o[0]-4)<1e-9 and abs(o[1])<1e-9) or (a[1]>.9 and abs(o[0]-4)<1e-9 and abs(o[2])<1e-9): E.append(e)
        n=doc.insert((Node.fillet if verb=='fillet' else Node.chamfer)(b,L(r),E)); ev=evaluate(doc); W=want(h,r,verb)
        try: O=ev.value(n).body()
        except Exception as e: print(verb,h,len(E),'REF',re.sub(r'refused at .*?: ','',str(e))[:150]); continue
        try: O.validate_geometric(); O.validate_pseudomanifold(); q='valid'
        except Exception as e: q='INVALID '+str(e)[:150]
        print(verb,h,len(E),q,'goes %.6f want %.5f diff %.1e'%(vol(B)-vol(O),W,vol(B)-vol(O)-W),meshcheck(O,.02,'')) 
