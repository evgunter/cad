# Independent of the code: unit sphere, circle of angular radius r about axis a=(0,0,1).
# Pole p at polar angle al from a, azimuth 0 (foot direction = +x). d = r - al (geodesic, signed).
# Arc: the circle minus a gap holding the foot, ends at azimuths +f1 and -f2 (f1,f2 in (0,pi)).
# m = chord on the circle from foot to nearer end = 2 sin(r) sin(min(f1,f2)/2).
# Image sweep: stereographic projection from p; total turning of the image of the arc.
import math as mp, random, math
mp.mpf=float
def sweep(r,al,f1,f2,n=4000):
    p=(mp.sin(al),0,mp.cos(al))
    # orthonormal frame at p: e1,e2 tangent
    e1=(mp.cos(al),0,-mp.sin(al)); e2=(0,1,0)
    dot=lambda u,v:u[0]*v[0]+u[1]*v[1]+u[2]*v[2]
    def img(t):
        w=(mp.sin(r)*mp.cos(t),mp.sin(r)*mp.sin(t),mp.cos(r))
        den=sum((w[i]-p[i])**2 for i in range(3))/2
        return (dot(w,e1)/den,dot(w,e2)/den)
    # arc runs from azimuth f1 forward to 2pi - f2
    t0=mp.mpf(f1); t1=2*mp.pi-f2
    pts=[img(t0+(t1-t0)*k/n) for k in range(n+1)]
    tot=mp.mpf(0); prev=None
    for k in range(n):
        dx=pts[k+1][0]-pts[k][0]; dy=pts[k+1][1]-pts[k][1]
        a=mp.atan2(dy,dx)
        if prev is not None:
            da=a-prev
            while da>mp.pi: da-=2*mp.pi
            while da<-mp.pi: da+=2*mp.pi
            tot+=da
        prev=a
    # add the end segments' half-turn correction: total turning of a polyline approximates sweep minus one segment angle
    return abs(tot)*(n/(n-1))
random.seed(1)
best=0;bestc=None
for i in range(int(__import__('sys').argv[1])):
    r=10**random.uniform(-4,0.2)
    q=random.uniform(-3,1)           # d/r
    d=q*r; al=r-d
    if al<0: continue
    rho=math.sin(r)
    if abs(d)>=2*rho: continue
    fmin=2*math.asin(abs(d)/(2*rho))
    f1=random.uniform(fmin,math.pi); f2=random.uniform(fmin,math.pi)
    if random.random()<0.5: f1=fmin*(1+1e-9); f2=fmin*(1+random.uniform(0,1e-3))
    s=sweep(r,al,f1,f2,n=400)
    if s>best: best=s;bestc=(r,q,f1,f2)
print("max sweep/pi", float(best/mp.pi), bestc)
