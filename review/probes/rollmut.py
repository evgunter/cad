import math, collections
from oracle import dist, mp
mp.mp.dps=25
def off_mut(a,c,rho,h,which):
    a,c,rho,h=map(mp.mpf,(a,c,rho,h)); least,greatest=min(a,c),max(a,c)
    across,along=rho**2/a**2,(h/c)**2; short=1-(across+along); scale=mp.sqrt(across+along)
    inward=short/(1+scale); deep=max(inward,0); slope=mp.sqrt(across/a**2+along/c**2)+deep/least
    ball=inward*least; radius={'least':least,'eq':a,'true':least**2/greatest}[which]
    reach_sq=rho**2+h**2+greatest**2*max(short,0)
    rolled=inward*(scale/slope-deep*reach_sq/(2*radius)); outer=-inward/slope
    return max(outer,ball,rolled)
for (a,c) in [(1,10),(10,1),(1,100),(100,1),(1,1.5),(1.5,1),(1,3),(3,1)]:
    m,M=min(a,c),max(a,c); R=m*m/M; n=0; bad={'least':0,'eq':0}; w={'least':0,'eq':0}
    for i in range(0,61):
        v=math.pi/2*i/60
        x,y=a*math.cos(v),c*math.sin(v); nx,ny=x/a**2,y/c**2; nn=math.hypot(nx,ny)
        for f in [1e-3,1e-2,0.1,0.3,0.6,1.0,1.5,2,3,5]:
            d=f*R; px,py=x-d*nx/nn,y-d*ny/nn
            if px<0 or py<0: continue
            D=dist(a,c,px,py); n+=1
            for which in bad:
                b=off_mut(a,c,px,py,which)
                if b>D*(1+mp.mpf(10)**-18): bad[which]+=1; w[which]=max(w[which],float(b/D))
    print((a,c),n,'least:',bad['least'],round(w['least'],3),'| equatorial:',bad['eq'],round(w['eq'],3),flush=True)
