# planes printed to d digits; corners of >3 planes: least-change joint solve vs "earlier record stays"
import numpy as np, sys
rng=np.random.default_rng(1)
def sig(x,d): return np.array([float(f"%.{d-1}e"%v) for v in np.ravel(x)])
def rot():
    q,_=np.linalg.qr(rng.normal(size=(3,3))); return q*np.sign(np.linalg.det(q))
def wedges(a,b):
    R=rot(); z=np.array([0,0,1.])
    P=lambda ang,h:[np.array([0,0,h]),np.array([2.,0,h]),np.array([2*np.cos(ang),2*np.sin(ang),h])]
    lo0,lo1,up1,up2=P(a,0),P(a,1),P(b,1),P(b,2)
    V=lo0+lo1+[up1[2]]+up2      # 0-2,3-5,6,7-9
    F=[[0,1,2],[0,1,4,3,7,8],[0,2,5,3],[1,2,5,4],[3,6,9,7],[8,4,6,9],[7,8,9],[3,5,6,4]]
    return [R@v for v in V],F
def hull(n):
    X=rng.normal(size=(n,3)); X/=np.linalg.norm(X,axis=1)[:,None]; X=X*rng.uniform(.95,1.05,(n,1))+3
    
    from itertools import combinations
    T=[]
    for a,b,c in combinations(range(n),3):
        m=np.cross(X[b]-X[a],X[c]-X[a]); q=(X-X[a])@m; q=np.delete(q,[a,b,c])
        if (q<0).all() or (q>0).all(): T.append([a,b,c])
    return list(X),T
def plane(V,f):
    p=np.array([V[i] for i in f]); c=p.mean(0); n=np.linalg.svd(p-c)[2][2]; return n,c
def printed(V,F,d):
    out=[]
    for f in F:
        n,c=plane(V,f); o=V[f[0]]
        n=sig(n,d); n/=np.linalg.norm(n); o=sig(o,d); out.append((n,n@o))
    return out
def solve(V,F,pl,it=6):
    # unknown per plane (dn in tangent frame, dd); corner points eliminated by being unknowns of no weight
    nF=len(F); X=[np.array(v) for v in V]; N=[p[0].copy() for p in pl]; D=[p[1] for p in pl]
    around=[[k for k,f in enumerate(F) if i in f] for i in range(len(V))]
    for _ in range(it):
        rows=[(i,k) for i in range(len(V)) for k in around[i]]
        A=np.zeros((len(rows),4*nF+3*len(V)+0)); b=np.zeros(len(rows))
        for r,(i,k) in enumerate(rows):
            A[r,4*k:4*k+3]=X[i]; A[r,4*k+3]=-1; A[r,4*nF+3*i:4*nF+3*i+3]=N[k]; b[r]=D[k]-N[k]@X[i]
        # objective: sum over faces, over its corners, of (plane displacement from the PRINTED plane there)^2
        W=[];w=[]
        for k,f in enumerate(F):
            for i in f:
                row=np.zeros(A.shape[1]); row[4*k:4*k+3]=V[i]; row[4*k+3]=-1
                W.append(row); w.append(-((N[k]-pl[k][0])@V[i]-(D[k]-pl[k][1])))
            row=np.zeros(A.shape[1]); row[4*k:4*k+3]=N[k]; W.append(row); w.append(0)
        W=np.array(W);w=np.array(w);u,s,vt=np.linalg.svd(A,full_matrices=True); r=(s>1e-9*s[0]).sum()
        x0=vt[:r].T@((u[:,:r].T@b)/s[:r]); Z=vt[r:].T
        y=np.linalg.lstsq(W@Z,w-W@x0,rcond=1e-12)[0]; x=x0+Z@y
        for k in range(nF):
            N[k]=N[k]+x[4*k:4*k+3]; D[k]+=x[4*k+3]; l=np.linalg.norm(N[k]); N[k]/=l; D[k]/=l
        for i in range(len(V)): X[i]=X[i]+x[4*nF+3*i:4*nF+3*i+3]
    res=max(abs(N[k]@X[i]-D[k]) for i in range(len(V)) for k in around[i])
    mv=lambda k:max(abs((N[k]-pl[k][0])@V[i]-(D[k]-pl[k][1])) for i in F[k])
    return res,max(map(mv,range(nF))),max(np.linalg.norm(X[i]-V[i]) for i in range(len(V)))
def greedy(V,F,pl):
    # file order: a plane stays unless corners already fixed by three earlier planes hold it
    X={};seen=[];worst=0;around={i:[] for i in range(len(V))};over=0
    for k,f in enumerate(F):
        n,d=pl[k]; fx=[i for i in f if i in X]
        P=[X[i] for i in fx]
        if len(P)==1: d=n@P[0]
        elif len(P)==2:
            t=P[1]-P[0];t/=np.linalg.norm(t);n=n-(n@t)*t;n/=np.linalg.norm(n);d=n@P[0]
        elif len(P)>=3:
            m=np.cross(P[1]-P[0],P[2]-P[0]);m/=np.linalg.norm(m);n=m*np.sign(m@n);d=n@P[0]
            over=max(over,max(abs(n@p-d) for p in P))
        worst=max(worst,max(abs((n-pl[k][0])@V[i]-(d-pl[k][1])) for i in f))
        for i in f:
            around[i].append((n,d))
            if i not in X and len(around[i])==3:
                X[i]=np.linalg.solve(np.array([a[0] for a in around[i]]),np.array([a[1] for a in around[i]]))
    return worst,over
for name,make in [('wedges',lambda:wedges(rng.uniform(.4,1),rng.uniform(1.1,1.8))),('hull12',lambda:hull(12)),('hull30',lambda:hull(30))]:
    for d in (8,7):
        R=[];
        for _ in range(20):
            V,F=make(); o=rng.permutation(len(F)); F=[F[j] for j in o]; pl=printed(V,F,d)
            pr=max(abs(n@V[i]-dd) for (n,dd),f in zip(pl,F) for i in f)
            R.append((pr,)+solve(V,F,pl)+greedy(V,F,pl))
        R=np.array(R); eps_in={8:1e-6,7:1e-5}[d]
        print(name,d,'eps_in',eps_in,'| print off %.1e | joint: residual %.1e plane move max %.1e corner move %.1e | file order: plane move median %.1e max %.1e, left over %.1e'%(R[:,0].max(),R[:,1].max(),R[:,2].max(),R[:,3].max(),np.median(R[:,4]),R[:,4].max(),R[:,5].max()))
