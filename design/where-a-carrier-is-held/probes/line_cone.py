"""A line against a slender cone: the roots from the apex's quadratic and from the held circle's, f64 against 60 digits.
Held form: Q(t) = c2(rho^2 - r^2) - 2 r h s c - h^2 s2 with rho^2 - r^2 read about the held point beside the run."""
import mpmath as mp, math, random
mp.mp.dps=60; random.seed(3)
def dot(a,b): return a[0]*b[0]+a[1]*b[1]+a[2]*b[2]
def unit():
    v=[random.gauss(0,1) for _ in range(3)]; n=math.sqrt(dot(v,v)); return [x/n for x in v]
def quad(o,d,p,a,r,al,m):
    # line o+td against the cone about p, axis a (opening), radius r at p; r=0 is the apex form
    s,c=m.sin(al),m.cos(al); w=[x-y for x,y in zip(o,p)]
    sh=-dot(w,d)/dot(d,d); w=[x+y*sh for x,y in zip(w,d)]
    da,wa=dot(d,a),dot(w,a)
    dr=[x-y*da for x,y in zip(d,a)]; wr=[x-y*wa for x,y in zip(w,a)]
    A=c*c*dot(dr,dr)-s*s*da*da; B=c*c*dot(dr,wr)-r*s*c*da-s*s*wa*da
    C=c*c*(dot(wr,wr)-r*r)-2*r*s*c*wa-s*s*wa*wa
    q=B*B-A*C
    if q<=0: return None
    q=m.sqrt(q); k=-(B+q) if B>0 else -(B-q)
    return sorted([sh+k/A,sh+C/k])
for r,tap,H in [(100,3e-4,10),(1,1e-7,1),(.5,2e-3,5),(1,.1,1)]:
    al=math.atan(tap/H); L=r/math.tan(al); ea=eh=0; n=miss=0
    for _ in range(1500):
        c=[random.uniform(-500,500) for _ in range(3)]; a=unit()
        o=[x+y*H*random.random()+z*r*.6*random.random() for x,y,z in zip(c,a,unit())]; d=unit()
        ap=[x-y*L for x,y in zip(c,a)]
        M=lambda v:[mp.mpf(x) for x in v]
        am=M(a); nn=mp.sqrt(dot(am,am)); am=[x/nn for x in am]
        t=quad(M(o),M(d),M(c),am,mp.mpf(r),mp.mpf(al),mp)
        g=quad(o,d,ap,a,0.0,al,math); h=quad(o,d,c,a,float(r),al,math)
        if t is None or max(map(abs,t))>50*r: continue
        n+=1
        if g is None: miss+=1
        else: ea=max(ea,*[abs(x-float(y)) for x,y in zip(g,t)])
        eh=max(eh,*[abs(x-float(y)) for x,y in zip(h,t)])
    print(f"r {r}, taper {tap}, height {H}, apex {L:.3g} m off: {n} lines; root error worst: apex form {ea:.2g} m ({miss} lost), held form {eh:.2g} m")
