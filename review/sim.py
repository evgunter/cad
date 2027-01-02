import math,random,sys
def ulp1(t): u=1+abs(t); return math.nextafter(u,math.inf)-u
def run(a,b,q,seed,W=0.0):
    def jet(t):
        c,s=math.cos(t),math.sin(t); return (a*c,b*s),(-a*s,b*c),(-a*c,-b*s)
    def g(t):
        (x,y),(dx,dy),_=jet(t); return dx*(q[0]-x)+dy*(q[1]-y)
    def sg(t):
        v=g(t); n=1e-15*a*(a+abs(q[0])+abs(q[1]))+W*math.hypot(*jet(t)[1]); return 0 if abs(v)<=n else (1 if v>0 else -1)
    def rd(t):
        (x,y),(dx,dy),_=jet(t); return dx*(q[0]-x)+dy*(q[1]-y),dx*dx+dy*dy,math.hypot(q[0]-x,q[1]-y)
    t=seed; G,s2,gap=rd(t)
    for _ in range(32):
        st=G/s2; tk=None
        for _ in range(16):
            n=t+st
            if n==t: break
            r=rd(n)
            if r[2]<=gap: tk=(n,)+r; break
            st/=2
        if not tk: break
        t,G,s2,gap=tk
    (x,y),(dx,dy),(ex,ey)=jet(t)
    fall=dx*dx+dy*dy-(ex*(q[0]-x)+ey*(q[1]-y)); far=abs(G)+W*math.sqrt(s2)
    root=far/abs(fall) if fall else math.inf
    h=lambda w:ulp1(t)*2**w
    first=next((w for w in range(47) if h(w)>root),47)
    ok=lambda w: sg(t-h(w))*sg(t+h(w))<0
    falls=lambda w: sg(t-h(w))>0
    old=next((w for w in range(48) if ok(w)),None)
    if ok(first):
        w=first
        while w>0 and ok(w-1): w-=1
        new=w
    else: new=next((w for w in range(first+1,48) if ok(w)),None)
    f=lambda w: None if w is None else (w,falls(w))
    return t,first,f(new),f(old)
if __name__=="__main__":
    random.seed(4); N=0; bad={}
    for i in range(400000):
        b=random.uniform(.1,1); t0=random.uniform(0,2*math.pi); 
        # centre of curvature
        k=random.choice([0,1,2,3,4]); lo,hi=[(.0,.5),(.5,.9),(.9,.99),(.99,.999),(.999,1.0)][k]
        f=random.uniform(lo,hi); s,c=math.sin(t0),math.cos(t0)
        sp2=s*s+b*b*c*c; R=sp2**1.5/b; nx,ny=-b*c/math.sqrt(sp2),-s/math.sqrt(sp2)
        q=(c+f*R*nx,b*s+f*R*ny)
        W=random.choice([0,10**random.uniform(-12,-2)])
        sd=t0+random.uniform(-.2,.2)
        r=run(1.0,b,q,sd,W)
        d=bad.setdefault(k,[0,0,[]]); d[0]+=1
        if r[2]!=r[3]:
            d[1]+=1
            if len(d[2])<3: d[2].append((b,t0,f,q,sd,W,r))
    for k,v in sorted(bad.items()): print(k,v[0],v[1]); [print('   ',x) for x in v[2]]
