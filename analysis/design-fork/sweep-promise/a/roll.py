import numpy as np, sys
sys.path.insert(0, __file__.rsplit('/',1)[0])
from stray import rmf,cubic,coil,start
def end(path,n):
    V=np.linspace(0,1,n); C,T=path(V); r=rmf(C,T,V,start(path))[-1]; return r,np.cross(T[-1],r)
for name,path,ns,rho in [('twisted cubic',cubic,(6,9,17,33,65),.354),('coil 6 turns',coil,(49,97,193,385),.0354)]:
    r,b=end(path,200001)
    for n in ns:
        q,_=end(path,n); a=np.arctan2(q@b,q@r); print(f'{name} stations {n}: roll at the end off parallel transport by {np.degrees(a):+.4g} deg = {abs(a)*rho*1e3:.3g} mm at the section corner')
