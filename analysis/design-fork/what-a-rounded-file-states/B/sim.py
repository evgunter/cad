import numpy as np
rng=np.random.default_rng(1)
def rot():
    q,_=np.linalg.qr(rng.normal(size=(3,3))); return q*np.sign(np.linalg.det(q))
def sig(x,d): 
    return np.array([float(f"%.{d-1}e"%v) for v in np.ravel(x)]).reshape(np.shape(x))
def faces_of(V,tol=1e-9):
    # convex hull faces by brute force
    n=len(V);F={}
    for i in range(n):
        for j in range(i+1,n):
            for k in range(j+1,n):
                c=np.cross(V[j]-V[i],V[k]-V[i]);l=np.linalg.norm(c)
                if l<1e-9: continue
                c/=l;h=(V-V[i])@c
                if (h<tol).all() or (h>-tol).all():
                    F[tuple(np.where(abs(h)<tol)[0])]=c if (h<tol).all() else -c
    return F
def solids():
    s=2**.5
    octa=np.array([[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]],float)*[.9,1.1,1.3]
    cub=np.array([p for a in(-1,1) for b in(-1,1) for p in((a,b,0),(a,0,b),(0,a,b))],float)
    hexp=np.array([[np.cos(t),np.sin(t),0] for t in np.arange(6)*np.pi/3]+[[.1,.05,1.]])
    pr=np.array([[x,y,z] for x in(0,1.) for y in (0,.7) for z in (0,.5)]+[[.3,.35,1.1]])  # box with a pyramid roof
    return dict(octahedron=octa,cuboctahedron=cub,hex_pyramid=hexp,box_pyramid=pr)
def run(V,F,digits,eps):
    R=rot();V=(V@R.T+rng.normal(size=3))
    fs=list(F);N=[R@F[f] for f in fs]
    N=[sig(n,digits) for n in N]; 
    P=[sig(V[f[0]],digits) for f in fs]
    N=[n/np.linalg.norm(n) for n in N]; pv=sig(V,digits)
    nv=len(V)
    off0=max(abs(N[i]@(pv[v]-P[i])) for i,f in enumerate(fs) for v in f)
    # unknown: plane i => signed height shift model h_i(x)= a + b.(x-c) ; vertex x
    c=[pv[list(f)].mean(0) for f in fs]
    nn=[n.copy() for n in N]; d=[N[i]@(P[i]-c[i]) for i in range(len(fs))]; X=pv.copy()
    # minimise sum over incidences of (plane move at the vertex)^2 s.t. n.x=d, by Gauss-Newton/KKT
    nf=len(fs);inc=[(i,v) for i,f in enumerate(fs) for v in f]
    B=[]
    for n in N:
        u=np.cross(n,[1,0,0] if abs(n[0])<.7 else [0,1,0]);u/=np.linalg.norm(u);B.append((u,np.cross(n,u)))
    z=np.zeros(3*nf+3*nv); z[3*nf:]=pv.ravel()
    def planes(z): return [(N[i]+z[3*i]*B[i][0]+z[3*i+1]*B[i][1], d[i]+z[3*i+2]) for i in range(nf)]
    M=np.zeros((len(inc),3*nf))
    for r,(i,v) in enumerate(inc):
        M[r,3*i:3*i+3]=[B[i][0]@(pv[v]-c[i]),B[i][1]@(pv[v]-c[i]),-1]
    res=[]
    for it in range(8):
        pl=planes(z);x=z[3*nf:].reshape(-1,3)
        g=np.array([pl[i][0]@(x[v]-c[i])-pl[i][1] for i,v in inc])
        res.append(abs(g).max())
        J=np.zeros((len(inc),z.size))
        for r,(i,v) in enumerate(inc):
            J[r,3*i:3*i+3]=[B[i][0]@(x[v]-c[i]),B[i][1]@(x[v]-c[i]),-1]; J[r,3*nf+3*v:3*nf+3*v+3]=pl[i][0]
        # min |M(p+dp)|^2 st J dz=-g ; vertices free
        H=np.zeros((z.size,z.size));H[:3*nf,:3*nf]=M.T@M
        K=np.block([[H,J.T],[J,np.zeros((len(inc),)*2)]])
        rhs=np.concatenate([-H@z,-g]); s=np.linalg.lstsq(K,rhs,rcond=1e-11)[0]
        z=z+s[:z.size]
    mv=abs(M@z[:3*nf]).max()
    return off0,res[1:],mv,abs(z[3*nf:].reshape(-1,3)-pv).max()
for name,V in solids().items():
    F=faces_of(V)
    val=np.bincount([v for f in F for v in f],minlength=len(V))
    for dig,eps in((8,1e-6),(7,1e-5)):
        r=[run(V,F,dig,eps) for _ in range(20)]
        print(name,'faces',len(F),'valence',sorted(set(val)),'digits',dig,'print off plane max %.1e'%max(a[0] for a in r),'plane move max %.1e'%max(a[2] for a in r),'vertex move %.1e'%max(a[3] for a in r),'residual after %.1e'%max(a[1][-1] for a in r),'after 1,2 steps %.0e %.0e'%(max(a[1][0] for a in r),max(a[1][1] for a in r)),'eps_in',eps)
# greedy by file order: how often a plane meets >3 already fixed points, over random orders
def greedy(F,nv):
    fs=list(F);rng.shuffle(fs:=list(fs)) if False else None
    o=rng.permutation(len(fs));cnt=np.zeros(nv,int);bad=False
    for k in o:
        fixed=sum(cnt[v]>=3 for v in fs[k])
        if fixed>3: bad=True
        for v in fs[k]: cnt[v]+=1
    return bad
for name,V in solids().items():
    F=faces_of(V); print(name,'greedy (earlier stays) over-determined in %d of 1000 file orders'%sum(greedy(F,len(V)) for _ in range(1000)))
