from math import *
r=9758.568542621657; C=(0,r); cu=-2.9454089059933226
a,b=3760.193275664195,83.14154649749722; E=(-3656.404008937317,787.2315313476677); f=-0.20959609644054258
def cir(t): return (C[0]+r*cos(t+cu),C[1]+r*sin(t+cu))
def ell(t): 
    x,y=a*cos(t),b*sin(t); return (E[0]+x*cos(f)-y*sin(f),E[1]+x*sin(f)+y*cos(f))
def dc(p): return hypot(p[0]-C[0],p[1]-C[1])-r   # + outside circle
def de(p): # signed distance to the ellipse, + outside
    dx,dy=p[0]-E[0],p[1]-E[1]; X=abs(dx*cos(f)+dy*sin(f)); Y=abs(-dx*sin(f)+dy*cos(f))
    R=(a/b)**2; z0,z1=X/a,Y/b; lo,hi=z1-1,hypot(R*z0,z1)-1
    for _ in range(200):
        s=(lo+hi)/2
        if (R*z0/(s+R))**2+(z1/(s+1))**2>1: lo=s
        else: hi=s
    d=hypot(X*s/(s+R),Y*s/(s+1)); return d if s>0 else -d
x0,y0=1.3752071049214245,-0.0879145094763721
print('point gap',dist(cir(x0),ell(y0)),'x off ellipse',de(cir(x0)),'y off circle',dc(ell(y0)))
for nm,fn,off,t0,L in(('circle',cir,de,x0,r),('ellipse',ell,dc,y0,None)):
    for way in(1,-1):
        prev=0;t=0;hist=[]
        step=1e-6
        st=None
        while t<2*pi:
            t+=step; step=min(step*1.003,2e-4); d=off(fn(t0+way*t)); s=0 if abs(d)<1 else 1 if abs(d)<10 else 2 if abs(d)<20 else 3
            s=(s,d>0)
            if s!=st: hist.append((round(t,6),['<e0','<e','<2e','clear'][s[0]],round(d,2))); st=s
        print(nm,'ahead' if way>0 else 'behind',hist[:14])
print('x end',de(cir(x0+5.82254745091887)),'y end',dc(ell(y0+1.8483390660159407)),'max inside',min(dc(ell(y0+1.8483390660159407*i/2000)) for i in range(2001)))
