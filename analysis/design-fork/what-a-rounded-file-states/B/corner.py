# three surfaces at small angles: a print within u of each; how far is the corner, and does the uniqueness test accept it
import numpy as np
rng=np.random.default_rng(2); u=1e-7
def surf(n,kappa):   # sphere (or plane) through 0 with normal n, curvature kappa, signed distance and gradient
    if kappa==0: return (lambda x:n@x),(lambda x:n)
    c=-n/kappa
    return (lambda x:np.linalg.norm(x-c)*np.sign(kappa)-1/kappa),(lambda x:(x-c)/np.linalg.norm(x-c)*np.sign(kappa))
def unit(v): return v/np.linalg.norm(v)
for ang in (.3,.24,.12,.05,.02,.005,.001):
    for k in (0,10.,200.):
        rat=[];ok=0;seg=0;past=0;N=300
        for _ in range(N):
            n1=unit(rng.normal(size=3)); t=unit(np.cross(n1,rng.normal(size=3)))
            n2=unit(n1*np.cos(ang)+t*np.sin(ang))
            n3=unit(np.cross(n1,t)+rng.uniform(-1,1)*n1+rng.uniform(-1,1)*t)
            S=[surf(n1,0),surf(n2,k),surf(n3,0)]
            J0=np.array([n1,n2,n3])
            # print: a point with signed distances uniform in [-u,u]
            x=np.linalg.solve(J0,rng.uniform(-u,u,3))
            f=np.array([s[0](x) for s in S])
            if abs(f).max()>u: continue
            r=np.linalg.norm(x); rat.append(r/u)
            smin=np.linalg.svd(J0)[1][-1]
            # ball about the print: J varies by <= kappa*rho; injective if smin>kappa*rho ; reach's piece inside ball if 2*sqrt3*u/(smin-k rho)<rho
            rho=4*3**.5*u/smin; s=smin-k*rho*2
            good = s>0 and 2*3**.5*u/s<rho
            ok+=good; past+= r>10*u
            seg+= max(abs(S[i][0](x*q)) for i in range(3) for q in np.linspace(0,1,33))<=u*(1+1e-6)
        n=len(rat);print('angle %.3f curvature %5.0f: corner off print median %.1f max %.0f u; past 10u %d/%d; proved one corner %d/%d; segment stays within u of all %d/%d'%(ang,k,np.median(rat),max(rat),past,n,ok,n,seg,n))
