# How many spans a fit of the moving frame (path point, two frame axes) needs, against distance asked.
# wall(u,v) = C(v) + a(u) R(v) + b(u) B(v), so its error <= |dC| + rho*hypot(|dR|,|dB|).
import numpy as np, sys
sys.path.insert(0, __file__.rsplit('/',1)[0])
from stray import averaged,basis,rmf,cubic,coil,start,elbow
def err(path,rho,n,p,sub):
    m=(n-1)*sub; v=np.linspace(0,1,m+1); fine=max(1,int(np.ceil(20000/m)))
    V=np.linspace(0,1,m*fine+1); C,T=path(V); R=rmf(C,T,V,start(path)); B=np.cross(T,R)
    C,R,B=C[::fine],R[::fine],B[::fine]
    vi=v[::sub]; k=averaged(vi,p); A=basis(k,p,vi); E=basis(k,p,v)
    d=[np.linalg.norm(E@np.linalg.solve(A,X[::sub])-X,axis=1) for X in (C,R,B)]
    return (d[0]+rho*np.hypot(d[1],d[2])).max()
for name,path,rho in [('twisted duct',cubic,.354),('elbow (90 deg)',elbow,.354),('coil, 6 turns',coil,.0354)]:
    for p in (3,5,7):
        row=[]
        for n in (17,33,65,129,257,513,1025):
            e=err(path,rho,n,p,8); row.append(f'{n}:{e:.1e}')
            if e<2e-12: break
        print(f'{name:15s} p={p}  '+'  '.join(row),flush=True)
