import numpy as np
tau=2*np.pi
def geo(th,R,r,rho,sa,sb,dz=0.):
    # large cyl axis x radius R ; small axis z radius r. ball centre at R+sa*rho, r+sb*rho
    A=R+sa*rho;B=r+sb*rho
    c=np.stack([B*np.cos(th),B*np.sin(th),np.sqrt(A*A-(B*np.sin(th))**2)],-1)
    pb=c*np.array([r/B,r/B,1]); pa=c*np.array([1,R/A,R/A])
    return c,pa,pb
def net(th,*a):
    rho=a[2]; c,pa,pb=geo(th,*a)
    n1=(pa-c)/rho;n2=(pb-c)/rho; q=(n1*n2).sum(-1)
    w=np.sqrt((1+q)/2); P1=c+rho*(n1+n2)/(1+q)[:,None]
    return np.concatenate([pa,pb,w[:,None]*P1,w[:,None]],-1),c,n1,n2
def pspline(y,N):
    # periodic cubic interpolant (uniform) -> hermite slopes
    h=tau/N; M=4*np.eye(N)+np.roll(np.eye(N),1,0)+np.roll(np.eye(N),-1,0)
    m=np.linalg.solve(M,3*(np.roll(y,-1,0)-np.roll(y,1,0))/h)
    def ev(k,s):
        k2=(k+1)%N;s=s[:,None]
        a,b,ma,mb=y[k],y[k2],m[k]*h,m[k2]*h
        f=(2*s**3-3*s**2+1)*a+(s**3-2*s**2+s)*ma+(3*s**2-2*s**3)*b+(s**3-s**2)*mb
        d=((6*s**2-6*s)*(a-b)+(3*s**2-4*s+1)*ma+(3*s**2-2*s)*mb)/h
        return f,d
    return ev
def run(name,R,r,rho,sa,sb):
    a=(R,r,rho,sa,sb)
    t=np.linspace(0,tau,4000,endpoint=False);H,c,n1,n2=net(t,*a)
    ang=np.degrees(np.arccos((n1*n2).sum(-1)));print(name,'arc angle deg',ang.min(),ang.max())
    for N in (32,64,128,256,512):
        H0,_,_,_=net(np.arange(N)*tau/N,*a);ev=pspline(H0,N)
        s=np.linspace(0,1,23)[1:-1];k=np.repeat(np.arange(N),21);s=np.tile(s,N)
        th=(k+s)*tau/N;G,D=ev(k,s);_,c,n1,n2=net(th,*a)
        e=0;
        for v in np.linspace(0,1,9):
            w=G[:,9:];X=(1-v)**2*G[:,0:3]+2*v*(1-v)*G[:,6:9]+v*v*G[:,3:6];W=(1-v)**2+v*v+2*v*(1-v)*w
            F=X/W; e=max(e,np.abs(np.linalg.norm(F-c,axis=1)-rho).max())
        def tilt(P,Pd,P1,n):
            nn=np.cross(Pd,P1-P);nn/=np.linalg.norm(nn,axis=1)[:,None]
            return np.linalg.norm(np.cross(nn,n),axis=1).max()
        P1=G[:,6:9]/G[:,9:]
        t1=tilt(G[:,0:3],D[:,0:3],P1,n1);t2=tilt(G[:,3:6],D[:,3:6],P1,n2)
        ga=np.abs(np.hypot(G[:,1],G[:,2])-R).max();gb=np.abs(np.hypot(G[:,3],G[:,4])-r).max()
        print(f' N={N:4d} band err {e:.2e} mm  trim-off-support {max(ga,gb):.1e}  normal tilt {max(t1,t2):.1e} rad -> lateral {max(t1,t2)*rho:.1e} mm')
run('tee fillet 1mm',10,6,1.,+1,+1)
run('cross-hole convex rim fillet .5',10,3,.5,-1,+1)
# chamfer: feet at distance d in the plane normal to the edge
R,r,d=10.,3.,.5
t=np.linspace(0,tau,2000,endpoint=False)
def edge(t): return np.stack([r*np.cos(t),r*np.sin(t),np.sqrt(R*R-(r*np.sin(t))**2)],-1)
e=edge(t);T=np.gradient(e,t[1],axis=0,edge_order=2);T[0]=(edge(t[1:2])-edge(-t[1:2]))[0];T[-1]=(edge(t[:1])-edge(t[-2:-1]))[0];T/=np.linalg.norm(T,axis=1)[:,None]
na=e*[0,1,1]/R;nb=e*[1,1,0]/r
def foot(n,other,impl,grad,s):
    b=np.cross(T,n);b*=np.sign((b*other).sum(-1))[:,None]*s
    p=e+d*b
    for _ in range(30):
        f=np.stack([impl(p),((p-e)*T).sum(-1),((p-e)**2).sum(-1)-d*d],-1)
        J=np.stack([grad(p),T,2*(p-e)],1);p=p-np.linalg.solve(J,f[...,None])[...,0]
    return p,b
pa,ba=foot(na,nb,lambda p:p[:,1]**2+p[:,2]**2-R*R,lambda p:2*p*[0,1,1],+1)  # away from hole
pb,bb=foot(nb,na,lambda p:p[:,0]**2+p[:,1]**2-r*r,lambda p:2*p*[1,1,0],-1)  # into the shaft
def geod(p,rad,ax):
    i,j=[k for k in range(3) if k!=ax]
    def unr(q): return q[:,ax],np.arctan2(q[:,i],q[:,j])
    x0,a0=unr(e);x1,a1=unr(p);da=(a1-a0+np.pi)%tau-np.pi
    return np.hypot(x1-x0,rad*da)
print('chamfer .5: geodesic(edge pt->foot)-chord shaft',(geod(pa,R,0)-d).max(),'hole',(geod(pb,r,2)-d).max())
wd=np.linalg.norm(pa-pb,axis=1);print('chamfer face width',wd.min(),wd.max())
