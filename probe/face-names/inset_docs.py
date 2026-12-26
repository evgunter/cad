import math,sys
M=(1<<64)-1
def h(s):
    x=0xcbf29ce484222325
    for c in s.encode(): x=((x^c)*0x100000001b3)&M
    return x
class R:
    def __init__(s,x): s.x=x&M
    def n(s):
        s.x=(s.x+0x9e3779b97f4a7c15)&M; z=s.x
        z=((z^(z>>30))*0xbf58476d1ce4e5b9)&M; z=((z^(z>>27))*0x94d049bb133111eb)&M
        return z^(z>>31)
    def k(s,n): return s.n()%n
    def of(s,xs): return xs[s.k(len(xs))]
def rot(p,k): return p[k:]+p[:k]
def prism(p,x): return "prism %r %r "%x+" ".join("%r,%r"%tuple(q) for q in p)
def inset(seed):
    r=R((seed*0x123456789abcdef1)&M^h("inset"))
    th=r.of([0.0,0.0,0.3,1.1]); sides=r.of([3,4,4,5]); depth=2+r.k(2); lo,hi=1.0,r.of([1.5,2.0])
    ng=lambda H:[(H*math.cos(t),H*math.sin(t)) for t in (th+math.tau*j/sides for j in range(sides))]
    hole=ng(1.5); o=ng(2.0); parts=[]; notch=r.k(3)==0; L=[]; note=[]
    def add(l): L.append(l); return len(L)-1
    for d in range(depth+1):
        a=rot(o,r.k(sides)); f=add(prism(a,(lo,hi)))
        if d<depth:
            q=rot(hole,r.k(sides)); g=add(prism(q,(0.0,3.0))); f=add(f"op subtract {f} {g}")
            if notch and d==0:
                c=add(prism([(-3.0,-3.0),(-0.4,-3.0),(-0.4,3.0),(-3.0,3.0)],(0.0,3.0))); f=add(f"op subtract {f} {c}")
        if d==0 or r.k(5)!=0: parts.append(f)
        ts=[r.of([0.5,0.5,0.3,0.62]) for _ in range(sides)]
        o=[(hole[i][0]+ts[i]*(hole[(i+1)%sides][0]-hole[i][0]),hole[i][1]+ts[i]*(hole[(i+1)%sides][1]-hole[i][1])) for i in range(sides)]
        cx=cy=0.0
        for p in o: cx+=p[0]/sides; cy+=p[1]/sides
        k=r.of([0.6,0.75]); hole=[(cx+k*(p[0]-cx),cy+k*(p[1]-cy)) for p in o]
        if d+1==depth and r.k(3)==0 and sides==4 and all(t==0.5 for t in ts): note.append("DISC"); break
    zt=r.of([1.0,1.0,hi]); w=r.of([3.0,1.2]); z0=r.of([0.0,0.5])
    pl=add(prism([(-w,-3.0),(3.0,-3.0),(3.0,w),(-w,w)],(z0,zt)))
    out=[]
    for two in (False,True):
        p=list(range(len(parts)))
        if two:
            for i in range(len(p)-1,0,-1):
                j=r.k(i+1); p[i],p[j]=p[j],p[i]
        K=list(L); a=parts[p[0]]
        for i in p[1:]: K.append(f"op union {a} {parts[i]}"); a=len(K)-1
        K.append(f"op intersect {pl} {a}"); K.append(f"op intersect {a} {pl}")
        out.append("\n".join([f"\n==inset {seed} order {p} {''.join(note)} depth {depth} sides {sides}"]+K))
    return "".join(out)
open("inset.docs","w").write("".join(inset(s) for s in (32,44,55)))
