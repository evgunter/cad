import math,sys,re
def gauss(n=60):
    xs=[];ws=[]
    for i in range(n):
        x=math.cos(math.pi*(i+.75)/(n+.5))
        for _ in range(50):
            p0,p1=1.,0.
            for j in range(n): p0,p1=((2*j+1)*x*p0-j*p1)/(j+1),p0
            dp=n*(x*p0-p1)/(x*x-1); dx=p0/dp; x-=dx
            if abs(dx)<1e-16: break
        xs.append(x);ws.append(2/((1-x*x)*dp*dp))
    return xs,ws
X,W=gauss()
def quad(f,a,b,pieces=64):
    s=0;h=(b-a)/pieces
    for k in range(pieces):
        m=a+h*(k+.5)
        s+=sum(w*f(m+h/2*x) for x,w in zip(X,W))*h/2
    return s
def seg(d):   # disc area beyond distance d
    d=max(-1,min(1,d)); return math.acos(d)-d*math.sqrt(1-d*d)
def segpoly(d,phi): # area of {y>=0, x cos phi + y sin phi > d} in unit disc, by theta
    # polar: integral over theta in (0,pi) of max(0,1-rho^2)/2, rho=d/cos(theta-phi), for d>0
    a=math.acos(max(-1,min(1,d)))
    lo,hi=max(0,phi-a),min(math.pi,phi+a)
    if hi<=lo: return 0
    return quad(lambda t:(1-(d/math.cos(t-phi))**2)/2,lo,hi,2)
def above(psi,phi,half):
    t=math.tan(psi)
    # substitute z=s^2 to soften the d->1 end
    zmax=1.0
    f=(lambda d:segpoly(d,phi)) if half else seg
    return quad(lambda s:f(1-s*s*t)*2*s,0,1,24 if half else 200)
if __name__=="__main__":
    bad=0;n=0
    for l in open(sys.argv[1]):
        m=re.match(r"R T (\w+) (\S+) (\S+) S\.(\w+) ok .* vol=(\S+)",l)
        if not m: continue
        rim,psi,phi,h,v=m.groups();psi=float(psi);phi=float(phi)
        tot=math.pi/(2 if rim=="half" else 1)
        a=above(psi,phi,rim=="half") if 1-math.tan(psi)>0 else None
        if a is None: print("skip",l[:40]);continue
        e=a if h=="Above" else tot-a
        n+=1;ok=abs(e-float(v))<1e-7*max(1,1)
        bad+=not ok
        if not ok or "valid" not in l or "INVALID" in l: print(rim,psi,phi,h,e,v,"valid" in l and "INVALID" not in l)
    print(n,"checked",bad,"off")
