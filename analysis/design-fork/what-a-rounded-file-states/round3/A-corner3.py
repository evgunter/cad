import sys; sys.path.insert(0,'lib')
import numpy as np
from scipy.optimize import linprog
from scipy.spatial import Delaunay
rng=np.random.default_rng(3); u=1.0  # eps_in = 1
def least(N,m):
    # planes n_i.x = 0 (corner at 0); print p with n_i.p = m_i. least shift t: |N^-1 t - p|<=u
    Ni=np.linalg.inv(N); p=Ni@m; d=np.linalg.norm(p)
    if d<=u: return d,0
    lo,hi=0,1e12; A=Ni.T@Ni; b=Ni.T@p   # min |t|^2+lam|Ni t-p|^2
    for _ in range(200):
        l=(lo*hi)**.5 if lo>0 else hi*1e-3 if hi>1e-9 else 0
        t=np.linalg.solve(np.eye(3)+l*A,l*b)
        if np.linalg.norm(Ni@t-p)>u: lo=l
        else: hi=l
        if lo==0 and hi<1e-9: break
    return d,np.abs(t).max()
print('one corner of three planes, two at angle th; print error per coordinate uniform +-delta, surfaces off by +-delta too (eps_in=1)')
for how in (1.0,.3,.05):
    for th in (.24,.12,.05,.02):
        R=[]
        for _ in range(2000):
            n1=np.array([0,0,1.]);n2=np.array([0,np.sin(th),np.cos(th)])
            a=rng.uniform(0,2*np.pi); n3=np.array([np.cos(a)*.9,np.sin(a)*.9,np.sqrt(.19)])
            if abs(np.linalg.det([n1,n2,n3]))<.5*th: continue
            m=how*rng.uniform(-1,1,3); R.append(least(np.array([n1,n2,n3]),m))
        R=np.array(R); act=R[:,0]>u
        print('misses up to %.2f th %.2f: active %3.0f%%  corner off print max %.0f  largest surface shift when active: median %.2f max %.2f'%(how,th,100*act.mean(),R[:,0].max(),np.median(R[act,1]) if act.any() else 0,R[:,1].max()))
def dome(s,n=40):
    # facets tangent to a paraboloid, neighbours at angle about s; 3 facets at each corner
    while True:
        P=rng.uniform(0,7,(n*2,2)); keep=[]
        for q in P:
            if all(np.linalg.norm(q-k)>.75 for k in keep): keep.append(q)
        P=np.array(keep); break
    D=Delaunay(P); k=s
    # plane i: z = g_i.x + c_i
    G=-k*P; C=k*(P**2).sum(1)/2
    T=[]; X=[]
    for t in D.simplices:
        M=np.array([[*G[i],-1] for i in t])
        try: x=np.linalg.solve(M,-C[list(t)])
        except: continue
        if (x[:2]>.5).all() and (x[:2]<6.5).all(): T.append(list(t)); X.append(x)
    return G,C,T,np.array(X)
def feasible(G,C,T,X,Pr,dp,bound=1.0):
    # printed planes: true + dp (3 per plane). unknown plane changes y (3 per plane): corner within u (box) of print, plane moves<=u at its corners. minimise r = bound on both
    nP=len(G); A=[];b=[]
    for t,x,p in zip(T,X,Pr):
        M=np.array([[*G[i],-1] for i in t]); Mi=np.linalg.inv(M)
        J=np.zeros((3,3*nP)); off=np.zeros(3)
        for r,i in enumerate(t):
            row=np.array([x[0],x[1],1.]); J[:,3*i:3*i+3]-=np.outer(Mi[:,r],row); off-=Mi[:,r]*(row@dp[i])
            z=np.zeros(3*nP+1); z[3*i:3*i+3]=row; z[-1]=-1; A.append(z); b.append(0); z=z.copy(); z[:-1]*=-1; A.append(z); b.append(0)
        for c in range(3):
            z=np.append(J[c],-1); A.append(z); b.append((p-x)[c]-off[c]); z=np.append(-J[c],-1); A.append(z); b.append(-(p-x)[c]+off[c])
    c=np.zeros(3*nP+1); c[-1]=1
    return linprog(c,A_ub=np.array(A),b_ub=np.array(b),bounds=[(None,None)]*(3*nP)+[(0,None)],method='highs').fun
print('faceted dome, three facets a corner: least eps (in eps_in) at which every facet move and corner fits; >1 refuses')
for s in (.3,.1,.03):
    for mode in ('rounded 0.5','rounded 1','writer tol 0.1','writer tol 0.3','writer tol 1'):
        R=[]; off=[]
        for _ in range(8):
            G,C,T,X=dome(s); e=float(mode.split()[-1]); dp=np.zeros((len(G),3))
            if mode[0]=='r':
                Pr=X+rng.uniform(-e,e,X.shape)*.577; dp[:,2]=rng.uniform(-e,e,len(G))*.577
            else:  # vertex anywhere within e of its three true planes
                Pr=np.array([x+np.linalg.solve(np.array([[*G[i],-1] for i in t]),rng.uniform(-e,e,3)) for t,x in zip(T,X)])
            R.append(feasible(G,C,T,X,Pr,dp))
        print('s %.2f %-15s needs median %.2f max %.2f'%(s,mode,np.median(R),max(R)))
