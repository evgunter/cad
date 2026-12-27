import numpy as np
def basis(kn,p,x):
    n=len(kn)-p-1; B=np.zeros((len(x),n+p))
    for i in range(n+p):
        if kn[i]<kn[i+1]: B[:,i]=(x>=kn[i])&(x<kn[i+1])
    last=np.max(np.nonzero(np.diff(kn)>0)[0]); B[x==kn[-1],:]=0; B[x==kn[-1],last]=1
    for d in range(1,p+1):
        Bn=np.zeros_like(B)
        for i in range(n+p-d):
            a=kn[i+d]-kn[i]; b=kn[i+d+1]-kn[i+1]
            if a>0: Bn[:,i]+=(x-kn[i])/a*B[:,i]
            if b>0: Bn[:,i]+=(kn[i+d+1]-x)/b*B[:,i+1]
        B=Bn
    return B[:,:n]
R=1.2; ZTOP=3.0; ZTUBE=ZTOP-2*R
on=[(0,ZTOP),(R,ZTOP+R),(2*R,ZTOP),(R,ZTOP-R),(0,ZTUBE)]; cs=[(R,ZTOP)]*3+[(R,ZTUBE)]
ctrl=[on[0]]
for k in range(4):
    a,b,c=on[k],on[k+1],cs[k]; ctrl+=[(a[0]+b[0]-c[0],a[1]+b[1]-c[1]),b]
ctrl=np.array(ctrl,float); w=np.array([1,2**-.5]*4+[1]); kn=np.array([0,0,0,1,1,2,2,3,3,4,4,4.])
def P(t):
    B=basis(kn,2,np.asarray(t,float)); return (B@(ctrl*w[:,None]))/(B@w)[:,None]
def dist(q):
    out=[]
    for x,z in q:
        a=np.arctan2(z-ZTOP,x-R)  # arc1 from angle pi going cw through pi/2,0,-pi/2: covers all but (-pi,-pi/2)
        d1=abs(np.hypot(x-R,z-ZTOP)-R) if not(-np.pi<a<-np.pi/2) else min(np.hypot(x-0,z-ZTOP),np.hypot(x-R,z-(ZTOP-R)))
        b=np.arctan2(z-ZTUBE,x-R) # arc2 from angle pi/2 to pi
        d2=abs(np.hypot(x-R,z-ZTUBE)-R) if (np.pi/2<=b<=np.pi) else min(np.hypot(x-R,z-(ZTOP-R)),np.hypot(x,z-ZTUBE))
        out.append(min(d1,d2))
    return np.array(out)
def fit(n,p,arclen=False):
    t=np.linspace(0,4,n)
    if arclen:
        s=np.linspace(0,2*np.pi,n) # arc length angle total 360deg
        pts=[]
        for a in s:
            if a<=1.5*np.pi: th=np.pi-a; pts.append((R+R*np.cos(th),ZTOP+R*np.sin(th)))
            else: th=np.pi/2+(a-1.5*np.pi); pts.append((R+R*np.cos(th),ZTUBE+R*np.sin(th)))
        pts=np.array(pts)
    else: pts=P(t)
    u=np.linspace(0,1,n)
    k=np.r_[[0.]*(p+1),[u[j:j+p].mean() for j in range(1,n-p)],[1.]*(p+1)]
    c=np.linalg.solve(basis(k,p,u),pts)
    uu=np.linspace(0,1,8001); q=basis(k,p,uu)@c
    h=1e-7; d0=(basis(k,p,np.array([h]))@c-c[0])[0]/h
    return dist(q).max()*1e3, np.degrees(np.arctan2(d0[0],d0[1]))
for n,p in [(9,2),(13,2),(13,3),(17,3),(33,3),(65,3)]:
    print(n,p,"param: stray %.2f mm lean %.3f deg"%fit(n,p), "| arclen: stray %.2f mm lean %.3f"%fit(n,p,True))
