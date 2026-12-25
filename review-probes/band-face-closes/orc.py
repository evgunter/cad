import math
TAU=2*math.pi
def arc(d): return math.tan(math.radians(d)/4)
def side(o,i):
    x0,y0,q=o[i]; x1,y1,_=o[(i+1)%len(o)]
    dx,dy=x1-x0,y1-y0; l=math.hypot(dx,dy); n=(-dy/l,dx/l)
    if q==0: return ('L',(x0,y0),(dx/l,dy/l),n)
    h=l*(1-q*q)/(4*q); r=l*(1+q*q)/(4*abs(q))
    return ('A',((x0+x1)/2+n[0]*h,(y0+y1)/2+n[1]*h),r,1 if q>0 else -1,4*math.atan(q))
def inset(s,g):
    if s[0]=='L': return ('L',(s[1][0]+s[3][0]*g,s[1][1]+s[3][1]*g),s[2],s[3])
    return ('A',s[1],s[2]-s[3]*g,s[3],s[4])
def dirat(s,p):
    if s[0]=='L': return s[2]
    x,y=(p[0]-s[1][0])/s[2],(p[1]-s[1][1])/s[2]
    return (-y*s[3],x*s[3])
def meet(a,b,near):
    if a[0]=='L' and b[0]=='L':
        k=a[2][0]*b[3][0]+a[2][1]*b[3][1]
        t=((b[1][0]-a[1][0])*b[3][0]+(b[1][1]-a[1][1])*b[3][1])/k
        return (a[1][0]+a[2][0]*t,a[1][1]+a[2][1]*t)
    if a[0]=='A' and b[0]=='L': a,b=b,a
    if a[0]=='L':
        c,r=b[1],b[2]; n=a[3]; h=(a[1][0]-c[0])*n[0]+(a[1][1]-c[1])*n[1]
    else:
        c,r=a[1],a[2]; dx,dy=b[1][0]-c[0],b[1][1]-c[1]; l=math.hypot(dx,dy); n=(dx/l,dy/l)
        h=(r*r-b[2]**2+l*l)/(2*l)
    d=r*r-h*h
    if d<0 or r<=0: return None
    s=math.sqrt(d); f=(c[0]+n[0]*h,c[1]+n[1]*h)
    return min([(f[0]-n[1]*t,f[1]+n[0]*t) for t in (s,-s)],key=lambda p:math.hypot(p[0]-near[0],p[1]-near[1]))
def ang(s,p,q): # turn from p to q about s centre, signed small
    c=s[1]; a=math.atan2(q[1]-c[1],q[0]-c[0])-math.atan2(p[1]-c[1],p[0]-c[0])
    return (a+math.pi)%TAU-math.pi
def trims(o,mv,g,steps=48):
    """corner points and the signed length and turn of each side; None if carriers part"""
    n=len(o); S=[side(o,i) for i in range(n)]
    P=[(v[0],v[1]) for v in o]; turn=[s[4] if s[0]=='A' else 0 for s in S]
    tang=[]
    for i in range(n):
        a,b=dirat(S[i-1],P[i]),dirat(S[i],P[i]); tang.append(a[0]*b[0]+a[1]*b[1]>1-1e-9)
    for k in range(1,steps+1):
        gk=g*k/steps; I=[inset(S[i],gk if mv[i] else 0) for i in range(n)]
        for s in I:
            if s[0]=='A' and s[2]<=0: return None
        Q=[]
        for i in range(n):
            if tang[i]:
                d=dirat(S[i],(o[i][0],o[i][1])); gg=gk if mv[i] else 0
                q=(o[i][0]-d[1]*gg,o[i][1]+d[0]*gg)
            else: q=meet(I[i-1],I[i],P[i])
            if q is None: return None
            Q.append(q)
        for i in range(n):
            if S[i][0]=='A': turn[i]+=ang(S[i],P[(i+1)%n],Q[(i+1)%n])-ang(S[i],P[i],Q[i])
        P=Q
    out=[]
    for i in range(n):
        p,q=P[i],P[(i+1)%n]
        L=(q[0]-p[0])*S[i][2][0]+(q[1]-p[1])*S[i][2][1] if S[i][0]=='L' else turn[i]*S[i][3]*I[i][2]
        out.append((I[i],p,q,L,turn[i]))
    return out
def poly(t,N):
    pts=[]
    for s,p,q,L,tn in t:
        if s[0]=='L': pts.append(p); continue
        m=max(2,int(N*abs(tn)/math.pi)); a=math.atan2(p[1]-s[1][1],p[0]-s[1][0])
        pts+= [p]+[(s[1][0]+s[2]*math.cos(a+tn*j/m),s[1][1]+s[2]*math.sin(a+tn*j/m)) for j in range(1,m)]
    return pts
import numpy as np
def crosses(loops,N):
    A=[];B=[];ids=[]
    base=0
    for t in loops:
        p=poly(t,N); n=len(p)
        for i in range(n): A.append(p[i]);B.append(p[(i+1)%n]);ids.append((base,i,n))
        base+=1
    A=np.array(A);B=np.array(B); D=B-A; l=np.array([i[0] for i in ids]); k=np.array([i[1] for i in ids]); n=np.array([i[2] for i in ids])
    dx=A[None,:,:]-A[:,None,:]
    den=D[:,None,0]*D[None,:,1]-D[:,None,1]*D[None,:,0]
    with np.errstate(all='ignore'):
        s=(dx[...,0]*D[None,:,1]-dx[...,1]*D[None,:,0])/den
        t=(dx[...,0]*D[:,None,1]-dx[...,1]*D[:,None,0])/den
    hit=(s>-1e-12)&(s<1+1e-12)&(t>-1e-12)&(t<1+1e-12)
    dd=(k[None,:]-k[:,None])%n[None,:]
    adj=(l[None,:]==l[:,None])&((dd==0)|(dd==1)|(dd==n[None,:]-1))
    return bool((hit&~adj).any())
def area(t):
    s=0
    for c,p,q,L,tn in t:
        s+=.5*(p[0]*q[1]-q[0]*p[1])
        if c[0]=='A': s+=.5*c[2]**2*(tn-math.sin(tn))
    return s
def inside(pt,p):
    c=False
    for i in range(len(p)):
        (x1,y1),(x2,y2)=p[i-1],p[i]
        if (y1>pt[1])!=(y2>pt[1]) and pt[0]<(x2-x1)*(pt[1]-y1)/(y2-y1)+x1: c=not c
    return c
def valid(loops,mvs,g,N=120):
    T=[]
    for o,m in zip(loops,mvs):
        t=trims(o,m,g)
        if t is None or any(x[3]<=0 for x in t): return False
        T.append(t)
    if crosses(T,N): return False
    outer=poly(T[0],N)
    # holes stay inside the outer loop and out of one another
    for i,h in enumerate(T[1:],1):
        if not inside(h[0][1],outer): return False
        for j,k in enumerate(T[1:],1):
            if i!=j and inside(h[0][1],poly(k,N)): return False
    return True
def limit(loops,mvs,hi,n=240):
    lo=0
    for k in range(1,n+1):
        if not valid(loops,mvs,hi*k/n,160): up=hi*k/n; break
        lo=hi*k/n
    else: return None
    for _ in range(26):
        m=(lo+up)/2
        if valid(loops,mvs,m,300): lo=m
        else: up=m
    return lo
def moved(loops,mvs,size,verb,n=400):
    A=lambda g: sum(area(trims(o,m,g,16)) for o,m in zip(loops,mvs))
    A0=A(0)
    def simp(f,b):
        h=b/(2*n); return h/3*(f(0)+f(b)+sum(f(i*h)*(4 if i%2 else 2) for i in range(1,2*n)))
    if verb=='f': return simp(lambda u:(A0-A(size*(1-math.sin(u*u))))*size*math.sin(u*u)*2*u, math.sqrt(math.pi/2))
    return simp(lambda u:(A0-A(size*(1-u*u)))*size*2*u,1)
if __name__=='__main__':
    q=[(0,0,0),(1,0,arc(90)),(0,1,0)]
    print(limit([q],[[1]*3],1), 2**.5-1)
    t=[(0,0,0),(4,0,0),(0,3,0)]; print(limit([t],[[1]*3],2), moved([t],[[1]*3],.5,'c'))
    f=[[(-1,-1,0),(1,-1,0),(1,1,0),(-1,1,0)],[(-.8,-.8,0),(-.8,.8,0),(.8,.8,0),(.8,-.8,0)]]
    print(limit(f,[[1]*4]*2,.5))
