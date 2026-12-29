import sys
src=open("/root/.local/share/cad-work/review-12209-scratch/pick.py").read().split("seed=int")[0]; exec(src)
seed=int(sys.argv[1]); R=.01; out=[]
for i in range(int(sys.argv[2])):
    g=G(seed*1000003+i*7919); [g.n() for _ in range(3)]
    a1=1+int(g.n()*3); s1=g.of(0,2*pi); a2=1+int(g.n()*3); s2=g.of(0,2*pi)
    h=g.log(.0015,.01); r=g.log(.0008,.005); hole=int(g.n()*2)==0; tilt=g.log(1e-5,.1)
    off=g.of(-.5,.5)*R; x=sqrt(R*R-off*off)+g.of(-.4,.4)*r; t=g.log(.0001,.3*min(r,h))
    def cross(R,r,h):
        n=0
        for k in range(a2):
            ph=s2+2*pi*k/a2; f=[]
            for z in(-h,h):
                X=x+r*cos(ph)/cos(tilt)+z*tan(tilt); f.append(hypot(X,off+r*sin(ph))-R)
            n+=f[0]*f[1]<0
        for k in range(a1):
            ph=s1+2*pi*k/a1; f=[]
            for z in(-h,h): f.append(hypot(R*cos(ph)-x-z*tan(tilt),R*sin(ph)-off)-r)
            n+=f[0]*f[1]<0
        return n
    q=r+t if hole else r-t
    A,B=cross(R,r,h),cross(R-t,q,h-t)
    if A and tilt<.04: out.append((i,A,B,round(tilt,5),hole))
print(len(out),file=sys.stderr); [print(*o) for o in out]
