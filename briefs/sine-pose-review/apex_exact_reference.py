import math, sys, random
import mpmath as mp
mp.mp.dps = 80
def dot(a,b): return a[0]*b[0]+a[1]*b[1]+a[2]*b[2]
def cross(a,b): return (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0])
def add(a,b): return tuple(x+y for x,y in zip(a,b))
def sub(a,b): return tuple(x-y for x,y in zip(a,b))
def scale(a,k): return tuple(x*k for x in a)
def norm(a): return math.sqrt(dot(a,a))
def head(a1,al1,a2,al2, cosmut=False, crossmut=False):
    s, d = add(a1,a2), sub(a1,a2)
    sum2, diff2, apart = dot(s,s), dot(d,d), dot(s,d)
    n1, n2 = norm(a1), norm(a2)
    c1, c2 = math.cos(al1), math.cos(al2)
    cos_diff = 2.0*math.sin((al1+al2)/2.0)*math.sin((al2-al1)/2.0)
    if cosmut: cos_diff = c1-c2
    on_sum = c1*n1 + c2*n2
    on_diff = cos_diff*n1 + c2*apart/(n1+n2)
    det = sum2*diff2 - apart**2
    base = add(scale(s,(diff2*on_sum-apart*on_diff)/det), scale(d,(sum2*on_diff-apart*on_sum)/det))
    cr = cross(d,a1) if diff2-sum2 <= 0 else cross(a1,s)
    if crossmut: cr = cross(a1,a2)
    ac = scale(cr, 1/norm(cr))
    disc = 1.0 - dot(base,base)
    return base, ac, disc
def old(a1,al1,a2,al2):
    c1,c2=math.cos(al1),math.cos(al2)
    s,d=add(a1,a2),sub(a1,a2); sn,dn=norm(s),norm(d)
    am=(c1+c2)/sn; an=(c1-c2)/dn
    base=add(scale(s,am/sn),scale(d,an/dn)); cr=cross(a1,a2)
    return base, scale(cr,1/norm(cr)), 1.0-am*am-an*an
def exact(a1,al1,a2,al2):
    A1=[mp.mpf(x) for x in a1]; A2=[mp.mpf(x) for x in a2]
    mdot=lambda a,b: sum(x*y for x,y in zip(a,b))
    n1=mp.sqrt(mdot(A1,A1)); n2=mp.sqrt(mdot(A2,A2))
    r1=mp.cos(mp.mpf(al1))*n1; r2=mp.cos(mp.mpf(al2))*n2
    g11,g22,g12=mdot(A1,A1),mdot(A2,A2),mdot(A1,A2)
    det=g11*g22-g12*g12
    x=(g22*r1-g12*r2)/det; y=(g11*r2-g12*r1)/det
    base=[x*p+y*q for p,q in zip(A1,A2)]
    cr=[A1[1]*A2[2]-A1[2]*A2[1], A1[2]*A2[0]-A1[0]*A2[2], A1[0]*A2[1]-A1[1]*A2[0]]
    cn=mp.sqrt(mdot(cr,cr)); ac=[c/cn for c in cr]
    disc=1-mdot(base,base)
    return base,ac,disc
def err(f, a1,al1,a2,al2, **kw):
    b,ac,disc = f(a1,al1,a2,al2,**kw)
    B,AC,D = exact(a1,al1,a2,al2)
    if D<=0 or disc<=0: return None
    worst=0
    for sg in (1,-1):
        r=[bb+sg*math.sqrt(disc)*a for bb,a in zip(b,ac)]
        R=[BB+sg*mp.sqrt(D)*A for BB,A in zip(B,AC)]
        e=mp.sqrt(sum((mp.mpf(x)-y)**2 for x,y in zip(r,R)))
        worst=max(worst,float(e))
    return worst
random.seed(int(sys.argv[1]) if len(sys.argv)>1 else 1)
u=2**-53
print("tilt      frac  head(u)   old(u)    cosmut(u) crossmut(u)")
for k in [3,5,7,8,9,10,11,12,13,14]:
    tilt=10.0**-k
    W={}
    for trial in range(200):
        v=[random.gauss(0,1) for _ in range(3)]; nv=norm(v); a1=tuple(x/nv for x in v)
        w=[random.gauss(0,1) for _ in range(3)]; t=dot(w,a1); w=[x-t*y for x,y in zip(w,a1)]; nw=norm(w); w=[x/nw for x in w]
        a2=tuple(math.cos(tilt)*x+math.sin(tilt)*y for x,y in zip(a1,w)); n2=norm(a2); a2=tuple(x/n2 for x in a2)
        al1=random.uniform(0.2,1.3)
        frac=random.choice([0.0,0.3,0.7,0.95,-0.5])
        al2=al1+frac*norm(cross(a1,a2))
        for name,f,kw in [("head",head,{}),("old",old,{}),("cos",head,{"cosmut":True}),("crs",head,{"crossmut":True})]:
            e=err(f,a1,al1,a2,al2,**kw)
            if e is not None: W[name]=max(W.get(name,0),e)
    print(f"{tilt:.0e} mixed {W.get('head',0)/u:9.3g} {W.get('old',0)/u:9.3g} {W.get('cos',0)/u:9.3g} {W.get('crs',0)/u:9.3g}")
