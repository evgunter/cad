import io,contextlib
with contextlib.redirect_stdout(io.StringIO()): exec(open('fit.py').read())
for nm,a in (('tee',(10,6,1.,1,1)),('hole',(10,3,.5,-1,1))):
    for N in (128,256,512,1024):
        H0,*_=net(np.arange(N)*tau/N,*a);ev=pspline(H0,N)
        s=np.tile(np.linspace(0,1,23)[1:-1],N);k=np.repeat(np.arange(N),21)
        G,D=ev(k,s);_,c,n1,n2=net((k+s)*tau/N,*a);P1=G[:,6:9]/G[:,9:]
        out=[]
        for P,Pd,rad,ax in ((G[:,0:3],D[:,0:3],a[0],0),(G[:,3:6],D[:,3:6],a[1],2)):
            m=np.ones(3);m[ax]=0;ns=P*m;ns/=np.linalg.norm(ns,axis=1)[:,None]
            T=Pd/np.linalg.norm(Pd,axis=1)[:,None]
            nb=np.cross(Pd,P1-P);nb/=np.linalg.norm(nb,axis=1)[:,None]
            sn=(np.cross(nb,ns)*T).sum(-1);out.append((sn.min(),sn.max()))
        print(nm,N,['%.1e..%.1e'%o for o in out])
    t=np.linspace(0,tau,4000,endpoint=False);_,c,n1,n2=net(t,*a);rho=a[2]
    h=t[1];d1=(np.roll(c,-1,0)-np.roll(c,1,0))/(2*h);d2=(np.roll(c,-1,0)-2*c+np.roll(c,1,0))/h/h
    sp=(d1**2).sum(-1);T=d1/np.sqrt(sp)[:,None];kv=(d2-(d2*T).sum(-1)[:,None]*T)/sp[:,None]
    m=9
    for w in np.linspace(0,1,21):
        u=(1-w)*n1+w*n2;u/=np.linalg.norm(u,axis=1)[:,None];m=min(m,(1-rho*(kv*u).sum(-1)).min())
    print(nm,'min 1-r k.u over the arc',m,'max r|k|',rho*np.linalg.norm(kv,axis=1).max())
