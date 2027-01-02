"""how far each edge that came back lies off the same edge of the last run: usage curves.py SET EPS"""
import sys,glob
A=sys.argv[1:]; sys.path.insert(0,'.'); sys.argv=['x']
from mut import *
from concurrent.futures import ProcessPoolExecutor as PP
def E(f):
    out=[]
    for e in f.edges():
        if f.spline(f.curve3(ref(args(f.r[e])[3]))) is None: continue
        c,s,t,_=span(f,e); out.append(cev(c,np.linspace(s,t,400))[0])
    return out
def one(n):
    try: a,b=[E(F(f'x/{h}-{A[0]}/{n}')) for h in ('rv4-head','rv3-head')]
    except Exception as e: return n,None,repr(e)[:80]
    if len(a)!=len(b): return n,None,'edge count'

    w=0
    def seg(P,Q):
        # distance of P's points from polyline Q
        d=np.inf*np.ones(len(P)); i=(((P*P).sum(1)[:,None]+(Q*Q).sum(1)-2*P@Q.T).argmin(1))
        for o in(-1,0):
            j=np.clip(i+o,0,len(Q)-2); q,r=Q[j],Q[j+1]-Q[j]; u=np.clip(((P-q)*r).sum(1)/np.maximum((r*r).sum(1),1e-300),0,1); d=np.minimum(d,np.linalg.norm(P-q-u[:,None]*r,axis=1))
        return d.max()
    dense=b
    for p in a: w=max(w,min([seg(p,q) for q in b if np.linalg.norm(p[200]-q,axis=1).min()<1e-2*np.ptp(q,axis=0).max()]+[np.inf]) )
    sag=max(np.linalg.norm(q[1:-1]-(q[:-2]+q[2:])/2,axis=1).max()/4 for q in b) if b else 0
    return n,w/float(A[1]),sag/float(A[1])
if __name__=="__main__":
    N=[os.path.basename(p) for p in sorted(glob.glob(f'x/rv4-head-{A[0]}/*.back'))]
    N=[n for n in N if os.path.exists(f'x/rv3-head-{A[0]}/{n}')]
    with PP(2) as x: R=list(x.map(one,N))
    for r in sorted(R,key=lambda r:-(1e9 if r[1] is None else r[1]))[:8]: print(r)
