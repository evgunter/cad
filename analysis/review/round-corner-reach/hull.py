"""hull.py <seed> <n> <jobs> <out>: convex outlines whose walls lean at will, blunt corners and short sides in a row; a plate's top or a pocket's floor.
The blend of the whole rim is the solid cut by each band; volume by quadrature over the depth, judged against the built body."""
import run; from run import *
from concurrent.futures import ProcessPoolExecutor as X
import cmath,random
import numpy as np
dot=lambda a,b:(a.conjugate()*b).real
def gen(R):
    while True:
        k=R.choice([3,4,4,5]); A=sorted(R.uniform(0,2*math.pi) for _ in range(k)); 
        for _ in range(R.choice([1,1,2,3])): a=R.choice(A); A.append(a+R.choice([-1,1])*(10**R.uniform(-4.5,-2) if os.environ.get('NEEDLE') else R.choice([R.uniform(.03,.3),R.uniform(.2,1.0)])))
        A=sorted(x%(2*math.pi) for x in A); n=len(A)
        if min((A[(i+1)%n]-A[i])%(2*math.pi) for i in range(n))<(1e-5 if os.environ.get('NEEDLE') else .02) or max((A[(i+1)%n]-A[i])%(2*math.pi) for i in range(n))>2.7: continue
        N=[cmath.rect(1,a) for a in A]; H=[R.uniform(.6,1.0) for _ in A]
        lk=R.choice(['0','same','any','any']); K0=R.uniform(-.5,.7); K=[0 if lk=='0' else K0 if lk=='same' else R.uniform(-.5,.7) for _ in A]
        P=corners(N,H)
        if P is None or min(abs(P[i]-P[i-1]) for i in range(n))<.03 or max(map(abs,P))>1.8: continue
        # every wall reaches 0.35 down
        if any(corners(N,[h+k_*t for h,k_ in zip(H,K)]) is None for t in(.1,.2,.35)) and R.random()<.8: continue
        return dict(N=N,H=H,K=K,r=R.choice([R.uniform(.02,.15),R.uniform(.1,.45)]),verb=R.choice(['fillet','chamfer']),site=R.choice(['plate','plate','floor']),pose=R.random()<.4,lk=lk,P=P)
def corners(N,H):
    n=len(N); P=[]
    for i in range(n):
        a,b=N[i-1],N[i]; d=(a.conjugate()*b).imag; P.append((a*1j*-H[i]+b*1j*H[i-1])/d if 0 else complex((H[i-1]*b.imag-H[i]*a.imag)/d,(a.real*H[i]-b.real*H[i-1])/d))
    for i in range(n):
        if ((P[(i+1)%n]-P[i])*(N[i]*1j).conjugate()).real<=1e-7: return None      # corner i is between sides i-1 and i
    return P
def band(k,t,r,verb):
    """how far out the band stands of the wall's top line, at depth t; the wall itself below the foot"""
    w=math.hypot(1,k)
    if verb=='chamfer':
        tf=r/w; return k*t if t>=tf else -r+(k*r/w+r)*t/tf
    tf=r-r*k/w; return k*t if t>=tf else k*r-r*w+math.sqrt(max(0,r*r-(r-t)**2))
def foot(k,r,verb): w=math.hypot(1,k); return r/w if verb=='chamfer' else r-r*k/w
def clip(N,H):
    p=[complex(-9,-9),complex(9,-9),complex(9,9),complex(-9,9)]
    for n,h in zip(N,H):
        q=[]
        for i in range(len(p)):
            a,b=p[i],p[(i+1)%len(p)]; da,db=dot(a,n)-h,dot(b,n)-h
            if da<=0: q.append(a)
            if da*db<0: q.append(a+(b-a)*da/(da-db))
        p=q
        if len(p)<3: return []
    return p
area=lambda p:sum((p[i-1].conjugate()*p[i]).imag for i in range(len(p)))/2 if p else 0
def want(s,m=60):
    N,H,K,r,v=(s[k] for k in('N','H','K','r','verb')); fs=sorted({0.0}|{foot(k,r,v) for k in K}); x,w=np.polynomial.legendre.leggauss(m); V=0
    # breaks where two sides' combinatorics change are not split; the panels are cut fine
    E=[]
    for a,b in zip(fs,fs[1:]): E+=[a+(b-a)*(1-math.cos(math.pi*i/24))/2 for i in range(24)]
    E.append(fs[-1])
    for a,b in zip(E,E[1:]):
        for xi,wi in zip(x[:],w):
            t=(a+b)/2+(b-a)/2*xi; V+=wi*(b-a)/2*(area(clip(N,[h+k*t for h,k in zip(H,K)]))-area(clip(N,[h+band(k,t,r,v) for h,k in zip(H,K)])))
    return float(V)
def solid(doc,s,sg,host):
    b=host
    for n,h,k in zip(s['N'],s['H'],s['K']):
        u=1j*n if sg>0 else -1j*n; o=n*h      # frame x = n, y = up*sg... profile in (n, down)
        fr=placing.axes_at((o.real-6*u.real,o.imag-6*u.imag,1.0),(n.real,n.imag,0),(0,0,-sg))
        P=[(-.3*k,-.3),(6,-.3),(6,2.2),(2.2*k,2.2)]
        b=sub(doc,b,doc.place(poly(doc,P,12),doc.space(b),Placed.unmated(placing.moves(doc,fr))))
    return b
def body(s,bit=None):
    doc=Doc()
    if s['site']=='plate': b=solid(doc,s,1,box(doc,2.6,2.6,1.0))
    else:
        t_=solid(doc,s,-1,at_world(doc,box(doc,2.6,2.6,1.4),1.0)); h=box(doc,3,3,2.0); b=sub(doc,h,doc.place(t_,doc.space(h),Placed.unmated([MateValue(Coord.slide("z"),0*m)])))
    if bit:
        x,y,t=bit; h=.0015; f=[(x-h,y-h),(x+h,y-h),(x+h,y+h),(x-h,y+h)]
        b=sub(doc,b,at(doc,poly(doc,f,2-t),b,z=-1)) if s['site']=='plate' else doc.insert(Node.union([b,at(doc,poly(doc,f,.003),b,z=1+t)]))
    if s['pose']: 
        R=random.Random(s['seed']); g=lambda:tuple(R.gauss(0,1) for _ in range(3)); b=doc.place(b,doc.world,Placed.unmated(placing.moves(doc,placing.axes_at((R.uniform(-3,3),R.uniform(-3,3),R.uniform(-3,3)),g(),g()))))
    return doc,b
def at_world(doc,b,z): return doc.place(b,doc.world,Placed.unmated([MateValue(Coord.slide("z"),z*m)]))
def rim(s,bit):
    """by pose-free frames: the rim edges are read on the unposed body and named alike"""
    p=dict(s,pose=False); doc,b=body(p,bit); ev=evaluate(doc); B=ev.value(b).body(); B.validate(); num=lambda l: float(re.search(r'-?[\d.]+(e-?\d+)?',str(l))[0]); E=[]
    for i,e in enumerate(ev.all_edges(b)):
        try: f=ev.edge_frame(b,e)
        except Exception: continue
        o=[num(c) for c in f.origin]; a=f.axis
        if abs(o[2]-1)<1e-9 and abs(a[2])<1e-9 and any(abs(dot(complex(o[0],o[1]),n)-h)<1e-7 and abs(dot(complex(a[0],a[1]),n))<1e-7 for n,h in zip(s['N'],s['H'])): E.append((i,e))
    return doc,b,ev,B,E
def go(s,bit=None):
    doc,b,ev,B,E=rim(s,bit)
    if len(E)!=len(s['N']): return 'EDGES%d/%d'%(len(E),len(s['N'])),None,None
    if s['pose']:
        doc,b=body(s,bit); ev=evaluate(doc); B=ev.value(b).body(); al=list(ev.all_edges(b)); E=[al[i] for i,_ in E]
    else: E=[e for _,e in E]
    v0=vol(B); n=doc.insert((Node.fillet if s['verb']=='fillet' else Node.chamfer)(b,L(s['r']),E)); ev=evaluate(doc)
    try: O=ev.value(n).body()
    except Exception as e: return 'REF',re.sub(r'^\w+ \w+ failed: ','',str(e)),None
    try: O.validate(); O.validate_geometric(); O.validate_pseudomanifold()
    except Exception as e: return 'INVALID',str(e)[:260],None
    q=meshcheck(O,.02,''); return 'OK',vol(O)-v0,'ok' if q!='OPEN' and not any(q[1:]) else str(q)
def closes(s):
    """least size at which a trim or a foot line runs out"""
    N,H,K,v=(s[k] for k in('N','H','K','verb'))
    lo,hi=0.0,3.0
    def fits(r):
        for f in(0,.25,.5,.75,1):
            H2=[]
            for h,k in zip(H,K): t=foot(k,r,v); H2.append(h+band(k,f*t,r,v))
            if f==0 and corners(N,H2) is None: return False
        return True
    for _ in range(20):
        c=(lo+hi)/2; lo,hi=(c,hi) if fits(c) else (lo,c)
    return lo
def bits(s,R,j):
    N,H,K,r,v=(s[k] for k in('N','H','K','r','verb')); out=[]
    for _ in range(4000):
        i=R.randrange(len(N)); t=r*R.uniform(.03,1.3); x=s['P'][i]+cmath.rect(r*R.uniform(0,1.8),R.uniform(0,6.283))
        if t<.004 or t>.8: continue
        T=[t+(.97-t)*q/12 for q in range(13)] if s['site']=='plate' else [t+.003*q for q in range(2)]
        if any(dot(x,n)-h-k*q>-.005 for q in T for n,h,k in zip(N,H,K)): continue
        g=min(h+band(k,q,r,v)-dot(x,n) for q in T for n,h,k in zip(N,H,K))
        if abs(g)<.004 or abs(g)>.05: continue
        if (g>0)==(j=='clear'): return (x.real,x.imag,t),g
    return None,None
def job(sd):
    R=random.Random(sd); s=gen(R); s['seed']=sd; o=[]
    try:
        l=closes(s); s['share']=round(s['r']/l,3); w=go(s); T=want(s)*(-1 if s['site']=='plate' else 1)
        o.append((s,'fits' if s['share']<1 else 'past',s['share'],(w[0] if w[0]!='OK' else 'OK' if abs(w[1]-T)<(1e-8 if os.environ.get('NEEDLE') else 1e-6) and w[2]=='ok' else 'VOL %.8f %.8f %s'%(w[1],T,w[2]))+('' if w[0]=='OK' else ' '+str(w[1])[:300]),T))
        if w[0]=='OK':
            for j in('crosses','clear'):
                b,g=bits(s,R,j)
                if b: u=go(s,b); o.append((dict(s,bit=b),j,g,'OK' if u[0]=='OK' and abs(u[1]-w[1])<1e-6 and u[2]=='ok' else u[0]+' '+str(u[1])[:300],T))
    except Exception as e: o.append((s,'?',0,'EXC '+type(e).__name__+' '+str(e)[:250],0))
    return o
if __name__=='__main__':
    a,n,j=map(int,sys.argv[1:4])
    with X(j) as x, open(sys.argv[4],'w') as f:
        for qs in x.map(job,range(a,a+n)):
            for q in qs: f.write(repr(q)+'\n')
            f.flush()
