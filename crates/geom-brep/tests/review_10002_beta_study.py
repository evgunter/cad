# Rounding study of the cone section's beta: the PR's reading (weighted focus/rise
# on chart components) against main's (focus alone, radial parts in space), each
# evaluated in f64 in the kernel's operation order and exactly (mpmath, 60 digits)
# on the same f64 data, and both against the true section's beta.
import math, random, sys
from mpmath import mp, mpf, sin, cos, tan, sqrt
mp.dps = 60
U = 2.0**-53
def dot(a,b): return a[0]*b[0]+a[1]*b[1]+a[2]*b[2]
def cross(a,b): return (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0])
def sub(a,b): return (a[0]-b[0],a[1]-b[1],a[2]-b[2])
def add(a,b): return (a[0]+b[0],a[1]+b[1],a[2]+b[2])
def scl(a,k): return (a[0]*k,a[1]*k,a[2]*k)
def new_beta(d, sq, one, zero):
    axis,u_ref,cv,e_u,e_v,w,major,minor,s,c,ns = d
    rad = lambda v: (dot(v,u_ref), dot(v,cv))
    r_v, al, ac = rad(w), rad(e_u), rad(e_v)
    short = sq(al[0]*al[0]+al[1]*al[1])
    focus = one - (r_v[0]*al[0]+r_v[1]*al[1])/(major*(short*short))
    rise = zero - ns*(s/c)*dot(e_u,axis)/short
    weight = (c*c)*(one - rise*rise)
    ecc = (one-weight)*focus + weight*rise
    ratio = minor*sq(ac[0]*ac[0]+ac[1]*ac[1])/(major*short)
    return ecc/(one+ratio), focus, rise, weight
def main_beta(d, sq, one, zero):
    axis,u_ref,cv,e_u,e_v,w,major,minor,s,c,ns = d
    rad = lambda v: sub(v, scl(axis, dot(v,axis)))
    r_v, ra, rb = rad(w), rad(scl(e_u,major)), rad(scl(e_v,minor))
    ecc = one - dot(r_v,ra)/dot(ra,ra)
    return ecc/(one + sq(dot(rb,rb))/sq(dot(ra,ra)))
def rot(q):
    a,b,c,d = q
    return ((a*a+b*b-c*c-d*d, 2*(b*c+a*d), 2*(b*d-a*c)),
            (2*(b*c-a*d), a*a-b*b+c*c-d*d, 2*(c*d+a*b)),
            (2*(b*d+a*c), 2*(c*d-a*b), a*a-b*b-c*c+d*d))  # columns
def apply(R,v): return add(add(scl(R[0],v[0]),scl(R[1],v[1])),scl(R[2],v[2]))
def draw(rng, alpha, f, nappe, flip):
    al = mpf(alpha); phi = mpf(f)*(mp.pi/2-al); T = tan(al); h = mpf(rng.uniform(0.3,3.0))*nappe
    q = [mpf(rng.gauss(0,1)) for _ in range(4)]; n = sqrt(sum(x*x for x in q)); q=[x/n for x in q]
    R = rot(q); t = tuple(mpf(rng.uniform(-2,2)) for _ in range(3))
    # canonical: axis z, apex origin, plane through (0,0,h) normal (sin phi,0,cos phi)
    s1 = abs(h)*T/(cos(phi)+nappe*T*sin(phi)); s2 = -abs(h)*T/(cos(phi)-nappe*T*sin(phi))
    sc, a = (s1+s2)/2, (s1-s2)/2
    eu = (cos(phi), mpf(0), -sin(phi)); ev = (mpf(0),mpf(1),mpf(0))
    center = add((mpf(0),mpf(0),h), scl(eu, sc))
    b = sqrt((center[2]*T)**2 - center[0]**2)
    if flip: eu = scl(eu,-1); ev = scl(ev,-1)
    e_true = -nappe*T*dot(eu,(0,0,1))/sqrt(eu[0]**2+eu[1]**2)
    beta_true = e_true/(1+sqrt(1-e_true**2))
    g = lambda v: tuple(float(x) for x in apply(R,v))
    gp = lambda v: tuple(float(x) for x in add(apply(R,v),t))
    axis,u_ref,e_u,e_v = g((0,0,1)), g((1,0,0)), g(eu), g(ev)
    cv = cross(axis,u_ref)
    apex, cen = gp((0,0,0)), gp(center)
    major, minor = float(a), float(b)
    w = sub(add(cen, scl(e_u, major)), apex)
    s, c = math.sin(alpha), math.cos(alpha)
    return (axis,u_ref,cv,e_u,e_v,w,major,minor,s,c,float(nappe)), beta_true, e_true
def M(d): return tuple(tuple(mpf(x) for x in v) if isinstance(v,tuple) else mpf(v) for v in d)
rng = random.Random(int(sys.argv[1]) if len(sys.argv)>1 else 20261223)
alphas=[0.01,0.1,0.3,0.45,0.8,1.2,1.5,1.565]; fs=[0.0,1e-6,0.05,0.2,0.5,0.8,0.95,0.99,0.999,0.9999]
print("alpha f | new: rms max (eval, u) | main: rms max (eval, u) | vs true section, in u*lever: new rms max | main rms max | weight")
tot={'ne':[], 'me':[], 'nt':[], 'mt':[]}
for alpha in alphas:
    for f in fs:
        ne=[];me=[];nt=[];mt=[];ws=[]
        for _ in range(120):
            d,bt,et = draw(rng, alpha, f*rng.choice([1,-1]), rng.choice([1,-1]), rng.random()<0.5)
            bn,fo,ri,wt = new_beta(d, math.sqrt, 1.0, 0.0); bm = main_beta(d, math.sqrt, 1.0, 0.0)
            xn = new_beta(M(d), sqrt, mpf(1), mpf(0))[0]; xm = main_beta(M(d), sqrt, mpf(1), mpf(0))
            ne.append(float(abs(bn-xn))/U); me.append(float(abs(bm-xm))/U)
            nt.append(float(abs(bn-bt))/U); mt.append(float(abs(bm-bt))/U); ws.append(wt)
        r=lambda v: math.sqrt(sum(x*x for x in v)/len(v))
        print("%6.3f %7.4g | %6.2f %6.2f | %8.2f %8.2f | %9.2f %9.2f | %9.2f %9.2f | %.3g"%(alpha,f,r(ne),max(ne),r(me),max(me),r(nt),max(nt),r(mt),max(mt),sum(ws)/len(ws)))
        for k,v in zip(('ne','me','nt','mt'),(ne,me,nt,mt)): tot[k]+=v
r=lambda v: math.sqrt(sum(x*x for x in v)/len(v))
print("ALL eval: new rms %.2f max %.2f | main rms %.2f max %.2f ; vs truth: new rms %.2f max %.2f | main rms %.2f max %.2f"%(r(tot['ne']),max(tot['ne']),r(tot['me']),max(tot['me']),r(tot['nt']),max(tot['nt']),r(tot['mt']),max(tot['mt'])))
worse=sum(1 for a,b in zip(tot['nt'],tot['mt']) if a>2*b and a>4); better=sum(1 for a,b in zip(tot['nt'],tot['mt']) if b>2*a and b>4)
print("vs truth: new worse than main by >2x (and >4u): %d of %d; main worse than new: %d"%(worse,len(tot['nt']),better))
