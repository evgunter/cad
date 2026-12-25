"""orac.py : exact volume of a prism over a polygon with tori about y joined or cut, by mpmath"""
from mpmath import mp, mpf, sqrt, atan2, asin, cos, sin, pi, quad, fabs
mp.dps=30
def discpoly(c,rho,P):
    """area of the disc (c, rho) meet the polygon P (counter-clockwise in the plane's order), signed"""
    A=mpf(0); n=len(P); r2=rho*rho
    def seg(a,b):   # both relative to the centre
        cr=a[0]*b[1]-a[1]*b[0]; da=a[0]**2+a[1]**2; db=b[0]**2+b[1]**2
        ang=lambda p,q: atan2(p[0]*q[1]-p[1]*q[0],p[0]*q[0]+p[1]*q[1])
        d=(b[0]-a[0],b[1]-a[1]); L=d[0]**2+d[1]**2; B=(a[0]*d[0]+a[1]*d[1])/L; D=B*B-(da-r2)/L
        if D<=0: return r2/2*ang(a,b)
        s=sqrt(D); t0,t1=-B-s,-B+s
        if t1<=0 or t0>=1: return r2/2*ang(a,b)
        u,v=max(t0,mpf(0)),min(t1,mpf(1)); p=(a[0]+d[0]*u,a[1]+d[1]*u); q=(a[0]+d[0]*v,a[1]+d[1]*v)
        S=(p[0]*q[1]-p[1]*q[0])/2
        if u>0: S+=r2/2*ang(a,p)
        if v<1: S+=r2/2*ang(q,b)
        return S
    for i in range(n):
        a=(P[i][0]-c[0],P[i][1]-c[1]); b=(P[(i+1)%n][0]-c[0],P[(i+1)%n][1]-c[1]); A+=seg(a,b)
    return A
def inside(R,r,c,P):
    """volume of the torus meet the infinite prism"""
    n=len(P); D=[]
    for i in range(n):
        a=(P[i][0]-c[0],P[i][1]-c[1]); b=(P[(i+1)%n][0]-c[0],P[(i+1)%n][1]-c[1]); D.append(sqrt(a[0]**2+a[1]**2))
        d=(b[0]-a[0],b[1]-a[1]); L=sqrt(d[0]**2+d[1]**2); D.append(fabs(a[0]*d[1]-a[1]*d[0])/L)
    br={mpf(0),pi/2}
    for q in D:
        k=fabs(q-R)/r
        if 0<k<1: br.add(mp.acos(k))
    br=sorted(br); f=lambda p:(discpoly(c,R+r*cos(p),P)-discpoly(c,R-r*cos(p),P))*r*cos(p)
    return 2*quad(f,br)
def exact(line):
    f=[x.strip() for x in line.split(';')]; W=mpf(float(f[2])); P=[tuple(mpf(float(v)) for v in p.split(',')) for p in f[3].split()]
    A=sum(P[i][0]*P[(i+1)%len(P)][1]-P[i][1]*P[(i+1)%len(P)][0] for i in range(len(P)))/2; s=1 if A>0 else -1; V=fabs(A)*W
    # the kernel builds from the doubles nearest to the text
    for t in f[4].split():
        R,r,x,z=(mpf(float(v)) for v in t.split(',')); I=s*inside(R,r,(x,z),P)
        V+= 2*pi*pi*R*r*r-I if f[1]=='U' else -I
    return V
if __name__=='__main__':
    L="x; U; 12; -900.3,-6 0.3,-6 0.3,6 -900.3,6; 2,0.5,0,0 2,0.5,-0.7,5 2,0.5,-895,5.7; 0"
    print(exact(L), 129_701.075_470_365_51)
