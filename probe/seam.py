import numpy as np, math
def basis(knots,p,t):
    n=len(knots)-p-1
    if t>=knots[-1]: k=n-1
    else: k=np.searchsorted(knots,t,side='right')-1
    N=np.zeros(p+1);N[0]=1
    for d in range(1,p+1):
        s=0
        for r in range(d):
            a=knots[k+r+1];b=knots[k+1-d+r];tmp=N[r]/(a-b);N[r]=s+(a-t)*tmp;s=(t-b)*tmp
        N[d]=s
    return k-p,N
def fit(P,p=5):
    m=len(P);u=np.arange(m)/(m-1)
    kn=np.r_[[0]*(p+1),[u[j:j+p].mean() for j in range(1,m-p)],[1]*(p+1)]
    A=np.zeros((m,m))
    for i,t in enumerate(u):
        s,N=basis(kn,p,t);A[i,s:s+p+1]=N
    C=np.linalg.solve(A,P)
    def ev(t):
        s,N=basis(kn,p,t);return N@C[s:s+p+1]
    return ev
def seam(rims,V,r):
    # rims: ('L',n,d) n.p=d+out ; ('C',c,R,sgn) radius R+sgn*out
    def over(w,near):
        A,B=rims
        def circ(q):return np.array(q[1]),q[2]+q[3]*w
        if A[0]=='L':
            c,R=circ(B);n=np.array(A[1]);h=A[2]+w-n@c;s=R*R-h*h
            if s<0:return None
            s=math.sqrt(s);t=np.array([-n[1],n[0]]);q=[c+n*h+t*s,c+n*h-t*s]
        else:
            c,R=circ(A);e,S=circ(B);v=e-c;l=np.linalg.norm(v);n=v/l;a=(R*R-S*S+l*l)/(2*l);s=R*R-a*a
            if s<0:return None
            s=math.sqrt(s);t=np.array([-n[1],n[0]]);q=[c+n*a+t*s,c+n*a-t*s]
        return min(q,key=lambda z:np.linalg.norm(z-near))
    # w is offset INWARD from the rim; branch fixed by the vertex
    V=np.array(V,float)
    side=None
    def P(th):
        w=r*(1-math.sin(th))
        # follow
        A,B=rims
        q=V
        q=over(w,V)
        return None if q is None else np.array([q[0],q[1],-r*(1-math.cos(th))])
    return P
def study(name,rims,V,r,eps):
    P=seam(rims,V,r)
    if P(0) is None: return name,'apart'
    # delta from branch: numerically, extend theta negative to fold
    lo,hi=0,-math.pi/2
    if P(hi) is None:
        for _ in range(60):
            m=(lo+hi)/2
            if P(m) is None:hi=m
            else:lo=m
        beta=-lo; q=math.pi/2;nr=math.sqrt(beta);dl=2*nr/(math.sqrt(q+beta)-nr)
    else: dl=None
    for cnt in(16,32,64,128,256):
        for cr in(0,1):
            f=(lambda t:t*(t+dl)/(1+dl)) if cr and dl else (lambda t:t)
            pt=lambda t:P(math.pi/2*f(t))
            ev=fit(np.array([pt(i/(cnt-1)) for i in range(cnt)]))
            if all(np.linalg.norm(ev((2*i-1)/(2*(cnt-1)))-pt((2*i-1)/(2*(cnt-1))))<=.125*eps for i in range(1,cnt)):
                ts=np.r_[np.geomspace(1e-9,1/(cnt-1),400),np.linspace(1/(cnt-1),1,20*cnt)]
                E=np.array([ev(t) for t in ts]);dev=max(np.linalg.norm(ev(t)-pt(t)) for t in ts)
                dE=np.diff(E,axis=0);T=np.diff(np.array([pt(t) for t in ts]),axis=0)
                keep=np.linalg.norm(T,axis=1)>1e-11
                back=((dE*T).sum(1)<=0)&keep
                # the angle between fit tangent and true, near the start
                c=(dE*T).sum(1)/np.linalg.norm(dE,axis=1)/np.linalg.norm(T,axis=1)
                return name,cnt,cr,'dev/eps %.3f'%(dev/eps),'back %d'%back.sum(),'min cos %.6f'%c[keep].min()
    return name,'none'
import sys
half=lambda r:([('L',(0,1),0.),('C',(0,0),1.,-1)],(1,0),r)
def lens(R1,x1,R2,x2,s1,s2,r):
    l=x2-x1;a=(R1*R1-R2*R2+l*l)/(2*l);h=math.sqrt(R1*R1-a*a)
    return([('C',(x1,0),R1,s1),('C',(x2,0),R2,s2)],(x1+a,h),r)
def skew(phi,R,r): # line y=0, circle through V=(0,0), tangent off by phi
    return([('L',(0,1),0.),('C',(R*math.sin(phi),R*math.cos(phi)),R,-1)],(0,0),r)
for eps in(1e-6,1e-9):
    for r in(.001,.05,.3,.49,.4999,.499999):print(eps,study('half %g'%r,*half(r),eps))
    for r in(.01,.2,.45):
        print(eps,study('lens %g'%r,*lens(1,-.5,1,.5,-1,-1,r),eps));print(eps,study('crescent %g'%r,*lens(1,0,.8,.9,-1,1,r*.4),eps))
    for ph in(17,25,30,60):
        for r in(.003,.02,.3):print(eps,study('skew%d %g'%(ph,r),*skew(math.radians(ph),.4,r*.4),eps))
