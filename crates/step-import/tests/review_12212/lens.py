import re,numpy as np
t=open('/root/.local/share/cad-work/review-12212/crates/step-import/tests/fixtures/crossed_legs/near.step').read()
P=np.array([[float(x) for x in re.search(r"^#%d = CARTESIAN_POINT\('', \((.*?)\)\)"%k,t,re.M)[1].split(',')] for k in range(1,22)]).reshape(3,7,3)
print(re.search(r'RATIONAL_B_SPLINE_SURFACE\((.*?)\) REP',t)[1])
K=[0]*3+[0.2339704033289938,0.40598026888599587,0.5940197311140041,0.7660295966710062]+[1.]*3
def B(i,p,x):
    if p==0: return ((x>=K[i])&(x<K[i+1])).astype(float)
    a=0 if K[i+p]==K[i] else (x-K[i])/(K[i+p]-K[i])*B(i,p-1,x)
    b=0 if K[i+p+1]==K[i+1] else (K[i+p+1]-x)/(K[i+p+1]-K[i+1])*B(i+1,p-1,x)
    return a+b
for n in (2000,8000):
    v=np.linspace(0,.5,4*n+1); N=np.array([B(i,2,v) for i in range(7)])
    g,w=np.polynomial.legendre.leggauss(400); tot=0
    for u,wu in zip(.5*(g+1),.5*w):
        W=.9716088328075709; f=lambda u:(.5*(1-u)**2-.5*u*u)/((1-u)**2+W*2*u*(1-u)+u*u); dy=(f(u-1e-6)-f(u+1e-6))/2e-6; b=np.array([(1-u)**2,W*2*u*(1-u),u*u]); b/=b.sum(); C=np.einsum('i,ijk->jk',b,P)
        x=N.T@C[:,0]; z=N.T@C[:,2]; y=N.T@C[:,1]
        m=np.minimum(x,0); dz=np.diff(z); tot+=wu*dy*np.sum(-(m[1:]+m[:-1])*dz)
    print(n,tot)
