from math import *
def dist(a,c,r,z):
    z=abs(z); m2=min(a,c)**2
    g=lambda s:(a*r/(a*a-m2+s))**2+(c*z/(c*c-m2+s))**2-1 if s>0 else 1
    if g(m2*1e-15)<=0:
        l,m,x=(a,c,r) if a>c else (c,a,z)
        if a==c: return a-hypot(r,z)
        f=l*l*x/(l*l-m*m); return hypot(f-x,m*sqrt(max(0,1-(f/l)**2)))
    lo,hi=0,m2
    for _ in range(70):
        m=(lo+hi)/2
        if g(m)>0: lo=m
        else: hi=m
    s=(lo+hi)/2
    return (m2-s)*hypot(r/(a*a-m2+s),z/(c*c-m2+s))
def worst(a,c,lo,hi,nu,nv):
    hu=2*pi/nu;hv=(hi-lo)/nv;w=0
    P=lambda u,v:(a*cos(v)*cos(u),a*cos(v)*sin(u),c*sin(v))
    for k in range(nv):
        v0,v1=lo+k*hv,lo+(k+1)*hv; A,B,C,D=P(0,v0),P(hu,v0),P(0,v1),P(hu,v1)
        for t in((A,B,D),(A,D,C),(A,B,C),(B,D,C)):
            n=14
            for i in range(n+1):
                for j in range(n+1-i):
                    x,y=i/n,j/n; q=[t[0][m]*(1-x-y)+t[1][m]*x+t[2][m]*y for m in range(3)]
                    w=max(w,dist(a,c,hypot(q[0],q[1]),q[2]))
    return w
for a,c,lo,d,g1,g2 in [(1,10,0,.1,(8,6),(9,4)),(1,100,-pi/2,.1,(8,36),(9,9)),(1,100,-pi/2,.01,(23,112),(23,73)),(10,1,-pi/2,.1,(32,16),(29,10)),(1,10,0,.03,(14,11),(14,10)),(10,1,-pi/2,.03,(58,29),(59,24))]:
    print(a,c,"δ",d,"lane grid",g1,"worst/δ %.3f"%(worst(a,c,lo,pi/2,*g1)/d),"other grid",g2,"worst/δ %.3f"%(worst(a,c,lo,pi/2,*g2)/d))
