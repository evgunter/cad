"""python3 apartgen.py SEED COUNT > faces. Two holes, a hole in a cap, or the two sides of a neck, brought by a turn to
where they first touch, then left short of it or driven past it by a drawn length. The id carries the family, the side
('short'/'past'), the edges' least distance in the world (metres, by search), and what they were driven by."""
from lib import *
import numpy as np, sys
rng=random.Random(int(sys.argv[1])); count=int(sys.argv[2])
f=lambda v:np.array([float(x) for x in v])
def par(a):
    m=f(a.m); A=f(a.A); d=float(dot(a.m,a.A)); e1=A-d*m; e2=np.cross(m,e1)
    T=2*math.pi if a.full else float(mp.atan2(dot(a.B,cross(a.m,sub(a.A,mul(a.m,dot(a.m,a.A))))),dot(a.B,sub(a.A,mul(a.m,dot(a.m,a.A))))))
    if T<=0: T+=2*math.pi
    return d*m,e1,e2,T
def pts(P,t): return P[0]+np.outer(np.cos(t),P[1])+np.outer(np.sin(t),P[2])
def least(p,q,S,n=161):
    """least world distance of two arcs, by grids closing on the few nearest pairs"""
    P,Q=par(p),par(q); s=np.linspace(0,P[3],n); t=np.linspace(0,Q[3],n)
    D=((pts(P,s)*S)[:,None]-(pts(Q,t)*S)[None])**2; D=np.sqrt(D.sum(2)); best=1e9
    pad=np.pad(D,1,constant_values=1e9); lo=np.ones_like(D,bool)
    for i in(-1,0,1):
        for j in(-1,0,1): lo&=D<=pad[1+i:1+i+n,1+j:1+j+n]
    for i,j in sorted(zip(*np.where(lo)),key=lambda ij:D[ij])[:4]:
        ci,cj,hs,ht=s[i],t[j],P[3]/(n-1),Q[3]/(n-1)
        for _ in range(60):
            ss=np.clip(np.linspace(ci-hs,ci+hs,9),0,P[3]); tt=np.clip(np.linspace(cj-ht,cj+ht,9),0,Q[3])
            E=((pts(P,ss)*S)[:,None]-(pts(Q,tt)*S)[None]); E=np.sqrt((E**2).sum(2)); a,b=np.unravel_index(E.argmin(),E.shape); ci,cj=ss[a],tt[b]; hs*=.6; ht*=.6
        best=min(best,E.min())
    return best
def crosses(p,q):
    """whether two arcs of circles meet, from the two circles' own two points"""
    m1,m2=p.m,q.m; d1,d2=dot(m1,p.A),dot(m2,q.A); c=dot(m1,m2); L=cross(m1,m2); l2=dot(L,L)
    if l2<mpf('1e-40'): return False
    x0=add(mul(m1,(d1-c*d2)/l2),mul(m2,(d2-c*d1)/l2)); h=1-dot(x0,x0)
    if h<0: return False
    for sg in(1,-1):
        x=add(x0,mul(L,sg*mp.sqrt(h/l2))); ok=True
        for a in(p,q):
            if a.full: continue
            e1=sub(a.A,mul(a.m,dot(a.m,a.A))); e2=cross(a.m,e1); ang=lambda y:mp.atan2(dot(y,e2),dot(y,e1))%(2*mp.pi)
            ok&=ang(x)<=ang(a.B)
        if ok: return True
    return False
def spin(lp,ax,th):
    c,s=mp.cos(th),mp.sin(th); R=lambda v:add(add(mul(v,c),mul(cross(ax,v),s)),mul(ax,dot(ax,v)*(1-c)))
    return [Arc(R(a.A),R(a.B),R(a.m),a.flip,a.full) for a in lp]
rv=lambda:unit(V(*[rng.gauss(0,1) for _ in range(3)]))
i=0
while i<count:
    kap=rng.choice([0.01,0.1,1.0,1.5,10.0,100.0,10**rng.uniform(-2,2)]); a=rng.choice([1.0,1.0,0.2,20.0]); pl=Place(a,kap); S=np.array([a,a,a*kap])
    fam=rng.choice(['two','two','in','neck','twin'])
    def loop(c,size):
        if rng.random()<0.3:
            m=c; t=V(1,0,0) if abs(m[0])<0.7 else V(0,1,0); e=unit(cross(m,t)); A=add(mul(m,mp.cos(size)),mul(e,mp.sin(size))); return [Arc(A,A,m,full=True)]
        return star(rng,c,size,rng.choice([3,4,5]),0.3)
    if fam in('two','twin'):
        c=rv(); P=loop(c,10**rng.uniform(-2,-0.2)); size=10**rng.uniform(-2,-0.2); c2=add(c,mul(rv(),1.5)); Q=loop(c2,size)
        if fam=='twin': Q=spin(P,rv(),mpf(rng.uniform(1,2)))
        ax=unit(cross(unit(c2),c)) if rng.random()<0.7 else rv(); meet=lambda th:(lambda q:any(crosses(x,y) for x in P for y in q))(spin(Q,ax,th))
        sett=lambda th:[P,spin(Q,ax,th)]
    elif fam=='in':
        c=rv(); r=rng.uniform(0.3,1.4); e=unit(cross(c,rv())); A=add(mul(c,mp.cos(r)),mul(e,mp.sin(r))); O=[Arc(A,A,c,full=True)]; Q=loop(c,r*rng.uniform(0.05,0.6))
        ax=unit(cross(c,rv())); meet=lambda th:any(crosses(x,y) for x in O for y in spin(Q,ax,th)); sett=lambda th:[O,spin(Q,ax,th)]
    else: # a long four-cornered face whose long sides bow in
        c=rv(); e=unit(cross(c,rv())); g=cross(c,e); L,W=10**rng.uniform(-1.5,0),0.3; W=L*rng.uniform(0.05,0.5)
        vs=[unit(add(c,add(mul(e,x*mp.tan(L)),mul(g,y*mp.tan(W)*(1 if x<0 else mpf(rng.uniform(0.5,1))))))) for x,y in((-1,-1),(1,-1),(1,1),(-1,1))]
        def side(A,B,b): gg=unit(cross(A,B)); mid=unit(add(A,B)); return Arc(A,B,add(mul(gg,mp.cos(b)),mul(mid,mp.sin(b))))
        k=mpf(rng.uniform(0.2,1))
        sett=lambda b:[[side(vs[0],vs[1],-b),side(vs[1],vs[2],mpf(0)),side(vs[2],vs[3],-b*k),side(vs[3],vs[0],mpf(0))]]
        meet=lambda b:(lambda l:crosses(l[0],l[2]))(sett(b)[0])
    ths=[mpf(j)*(mpf('0.05') if fam!='neck' else mpf('0.03')) for j in range(1,50)]; lo=mpf('0'); 
    if meet(lo): continue
    hi=next((t for t in ths if meet(t)),None)
    if hi is None: continue
    lo=max([mpf(0)]+[t for t in ths if t<hi])
    for _ in range(100):
        m=(lo+hi)/2
        if meet(m): hi=m
        else: lo=m
    def gap(th):
        l=sett(th); return least(l[0][0],l[0][2],S) if fam=='neck' else min(least(x,y,S) for x in l[0] for y in l[1])
    # the turn whose least world distance is what is drawn, by secants
    eps=float(__import__('os').environ.get('EPS','1e-9')); want=eps*rng.choice([11.5,15,30,100,1000,1e5]); d=mpf('1e-7')
    for _ in range(6):
        if d>lo: d=lo/2
        now=gap(lo-d)
        if abs(now/want-1)<0.003: break
        d*=mpf(want/now)
    if abs(now/want-1)>0.05 or meet(lo-d): continue
    for side_ in('short','past'):
        th=lo-d if side_=='short' else hi+d
        if side_=='past' and not meet(th): continue
        l=sett(th); 
        if fam=='neck': loops=l; held=[p for p in(NP,SP) if dot(p,c)>0 and inside(l[0],p)==1]
        elif fam=='in': loops=[l[0],reverse([l[1]])[0]]; held=[p for p in(NP,SP) if dot(p,c)>mp.cos(r) and not inside(l[1],p)==1]
        else:
            cs=[unit(tuple(sum(x) for x in zip(*[a.A if not a.full else a.m for a in q]))) for q in l]; loops=reverse(l)
            held=[p for p in(NP,SP) if not any(dot(p,k)>0 and inside(q,p)==1 for q,k in zip(l,cs))]
        print(line('%s:%d:%s:%.3g:%.2g:%.3g:%.3g'%(fam,i,side_,kap,a,(gap(th) if side_=='short' else 0)/eps,want/eps),pl,loops,held))
    i+=1
