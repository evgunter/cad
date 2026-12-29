import math, sys
M=(1<<64)-1
class R:
    def __init__(s,x): s.x=x&M
    def n(s):
        s.x=(s.x+0x9E3779B97F4A7C15)&M; z=s.x
        z=((z^(z>>30))*0xBF58476D1CE4E5B9)&M; z=((z^(z>>27))*0x94D049BB133111EB)&M
        return z^(z>>31)
    def u(s): return (s.n()>>11)/(1<<53)
    def r(s,a,b): return a+(b-a)*s.u()
seed,i=int(sys.argv[1]),int(sys.argv[2])
r=R(seed*1000003+i)
r0,h=r.r(.15,1.2),r.r(.8,1.5)
r1=r0*r.r(.2,.7) if r.n()%3==0 else 0.
n=1+min(r.n()%3,1)
dot=lambda a,b:sum(x*y for x,y in zip(a,b))
norm=lambda v:[x/math.sqrt(dot(v,v)) for x in v]
cross=lambda a,b:[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
print('r0',r0,'h',h,'r1',r1,'bites',n)
for j in range(n):
    k=r.n(); side=1 if j==0 else -1
    tilt=0. if k%3==0 else r.r(-.4,.4)
    along=norm([tilt*.5,tilt,1.]) if k%2==0 else norm([tilt*.4,1.,tilt])
    root=[side*r.r(-.1,.4)*r0,r.r(.2,.7)*h,r.r(-.3,.3)*r0]
    e1=norm(cross(along,[0.,1.,0.] if k%2==0 else [0.,0.,1.])); e2=cross(along,e1)
    out=0. if side*e1[0]>0 else math.pi
    half=r.r(.4,1.3); mid=out+r.r(-.4,.4)
    d=lambda a:[e1[q]*math.cos(a)+e2[q]*math.sin(a) for q in range(3)]
    ns=[d(mid-half+math.pi/2),d(mid+half-math.pi/2)]
    print('along',along,'root',root)
    # area of each bite face in the body, and gap when absent, by sampling
    for a,s in ((0,1),(1,0)):
        dirv=d(mid-half) if a==0 else d(mid+half)
        cnt=0; best=9
        for iu in range(400):
            for iv in range(-400,400):
                u=(iu+.5)/400*2.5*max(r0,h); v=(iv+.5)/400*2*max(r0,h)
                p=[root[q]+dirv[q]*u+along[q]*v for q in range(3)]
                rad=math.hypot(p[0],p[2]); lim=r0-(r0-r1)/h*p[1]
                g=max(rad-lim,-p[1],p[1]-h)
                if g<0: cnt+=1
                best=min(best,g)
        print(' face',a,'samples inside',cnt,'least gap',best)
