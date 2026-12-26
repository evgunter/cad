"""slot.py <seed> <n> <jobs> <out>: a slot in a wall from the plate's underside, beside a rounded upright, just in or out of its strip; every third scene rounds both ends' rims"""
import rp; from rp import *
def gen(R):
    while True:
        s,q,D=scene(R); 
        if s['site']!='plate' or s['part']: continue
        V,S,ch,sg,up,r=q; i=R.choice(up); side=R.choice([0,1]); k=(i-1)%len(V) if side==0 else i; sd=S[k]; C=ch[-1].P[i]; p=complex(*V[i][:2])
        # a point on the wall off the upright, near its band's foot
        e=-sd[2]*1j if sd[0]=='l' else (C-sd[1])/abs(C-sd[1])*sd[3]; foot=C+e*r; g=R.choice([-1,1])*R.uniform(.003,.03)
        if sd[0]=='l': u=(foot-p)/abs(foot-p); x=foot+u*g; n_=sd[2]*1j; 
        else:
            z=foot-sd[1]; w=cmath.phase((foot-sd[1])/(p-sd[1])); x=sd[1]+z*cmath.exp(1j*g/sd[2]*(1 if w>0 else -1)); n_=(sd[1]-x)/abs(sd[1]-x)*sd[3]
        u=n_*1j; hw=.004; dp=R.choice([.004,.02,.08]); P=[x+u*a+n_*b for a,b in((-hw,-.02),(hw,-.02),(hw,dp),(-hw,dp))]
        E0=Ex(ch[0]); sc=sec(q,r); T=[P[0]+(P[1]-P[0])*a+(P[3]-P[0])*b for a in np.linspace(0,1,9) for b in np.linspace(0,1,45)]; T=[complex(z) for z in T if E0.dist(complex(z))>1e-9]
        if not T: continue
        # the slot must open into this wall alone
        if any(E0.dist(complex(z))<=0 for z in(P[2],P[3])): continue
        if min(abs(z-complex(*v[:2])) for z in T for v in V)<.012: continue
        D=min(sc.dist(z) for z in T); s.update(kind='slot',foot=[(z.real,z.imag) for z in P],zt=R.uniform(.2,.95-r*1.05),k=k,dp=dp,wall=sd[0]); return s,q,D
old=rp.make
def make(doc,s,feat):
    b=old(doc,s,False)
    if feat: b=sub(doc,b,at(doc,poly(doc,s['foot'],1+s['zt']),b,z=-1))
    return b
rp.make=make
def job(sd):
    R=random.Random(sd); s,q,D=gen(R); s['seed']=sd; s['pose']=R.random()<.4; j='clear' if D>1e-7 else 'crosses' if D<-1e-5 else 'near'
    try:
        T=-goes(q,1.0); base=go(s,False)
        if base[0]!='OK': return s,j,D,'BASE '+base[0]+' '+str(base[1])[:200],T
        if abs(base[1]-T)>1e-6: return s,j,D,'BASEVOL',T
        w=go(s,True); return s,j,D,('OK' if w[0]=='OK' and abs(w[1]-T)<1e-6 and w[2]=='ok' else w[0]+' '+str(w[1])[:300]+' '+str(w[2])),T
    except Exception as e: return s,'?',0,'EXC '+type(e).__name__+' '+str(e)[:200],0
if __name__=='__main__':
    a,n,j=map(int,sys.argv[1:4])
    with X(j) as x, open(sys.argv[4],'w') as f:
        for q in x.map(job,range(a,a+n)): f.write(repr(q)+'\n'); f.flush()
