from orc import *
import random
random.seed(1)
worst=0; nviol=0
print("violations of bound<=truth")
for a,c in [(1,100),(100,1),(1,1.001),(1.001,1),(1e-3,.1),(.1,1e-3),(1e3,10),(10,1e3),(1,1.5),(1.5,1),(3,30)]:
    mx=-mp.inf
    for k in range(3000):
        mode=k%5
        t=random.uniform(0,mp.pi/2) if k%2 else random.choice([0,mp.pi/2])+random.uniform(-1,1)*10**random.uniform(-9,-1)
        M=max(a,c);m=min(a,c);R=m*m/M
        r=a*mp.cos(t); z=c*mp.sin(t)
        if mode<3:
            nr=mp.cos(t)/a; nz=mp.sin(t)/c; n=mp.sqrt(nr**2+nz**2)
            d=random.choice([-1,1])*R*10**random.uniform(-6,1.5)
            r+=d*nr/n; z+=d*nz/n
        elif mode==3: r=random.uniform(0,3*a); z=random.uniform(0,3*c)
        else: r=random.choice([0,random.uniform(0,a)]); z=random.choice([0,random.uniform(0,c)])
        T=truth(a,c,r,z); B=bound(a,c,r,z)
        ex=(B-T)/M; mx=max(mx,ex)
        if ex>mp.mpf(10)**-40: nviol+=1; print(a,c,mp.nstr(r,8),mp.nstr(z,8),mp.nstr(T,8),mp.nstr(B,8))
    print(a,c,"max (bound-truth)/M",mp.nstr(mx,5))
print("viol",nviol)
print("ratio truth/bound by d/R at pole, equator, mid; in and out; also off-normal")
for a,c in [(1,100),(100,1),(1,10),(10,1)]:
    M=max(a,c);m=min(a,c);R=f(m*m)/M
    for lab,t in [("eq",0),("mid",mp.pi/4),("nearpole",mp.pi/2-f(10)**-3),("pole",mp.pi/2)]:
        row=[]
        for sgn in (-1,1):
            for q in (1e-3,1e-2,.1,.5,1,3,30,1000,1e5):
                nr=mp.cos(t)/a; nz=mp.sin(t)/c; n=mp.sqrt(nr**2+nz**2); d=sgn*f(q)*R
                r=a*mp.cos(t)+d*nr/n; z=c*mp.sin(t)+d*nz/n
                T=truth(a,c,r,z); B=bound(a,c,r,z)
                row.append(mp.nstr(T/B,4) if B>0 else "B<=0:"+mp.nstr(T/R,3))
        print(a,c,lab,"in",row[:9],"out",row[9:])
