"""The charged radius, ported: where the charge clears the band, how far off the whole spheroid does the ray get?"""
import math,random,sys
def off(a,b,x,y):
    x,y=abs(x),abs(y)
    if a<b: x,y,a,b=y,x,b,a
    out=(x/a)**2+(y/b)**2>1
    if y>0:
        if x>0:
            z0,z1,r0=x/a,y/b,(a/b)**2; n0=r0*z0; lo=z1-1; hi=math.hypot(n0,z1)-1 if out else 0.
            for _ in range(200):
                s=(lo+hi)/2
                if s in(lo,hi): break
                if (n0/(s+r0))**2+(z1/(s+1))**2>1: lo=s
                else: hi=s
            s=(lo+hi)/2; d=math.hypot(s*x/(s+r0),s*y/(s+1))
        else: d=abs(y-b)
    else:
        n,D=a*x,a*a-b*b
        d=math.hypot(a*n/D-x,b*math.sqrt(1-(n/D)**2)) if n<D else abs(x-a)
    return d if out else -d
def rad(a,c,rho):
    q=a*a+(c*c-a*a)*(rho/a)**2; return math.sqrt(q)*min(q,a*a)/(a*c)
def radius(a,c,rho):
    w=math.sqrt(a*a+(c*c-a*a)*(rho/a)**2); rate=max(math.sqrt(max(a*a-c*c,0))/c,c/a)
    return max(min(w**3/(a*c)*8/27,w/(2*rate)),min(a*a/c,c*c/a))
def charged(a,c,rho,s,reach):
    own=rad(a,c,rho); st=min(s*own/2,reach)*1.12
    return max(radius(a,c,rho),min(rad(a,c,max(rho-st,0)),rad(a,c,min(rho+st,a))))
r=random.Random(5); lg=lambda x,y: math.exp(r.uniform(math.log(x),math.log(y)))
for eps in(1e-6,1e-9):
    worst=[];thin=0;n=0;oldthin=0
    for i in range(60000):
        big=lg(1e-2,100); sm=big/lg(1.001,100); a,c=(big,sm) if r.random()<.6 else (sm,big)
        v=r.choice([lg(1e-7,1),r.uniform(0,1.57),math.pi/2-lg(1e-7,1)]); rho,h=a*math.cos(v),c*math.sin(v)
        s=r.choice([1,lg(1e-7,1),r.random()]); reach=lg(1e-5,3)*big
        for which in(0,1):
            L=charged(a,c,rho,s,reach) if which==0 else radius(a,c,rho)
            l=min(s*L/2,reach); g=s*l-l*l/L
            if g<10*eps: continue
            n+=which==0
            nx,nz=math.cos(v)/a,math.sin(v)/c; m=math.hypot(nx,nz); nx/=m;nz/=m
            for t in(0,math.pi/4,math.pi/2,math.pi*3/4,math.pi):
                tx,ty,tz=-nz*math.cos(t),math.sin(t),nx*math.cos(t); k=math.sqrt(1-s*s)
                def dep(x): return -off(a,c,math.hypot(rho+x*(tx*k-nx*s),x*ty*k),h+x*(tz*k-nz*s))
                if dep(l)<g*(1-1e-6)-1e-13*big:
                    if which: oldthin+=1
                    else:
                        thin+=1
                        best=max(dep(l*j/200) for j in range(1,201)); best=max(best,max(dep(l*10**(-j/10)) for j in range(60)))
                        worst.append((best/eps,g/eps,a,c,v,s,reach,L,radius(a,c,rho),t))
    worst.sort(); print(eps,"charges that clear",n,"rays nearer the whole wall than charged: new",thin,"old",oldthin)
    for w in worst[:4]: print("   greatest depth/eps %.4g charge/eps %.4g a %.4g c %.4g v %.4g s %.4g reach %.4g L %.4g old L %.4g t %.3g"%w)
