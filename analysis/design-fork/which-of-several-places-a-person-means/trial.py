# Shaft (radius R, axis x) with a cross hole (radius r, tilt b from square, turned g, offset h across), cut lengthwise by a
# plane (offset d, turned t). Corners: on the line y'=+-s of the shaft in the plane, the two roots of the hole's quadratic.
import math,random
random.seed(1)
A=lambda x:math.radians(x)
def corners(v):
    R,r,d,h,b,g,t=v
    if R<=0 or r<=0: return {}
    n=(0,math.sin(t),math.cos(t)); w=(0,math.cos(t),-math.sin(t))
    q=R*R-d*d
    if q<=0: return {}
    u=(math.sin(b),math.cos(b)*math.cos(g),math.cos(b)*math.sin(g)); o=(0,-math.sin(g)*h,math.cos(g)*h)
    out={}
    for sg in(1,-1):
        p=[d*n[i]+sg*math.sqrt(q)*w[i]-o[i] for i in range(3)]
        # |p+x e|^2-((p+x e).u)^2=r^2
        a=1-u[0]**2; pu=sum(p[i]*u[i] for i in range(3)); B=p[0]-pu*u[0]; C=sum(c*c for c in p)-pu*pu-r*r
        D=B*B-a*C
        if D>0 and a>1e-9: out[sg]=D
    return out
def run(kind,k):
    ok=bad=gone=0
    while ok+bad<20000:
        R=10; v=[R,R*random.uniform(.15,.7),R*random.uniform(-.5,.5),R*random.choice([0,0,random.uniform(-.3,.3)]),A(random.choice([0,0,random.uniform(-40,40)])),A(random.uniform(0,90)*random.choice([0,1])),A(random.choice([0,random.uniform(-30,30)]))]
        c=corners(v)
        if not c: continue
        w=list(v)
        for i in random.sample(range(7),k):
            if i<4: w[i]+= (abs(v[i]) or R*.2)*random.choice([-1,1])*kind[0]
            else: w[i]+=A(kind[1])*random.choice([-1,1])
        sg=random.choice(list(c)); 
        if sg not in corners(w): gone+=1; continue
        if all(sg in corners([a+(b-a)*j/200 for a,b in zip(v,w)]) for j in range(201)): ok+=1
        else: bad+=1
    return ok,bad,gone
for name,kind in(("10%/10deg",(.1,10)),("50%/45deg",(.5,45))):
    for k in(1,2):
        ok,bad,gone=run(kind,k); print(name,k,"value(s): still there",ok+bad,"meets its twin on the way",bad,"%.2f%%"%(100*bad/(ok+bad)),"gone",gone)
