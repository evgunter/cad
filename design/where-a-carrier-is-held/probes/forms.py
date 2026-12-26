"""f64 against 60-digit truth: a cone held at its apex or about its piece; a line re-anchored at each move."""
import mpmath as mp, random, math, statistics as st
mp.mp.dps = 60
random.seed(7)
F=float
def unit():
    while True:
        v=[random.gauss(0,1) for _ in range(3)]; n=math.sqrt(sum(x*x for x in v))
        if n>.1: return [x/n for x in v]
def M(v): return [mp.mpf(x) for x in v]
def dot(a,b): return a[0]*b[0]+a[1]*b[1]+a[2]*b[2]
def norm(a): return mp.sqrt(dot(a,a))
def cross(a,b): return [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
# signed distance of p to the cone c, unit axis a (exactly normalised), radius r at c, half-angle al; exact
def dist(p,c,a,r,al):
    a=M(a); n=norm(a); a=[x/n for x in a]; w=[x-y for x,y in zip(M(p) if not isinstance(p[0],mp.mpf) else p,M(c))]
    h=dot(w,a); rho=norm([x-h*y for x,y in zip(w,a)])
    return (rho-mp.mpf(r))*mp.cos(al)-h*mp.sin(al)
print("A. The stored f64 numbers' own surface against the cone meant, at the piece (no reading at all)")
print("   r, taper, height | apex off (m) | apex form worst (m) | held form worst (m)   [200 poses]")
for r,tap,H in [(100,3e-4,10),(10,1e-4,10),(1,1e-7,1),(1,1e-3,2),(.5,2e-3,5),(1,.1,1)]:
    al=mp.atan(mp.mpf(tap)/H); wa=wh=0
    for _ in range(200):
        c=[random.uniform(-500,500) for _ in range(3)]; a=unit()
        A=M(a); n=norm(A); A=[x/n for x in A]
        ap=[F(mp.mpf(x)-y*(-(mp.mpf(r)/mp.tan(al)))) for x,y in zip(c,A)]   # axis toward the narrow end is +A
        # the cone narrows along +A: apex at c + A r/tan(al); opening axis is -A
        q=unit(); e=cross(A,M(q)); n=norm(e); e=[x/n for x in e]
        for h in (0,H):
            p=[mp.mpf(x)+y*h+z*(mp.mpf(r)-h*mp.tan(al)) for x,y,z in zip(c,A,e)]
            wa=max(wa,abs(dist(p,ap,[-x for x in a],0.0,mp.mpf(F(al)))))
            wh=max(wh,abs(dist(p,c,[-x for x in a],float(r),mp.mpf(F(al)))))
    print(f"   {r}, {tap}, {H} | {float(r/mp.tan(al)):.3g} | {float(wa):.2g} | {float(wh):.2g}")
print("B. One point against the cone read in f64 on well-posed arithmetic, from each form (reading error alone)")
def fdist(p,c,a,r,al):
    w=[x-y for x,y in zip(p,c)]; h=dot(w,a); t=[x-h*y for x,y in zip(w,a)]
    return (math.sqrt(dot(t,t))-r)*math.cos(al)-h*math.sin(al)
for r,tap,H in [(100,3e-4,10),(1,1e-7,1),(.5,2e-3,5)]:
    al=math.atan(tap/H); ea=eh=0
    for _ in range(3000):
        c=[random.uniform(-500,500) for _ in range(3)]; a=unit(); ap=[x-y*(r/math.tan(al)) for x,y in zip(c,a)]
        p=[x+y*H*random.random()+z*r for x,y,z in zip(c,a,unit())]
        ea=max(ea,abs(fdist(p,ap,a,0.0,al)-F(dist(p,ap,a,0.0,mp.mpf(al)))))
        eh=max(eh,abs(fdist(p,c,a,r,al)-F(dist(p,c,a,r,mp.mpf(al)))))
    print(f"   {r}, {tap}, {H}: apex {ea:.2g} m, held {eh:.2g} m")
print("C. A line (origin at its edge's end, 1 m long) turned 100 times about random axes: carried, or re-anchored nearest the world origin")
def rot(ax,t):
    c,s=math.cos(t),math.sin(t); x,y,z=ax
    return [[c+x*x*(1-c),x*y*(1-c)-z*s,x*z*(1-c)+y*s],[y*x*(1-c)+z*s,c+y*y*(1-c),y*z*(1-c)-x*s],[z*x*(1-c)-y*s,z*y*(1-c)+x*s,c+z*z*(1-c)]]
def ap(R,v): return [dot(r,v) for r in R]
sh=[];gc=gn=0
for _ in range(300):
    o=[random.uniform(-500,500) for _ in range(3)]; d=unit()
    e=[x+y for x,y in zip(o,d)]
    oc,dc=o[:],d[:]; t0=-dot(o,d); on=[x+y*t0 for x,y in zip(o,d)]; dn=d[:]; tn=-t0
    pt=M(o); 
    for k in range(100):
        R=rot(unit(),random.uniform(-3,3)); T=[random.uniform(-1,1) for _ in range(3)]
        mv=lambda v:[x+y for x,y in zip(ap(R,v),T)]
        o=mv(o); oc=mv(oc); on=mv(on); dn=ap(R,dn); dc=ap(R,dc)
        s=-dot(on,dn)/dot(dn,dn); on=[x+y*s for x,y in zip(on,dn)]; tn-=s; sh.append(abs(s))
    n=math.sqrt(dot(dn,dn)); u=[x/n for x in dn]
    gn=max(gn,math.dist([x+y*tn for x,y in zip(on,u)],o)); gc=max(gc,math.dist(oc,o))
print(f"   parameter shift per move, moves of up to 1 m: median {st.median(sh):.2g} m, max {max(sh):.2g} m; start vertex off its stored point after 100 moves: carried {gc:.2g} m, re-anchored {gn:.2g} m")
print("D. One plane stated by two origins 1-100 m apart, each stored at its point nearest the world origin: bit-equal?")
for moved in (False,True):
    eq=0;N=5000
    for _ in range(N):
        n=unit(); q=unit(); e=cross(n,q); m=math.sqrt(dot(e,e)); e=[x/m for x in e]
        o=[random.uniform(-500,500) for _ in range(3)]; b=[x+y*random.uniform(1,100) for x,y in zip(o,e)]
        if moved:
            R=rot(unit(),1.0); o,b,n=ap(R,o),ap(R,b),ap(R,n)
        near=lambda p:[F(x) for x in (lambda nn,h:[h*y for y in nn])(M(n),dot(M(p),M(n))/dot(M(n),M(n)))]
        eq+=near(o)==near(b)
    print(f"   {'after one turn' if moved else 'as stated'} (exact slide, rounded once): {eq}/{N}")
