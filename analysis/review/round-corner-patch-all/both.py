"""both.py <seed> <n> <jobs> <out>: every edge of a plate whose corners all point out, both ends; posed"""
from rp import *
def job(sd):
    R=random.Random(sd)
    while True:
        V=[tuple(round(z,6) for z in v) for v in base_outline(R)]; r=R.uniform(.02,.4); n=len(V); orc.SG[0]=1; orc.MASK[0]=None
        try:
            S0=carriers(V); T=[cmath.phase(tang(S0[i],complex(*V[i][:2]))/tang(S0[i-1],complex(*V[i][:2]))) for i in range(n)]
            if min(T)<.02 or max(T)>3: continue
            S,ch=chain(V,r); q=(V,S,ch,1,list(range(n)),r); W=goes(q,1.0); c=sum(sec(q,r).cut(i) for i in range(n)); break
        except (ValueError,ZeroDivisionError,OverflowError): continue
    want=-(2*(W-(1-r)*c)+(1-2*r)*c); s=dict(V=V,r=r,seed=sd,site='plate')
    try:
        doc=Doc(); b=doc.insert(Node.extrude(prof(doc,V),L(1.0))); 
        b=doc.place(b,doc.world,Placed.unmated(placing.moves(doc,placing.axes_at(*pose_(s))))); ev=evaluate(doc); al=list(ev.all_edges(b)); random.Random(sd).shuffle(al); v0=vol(ev.value(b).body())
        k=doc.insert(Node.fillet(b,L(r),al)); ev=evaluate(doc)
        try: O=ev.value(k).body()
        except Exception as e: return s,'all',0,'REF '+re.sub(r'(refused )?at .*?: ','',str(e))[:200],want
        O.validate_geometric(); q=meshcheck(O,.02,''); d=vol(O)-v0; return s,'all',0,'OK' if abs(d-want)<1e-6 and q!='OPEN' and not any(q[1:]) else 'OFF %.7f %.7f %s'%(d,want,q),want
    except Exception as e: return s,'?',0,'EXC '+type(e).__name__+' '+str(e)[:160],0
if __name__=='__main__':
    a,n,j=map(int,sys.argv[1:4])
    with X(j) as x, open(sys.argv[4],'w') as f:
        for q in x.map(job,range(a,a+n)): f.write(repr(q)+'\n'); f.flush()
