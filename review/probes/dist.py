# off_carrier read vs true distance (exact quadrant bisection, mpmath), random flat ellipses
import random
from mpmath import mp, mpf, sqrt, cos, sin, pi
mp.dps=40
def dist(a,b,x,y):
    x,y=abs(x),abs(y)      # a>=b, Eberly
    if y==0:
        k=(a*a-b*b)
        if x<k/a:
            c=a*x/k; return sqrt((x-a*c)**2+(b*b)*(1-c*c))
        return abs(x-a)
    lo=-b*b+b*y; hi=-b*b+sqrt((a*x)**2+(b*y)**2)
    f=lambda t:(a*x/(t+a*a))**2+(b*y/(t+b*b))**2-1
    for _ in range(120):
        m=(lo+hi)/2
        if f(m)>0: lo=m
        else: hi=m
    t=(lo+hi)/2; px,py=a*a*x/(t+a*a),b*b*y/(t+b*b)
    return sqrt((px-x)**2+(py-y)**2)
def read(a,b,x,y):
    n=sqrt((x/a)**2+(y/b)**2); return (n-1)*n/sqrt((x/a**2)**2+(y/b**2)**2)
random.seed(7); eps=mpf('1e-9')
out_lo=mpf(9); acc=(0,); ref=(mpf(9),); consist_ref=0
import time; t0=time.time(); n=0
while time.time()-t0<45:
    n+=1
    a=mpf(1); b=mpf(10)**random.uniform(-7.9,0); t=pi/2*mpf(random.random())**random.choice([1,3,8])
    d=mpf(10)**random.uniform(-10.5,-6); th=2*pi*random.random()
    x,y=a*cos(t)+d*cos(th),b*sin(t)+d*sin(th)
    r,T=read(a,b,x,y),dist(a,b,x,y)
    if r>0: out_lo=min(out_lo,r/T)
    if abs(r)<=eps and T/eps>acc[0]: acc=(T/eps,b,t,d,r>0)
    if abs(r)>10*eps and T/eps<ref[0]: ref=(T/eps,b,t,d,r>0)
f=lambda q:[float(v) if not isinstance(v,bool) else v for v in q]
print(n,"outside read/true least",float(out_lo),"\naccepted (|read|<=eps): greatest true/eps",f(acc),"\nrefused (|read|>10eps): least true/eps",f(ref))
