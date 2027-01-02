import random,math
src=open('charge.py').read().split("r=random.Random(5)")[0]; exec(src)
r=random.Random(9); lg=lambda x,y: math.exp(r.uniform(math.log(x),math.log(y)))
# eps = 1. Flat ones, the point well off the rim, a charge that clears: how deep can the ray get at all, both ways along it?
rows=[]
for i in range(200000):
    c=lg(20,1e5); a=c*lg(3,100); v=lg(1e-3,1.5); s=r.choice([1,1,lg(.03,1)]); reach=lg(20,a)
    rho,h=a*math.cos(v),c*math.sin(v); L=charged(a,c,rho,s,reach); l=min(s*L/2,reach); g=s*l-l*l/L
    if g<10 or h>40: continue
    nx,nz=math.cos(v)/a,math.sin(v)/c; m=math.hypot(nx,nz); nx/=m;nz/=m; k=math.sqrt(1-s*s)
    for t in(0,math.pi/2,math.pi):
        tx,ty,tz=-nz*math.cos(t),math.sin(t),nx*math.cos(t)
        dep=lambda x:-off(a,c,math.hypot(rho+x*(tx*k-nx*s),x*ty*k),h+x*(tz*k-nz*s))
        b=max(dep(l*j/60) for j in range(1,61)); b=max(b,max(dep(reach*j/60) for j in range(1,61)))
        rows.append((b,g,a,c,v,s,reach,L,radius(a,c,rho),t,h))
rows.sort(); print(len(rows),"clear; deepest point of the ray under 1:",sum(x[0]<1 for x in rows),"under 10:",sum(x[0]<10 for x in rows))
for x in rows[:5]+rows[200:203]: print("depth %.3g charge %.3g a %.4g c %.4g v %.3g s %.3g reach %.3g L %.4g old %.4g t %.2g h %.3g"%x)
# the same, off main's radius
