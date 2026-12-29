import sys; sys.path.insert(0,'/root/.local/share/cad-work/review-12174-scratch')
from meet import *
random.seed(5); hd=[];mn=[];bh=bm=0
for _ in range(4000):
    r0=random.uniform(.3,.8);t=random.uniform(.02,.2);th=random.choice([1,-1])*10**random.uniform(-5.2,-4.5)
    f=random.uniform(0,6.283); m=(math.cos(f+th),math.sin(f+th)); X,Y=r0*math.cos(f),r0*math.sin(f); c=m[0]*X+m[1]*Y-t; R=r0-t
    out=[]
    for k in (0,1):
        x=X if k==0 else math.nextafter(X,random.choice([-9,9])); y=Y
        rho=math.hypot(x,y); e=(x/rho,y/rho); w=(-e[1],e[0])
        nx,ny=m[0]*e[0]+m[1]*e[1],m[0]*w[0]+m[1]*w[1]
        a=((1.0,0.0),1/rho,R-rho); b=((nx,ny),0.0,c-nx*rho)
        q,_,_=meet((rho,0.0),a,b); p=(e[0]*q[0]+w[0]*q[1],e[1]*q[0]+w[1]*q[1])
        aa,bb=R*nx,R*ny; amp=math.hypot(aa,bb); cd=c/amp; sd=math.sqrt(max(0,1-cd*cd)); ux,uy=aa/amp,bb/amp
        rts=[(ux*cd-s*uy*sd,uy*cd+s*ux*sd) for s in(1,-1)]; z=min(rts,key=lambda v:math.hypot(R*v[0]-rho,R*v[1]))
        out.append((p,(R*(e[0]*z[0]+w[0]*z[1]),R*(e[1]*z[0]+w[1]*z[1]))))
    u,v=math.dist(out[0][0],out[1][0]),math.dist(out[0][1],out[1][1]); hd.append(u);mn.append(v)
hd.sort();mn.sort()
g=lambda v:"median %.1e, 90%% %.1e, max %.1e, past 1.37e-12: %d of 4000"%(v[2000],v[3600],v[-1],sum(x>1.37e-12 for x in v))
print("branch:",g(hd)); print("main  :",g(mn))
