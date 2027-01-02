"""A cap whose section stands `off` along the axis from its spheroid, inside
the band: the area inside the feet of its boundary, and the flux closed to
the boundary itself, against the enclosures read.  usage: off_band.py faces read off"""
import sys
from judge import *
off=mpf(float(sys.argv[3]))
mp.dps=40
for f in faces:
    at=lambda n:n[0]; a,p=f.a[0],f.p[0]; k=p/a
    lean,about,d=[x[0] for x in f.loops[0][0][:3]]
    n=(sin(lean),mpf(0),cos(lean)); u=(mpf(0),mpf(1),mpf(0)); v=cross(n,u); r=sqrt(1-d*d)
    def foot(t):
        x=add(mul(n,d),mul(u,r*cos(t)),mul(v,r*sin(t))); X=(a*x[0],a*x[1],p*x[2]+off)
        l=mpf(0)   # X = Y + l*(Y1/a^2, Y2/a^2, Y3/p^2)
        for _ in range(30):
            Y=(X[0]/(1+l/a**2),X[1]/(1+l/a**2),X[2]/(1+l/p**2))
            g=(Y[0]**2+Y[1]**2)/a**2+Y[2]**2/p**2-1
            dg=-2*((Y[0]**2+Y[1]**2)/a**4/(1+l/a**2)+Y[2]**2/p**4/(1+l/p**2)); l-=g/dg
        return (Y[0]/a,Y[1]/a,Y[2]/p)
    def w(t):
        y=foot(t); e=mpf(10)**-13; A,B=foot(t+e),foot(t-e); dy=tuple((i-j)/(2*e) for i,j in zip(A,B))
        return -W(k,y[2])*(y[0]*dy[1]-y[1]*dy[0])/(y[0]**2+y[1]**2)
    N=400; area=a*a*sum(w(2*pi*i/N) for i in range(N))*2*pi/N
    on=measure(f,mpf(0))[0]
    r=reads[f.name]
    print(f.name,'area to the feet',mp.nstr(area,18),'moved by',mp.nstr(area-on,4))
    for key in('cert','div','d64'):
        if 'ERR' in r[key]: print('  ',key,r[key]); continue
        z=[mpf(float(x)) for x in r[key].split()]
        if key=='d64': print('   d64',mp.nstr(z[0],18)); continue
        print('  ',key,mp.nstr(z[0],18),mp.nstr(z[1],18),'holds' if z[0]<=area<=z[1] else 'DOES NOT HOLD, by %s'%mp.nstr(max(z[0]-area,area-z[1]),4))
