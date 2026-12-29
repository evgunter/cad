import sys; sys.path.insert(0,'/root/.local/share/cad-work/review-12174-scratch')
from meet import *
random.seed(3); n=one=both=0
while n<30000:
    h=random.uniform(0,6.283);t=random.uniform(.3,2.84)
    k=[random.choice([1,-1])*10**random.uniform(-1,1.5) for _ in 'ab']
    d=random.choice([1,-1])*10**random.uniform(-2.5,0)
    # a shell: each wall in by |d|, seen with the loop's own normals
    a=((math.cos(h),math.sin(h)),k[0],d); b=((math.cos(h+t),math.sin(h+t)),k[1],d)
    if min(1+k[0]*d,1+k[1]*d)<.05: continue
    x=ref((0.,0.),a,b)
    if x is None: continue
    n+=1; r,c,s=meet((0.,0.),a,b); r2,c2,s=meet((0.,0.),b,a)
    if c<1e-9 or c2<1e-9: one+=1
    if c<1e-9 and c2<1e-9: both+=1
    elif max(c,c2)>1e-6:
        assert err(r if c>c2 else r2,x,(0.,0.))<1e-9*(1+abs(float(x[0]))+abs(float(x[1])))/1,(c,c2)
print("shell corners of two circles",n,"refused in one naming order",one,"in both",both)
