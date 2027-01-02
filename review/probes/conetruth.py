import math,sys
from mpmath import mp,mpf,sin,cos,tan,sqrt,pi,diff
mp.dps=40
def area(al0,steep,a,up):
    al0,steep=[mpf(float(x)) for x in (al0,steep)]
    s,c=sin(al0),cos(al0); slope=steep*c/s; radius=s*(1-steep); flat=1-steep**2; al,ac=radius/flat,radius/sqrt(flat); cen=steep*al; h=c+slope*(cen-s)+up
    N=800; A=mpf(0)
    for i in range(N):
        t=2*pi*i/N; x=cen+al*cos(t); y=ac*sin(t); z=h+slope*al*cos(t); xt=-al*sin(t); yt=ac*cos(t); r=sqrt(x*x+y*y); v=r*sin(a)+z*cos(a); A+=v*v*(x*yt-y*xt)/r**2
    v0=s/2*sin(a)+c/2*cos(a)
    return (A*2*pi/N-v0**2*2*pi)*sin(a)/2
import struct
h=lambda s: struct.unpack('>d',bytes.fromhex(s))[0]
tr={}
for l in open(sys.argv[1]):
    p=l.split()
    if p[4]!='ok': print(l.strip()); continue
    al,st,by=float(p[1]),float(p[2]),int(p[3]); e=mpf(10)**-15; A0=mpf(al)
    if by==0: t=(area(al,st,A0+e,0)-area(al,st,A0-e,0))/(2*e)
    elif by==1: t=(area(al,st,A0,e)-area(al,st,A0,-e))/(2*e)
    else: t=mpf(0)
    lo,hi=h(p[7]),h(p[8]); print(al,st,['angle','raised','none'][by],mp.nstr(t,12),lo,hi,'MISS by %s'%mp.nstr(max(lo-t,t-hi),3) if not lo<=t<=hi else 'holds')
