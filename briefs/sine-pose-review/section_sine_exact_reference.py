import math, random
import mpmath as mp
mp.mp.dps=60
def dot(a,b): return sum(x*y for x,y in zip(a,b))
def cross(a,b): return (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0])
def norm(a): return math.sqrt(dot(a,a))
def unit(a):
    n=norm(a); return tuple(x/n for x in a)
def sine_f64(n,p,o,a,r):
    d=tuple(x-y for x,y in zip(p,o)); h=dot(d,a); w=tuple(x-h*y for x,y in zip(d,a))
    g=unit(tuple(x/r for x in w)); return norm(cross(n,g))
def sine_exact(n,p,o,a,r):
    N=[mp.mpf(x) for x in n]; P=[mp.mpf(x) for x in p]; O=[mp.mpf(x) for x in o]; A=[mp.mpf(x) for x in a]
    d=[x-y for x,y in zip(P,O)]; aa=sum(x*x for x in A); h=sum(x*y for x,y in zip(d,A))/aa
    w=[x-h*y for x,y in zip(d,A)]; wn=mp.sqrt(sum(x*x for x in w)); g=[x/wn for x in w]
    c=[N[1]*g[2]-N[2]*g[1], N[2]*g[0]-N[0]*g[2], N[0]*g[1]-N[1]*g[0]]
    return float(mp.sqrt(sum(x*x for x in c)))
random.seed(7)
print("r      L     psi      worst |f64/exact-1|   (definite needs sin*L > 1e-8)")
for r,L,psi in [(1.0,1.0,1e-7),(1.0,500.0,5e-11),(0.05,500.0,5e-11),(1e-2,500.0,5e-11),(1e-3,500.0,5e-11),(1e-3,500.0,5e-10),(1e-3,100.0,3e-10),(1e-2,900.0,3e-11)]:
    worst=0
    for t in range(300):
        a=unit([random.gauss(0,1) for _ in range(3)])
        e=[random.gauss(0,1) for _ in range(3)]; k=dot(e,a); e=unit([x-k*y for x,y in zip(e,a)])
        o=tuple(random.uniform(-100,100) for _ in range(3))
        p=tuple(oo+L*aa+r*ee for oo,aa,ee in zip(o,a,e))     # a vertex on the wall, L along the axis from the frame origin
        n=unit(tuple(math.cos(psi)*ee+math.sin(psi)*aa for ee,aa in zip(e,a)))   # the plane's normal: the wall's turned psi along the ruling
        f=sine_f64(n,p,o,a,r); x=sine_exact(n,p,o,a,r)
        worst=max(worst,abs(f/x-1))
    print(f"{r:<6g} {L:<5g} {psi:<8g} {worst:.3g}")
