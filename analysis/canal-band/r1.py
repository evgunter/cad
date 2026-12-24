import io,contextlib
with contextlib.redirect_stdout(io.StringIO()): exec(open('fit.py').read())
def fold(c,n1,n2,rho):
    d1=(np.roll(c,-1,0)-np.roll(c,1,0));d2=(np.roll(c,-1,0)-2*c+np.roll(c,1,0))*4
    sp=(d1**2).sum(-1);T=d1/np.sqrt(sp)[:,None];kv=(d2-(d2*T).sum(-1)[:,None]*T)/sp[:,None]
    m=9
    for w in np.linspace(0,1,41):
        u=(1-w)*n1+w*n2;u/=np.linalg.norm(u,axis=1)[:,None];m=min(m,(1-rho*(kv*u).sum(-1)).min())
    return m,np.linalg.norm(kv,axis=1).max()
t=np.linspace(0,tau,40000,endpoint=False)
def at(R,r,rho,sa,sb):
    _,c,n1,n2=net(t,R,r,rho,sa,sb);m,k=fold(c,n1,n2,rho)
    return m,k,np.linalg.norm(n1-n2,axis=1).min()*rho,np.degrees(np.arccos(np.clip((n1*n2).sum(-1),-1,1))).max()
print('cross-hole R10 r3: rho, min(1-rho k.u), x rho, max|k|, min chord, max arc angle')
for rho in (.5,1,2,2.5,2.8,3,3.1,3.2,3.3,3.4,3.45,3.49):
    m,k,ch,a=at(10,3,rho,-1,1);print(' %.2f %8.3f %8.3f k=%.3f chord=%.3f ang=%.1f'%(rho,m,m*rho,k,ch,a))
lo,hi=.5,3.49
for _ in range(40):
    mi=(lo+hi)/2
    if at(10,3,mi,-1,1)[0]>0: lo=mi
    else: hi=mi
print(' fold margin zero at rho=',lo)
# beyond the node: r=4, spine loops about the SHAFT axis x
for r in (3.6,3.8,4.,4.5,5.):
    A=10-r;B=3+r
    c=np.stack([np.sqrt(B*B-(A*np.cos(t))**2),A*np.cos(t),A*np.sin(t)],-1)
    pb=c*np.array([3/B,3/B,1]);pa=c*np.array([1,10/A,10/A]);n1=(pa-c)/r;n2=(pb-c)/r
    m,k=fold(c,n1,n2,r)
    print(' r=%.1f past node: fold %.3f chord>=%.2f z range %.1f..%.1f start centre'%(r,m,np.linalg.norm(pa-pb,axis=1).min(),c[:,2].min(),c[:,2].max()))
# tee monotonic
print('tee',[(rho,round(at(10,6,rho,1,1)[0],3)) for rho in (.5,1,3,6,10,20)])
# centre recovered from fitted rows, tee N=128
for nm,a in (('tee',(10,6,1.,1,1)),('hole',(10,3,.5,-1,1))):
    N=128;H0,*_=net(np.arange(N)*tau/N,*a);ev=pspline(H0,N)
    s=np.tile(np.linspace(0,1,23)[1:-1],N);k=np.repeat(np.arange(N),21);G,D=ev(k,s)
    P0,P2,Q,w=G[:,0:3],G[:,3:6],G[:,6:9],G[:,9:]
    c=((P0+P2)/2-w*Q)/(1-w*w)
    A=a[0]+a[3]*a[2];B=a[1]+a[4]*a[2]
    dA=np.hypot(c[:,1],c[:,2])-A;dB=np.hypot(c[:,0],c[:,1])-B
    e=0
    for v in np.linspace(0,1,17):
        F=((1-v)**2*P0+2*v*(1-v)*Q+v*v*P2)/((1-v)**2+v*v+2*v*(1-v)*w);e=max(e,np.abs(np.linalg.norm(F-c,axis=1)-a[2]).max())
    fA=c*[1,a[0]/A,a[0]/A];nA=c*[0,1,1];nA/=np.linalg.norm(nA,axis=1)[:,None];nB=c*[1,1,0];nB/=np.linalg.norm(nB,axis=1)[:,None]
    lat=max(np.linalg.norm(np.cross(P0-c,nA),axis=1).max(),np.linalg.norm(np.cross(P2-c,nB),axis=1).max())
    print(nm,'centre from rows: off offsets %.1e mm; |F-c|-r %.1e; lateral slip of the end rows %.1e; slip allowed by distance alone ~%.1e'%(max(abs(dA).max(),abs(dB).max()),e,lat,np.sqrt(2*1e-6*a[2])))
