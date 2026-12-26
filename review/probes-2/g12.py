"how far corners DRAWN exactly tangent at a vertex on both are stored off a touch, in half-units of (radii + |v|): the judge allows 18"
from g6 import *
R=random.Random(1)
for origin in (0,1,10):
    w=[]
    for i in range(6000):
        f=0 if origin==0 else R.uniform(-1,1)*origin; g=0 if origin==0 else R.uniform(-1,1)*origin
        r=lu(R,.05,50); h=R.uniform(0,6.28); c=(f,g); v=(f+r*math.cos(h),g+r*math.sin(h)); u=(-math.sin(h),math.cos(h)); L=.3*r
        A=arc((f+r*math.cos(h-1),g+r*math.sin(h-1)),v,c,r,1.)
        if R.random()<.5: B=line(v,(v[0]-L*u[0],v[1]-L*u[1])); q=0
        else:
            q=r*lu(R,.3,30); s=R.choice([1,-1]); d=(v[0]-s*q*(-u[1]),v[1]+s*q*(-u[0])); B=arc(v,(0.,0.),d,q,s*min(L/q,1))
        w.append(float(gap(A,B)[0])/2.**-53/(r+q+math.hypot(*v)))
    w.sort(); print('centre within',origin,'max %.3g'%w[-1],'99%% %.3g'%w[int(.99*len(w))],'median %.3g'%w[len(w)//2])
