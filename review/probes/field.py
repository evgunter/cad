# M = f N, the field of the area inside the feet, near a spheroid (1,1,k): its gradient against 2c, its rate in k against 2/w+2c, c|B'| against its stand-in
import random, math
from mpmath import mp, mpf, sqrt, findroot, matrix, svd_r
mp.dps=30; R=random.Random(5)
def M(x,k):
    t=mpf(0); r2=x[0]**2+x[1]**2; K=k*k
    for _ in range(40):
        g=r2/(1+t)**2+x[2]**2*K/(K+t)**2-1; gt=-2*(r2/(1+t)**3+x[2]**2*K/(K+t)**3); d=g/gt; t-=d
        if abs(d)<1e-28: break
    y=[x[0]/(1+t),x[1]/(1+t),x[2]*K/(K+t)]; n=[y[0],y[1],y[2]/K]; l=sqrt(sum(a*a for a in n)); n=[a/l for a in n]
    h=sum((a-b)*c for a,b,c in zip(x,y,n)); s=y[2]/k; w=sqrt(K*(1-s*s)+s*s); k1=k/w**3; k2=k/w
    f=1/((1+h*k1)*(1+h*k2)); return [f*a for a in n],k1,k2,w
worst=[0,0,0]
for i in range(600):
    k=mpf(10)**R.uniform(-4,4); s=mpf(R.choice([R.uniform(0,1),10**R.uniform(-5,0),1-10**R.uniform(-8,0), min(1,float(k))*R.uniform(0,3)])); 
    if not 0<=s<1: continue
    c=sqrt(1-s*s); _,k1,k2,w=M([c,mpf(0),k*s],k); cu=max(k1,k2); 
    x=[c,mpf(0),k*s]; n=[c*k/w,mpf(0),s/w]; sg=R.choice([0,1,-1]); off=mpf(.05)/cu
    def near(off):
        d=3*abs(off)*max(k,1)/min(k,1) if k<1 else 3*abs(off)*k
        at=max(s-d,0) if k<1 else min(1,s+d); ww=sqrt(k*k*(1-at*at)+at*at); return max(k/ww**3,k/ww),ww
    while off*near(off)[0]>mpf(1)/17: off/=1.3
    cu,ww=near(off); w=min(w,ww); share=off*cu; off*=sg; share*=abs(sg)
    x=[a+off*b for a,b in zip(x,n)]; h=mpf(10)**-12/cu
    J=matrix(3,3)
    for j in range(3):
        p=list(x);q=list(x);p[j]+=h;q[j]-=h; a=M(p,k)[0];b=M(q,k)[0]
        for l in range(3): J[l,j]=(a[l]-b[l])/(2*h)
    top=max(svd_r(J,compute_uv=False)); hk=k*mpf(10)**-12*min(1,k); a=M(x,k+hk)[0]; b=M(x,k-hk)[0]; dk=sqrt(sum((p-q)**2 for p,q in zip(a,b)))/(2*hk)
    if top/(2*cu)*(1-16*share)>1 or dk/(2/w+2*cu)*(1-16*share)>1: print("k",mp.nstr(k,4),"s",mp.nstr(s,6),"1-s",mp.nstr(1-s,3),"off*c",mp.nstr(off*cu,3),"w",mp.nstr(w,4),"ratios",mp.nstr(top/(2*cu),4),mp.nstr(dk/(2/w+2*cu),4))
    worst[0]=max(worst[0],top/(2*cu)*(1-16*share)); worst[1]=max(worst[1],dk/(2/w+2*cu)*(1-16*share))
    u=min(w,1); worst[2]=max(worst[2], cu*sqrt(1-c*c+k*k*c*c if k>1 else 1)/(k/u**3*1.5))
print([mp.nstr(z,5) for z in worst])
