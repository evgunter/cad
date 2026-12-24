import sys, math
from mpmath import mp, mpf
mp.dps=45
U=mpf(2)**-53
def parse(tok):
    i=0; out=[]
    for _ in range(2):
        k=tok[i]; m=6 if k=='L' else 11
        f=[float(x) for x in tok[i+1:i+1+m]]; t=(float(tok[i+1+m]),float(tok[i+2+m])); out.append((k,f,t)); i+=3+m
    return out
def cross(a,b): return (a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0])
def mk(s,N,cs):
    k,f,t=s; f=[N(x) for x in f]
    if k=='L':
        o,v=f[:3],f[3:]
        z=(N(0),)*3
        return lambda x:([o[i]+v[i]*x for i in range(3)],v,z)
    o,n,u=f[:3],f[3:6],f[6:9]; p,q=f[9:]; v=cross(n,u)
    P=[p*x for x in u]; Q=[q*x for x in v]
    def e(x):
        c,s_=cs(x)
        return ([o[i]+P[i]*c+Q[i]*s_ for i in range(3)],[Q[i]*c-P[i]*s_ for i in range(3)],[-(P[i]*c+Q[i]*s_) for i in range(3)])
    return e
def solve(A,B,ta,tb,N,cs,starts,its):
    # returns least distance over local solves; any value is a valid upper bound
    ea,eb=mk(A,N,cs),mk(B,N,cs); best=None
    la,ha=sorted(map(N,ta)); lb,hb=sorted(map(N,tb))
    for x,y in starts:
        x,y=N(x),N(y); cur=None
        for _ in range(its):
            pa,da,a2=ea(x); pb,db,b2=eb(y)
            w=[pa[i]-pb[i] for i in range(3)]
            d2=sum(c*c for c in w)
            if cur is None or d2<cur[0]: cur=(d2,x,y)
            dot=lambda a,b:sum(a[i]*b[i] for i in range(3))
            gx,gy=dot(w,da),-dot(w,db)
            hxx=dot(da,da)+dot(w,a2); hyy=dot(db,db)-dot(w,b2); hxy=-dot(da,db)
            fx=(x<=la and gx>0) or (x>=ha and gx<0); fy=(y<=lb and gy>0) or (y>=hb and gy<0)
            if fx and fy: break
            det=hxx*hyy-hxy*hxy
            if fx or not (hxx>0 and hyy>0 and det>0):
                if not fy and (fx): dx,dy=0,-gy/(hyy if hyy>0 else dot(db,db))
                elif fy: dx,dy=-gx/(hxx if hxx>0 else dot(da,da)),0
                else:
                    gxx,gyy=dot(da,da),dot(db,db); dx,dy=-gx/gxx/2,-gy/gyy/2
            elif fy: dx,dy=-gx/hxx,0
            else: dx=(-gx*hyy+gy*hxy)/det; dy=(-gy*hxx+gx*hxy)/det
            x=min(max(x+dx,la),ha); y=min(max(y+dy,lb),hb)
        if best is None or cur[0]<best[0]: best=cur
    return best
fcs=lambda x:(math.cos(x),math.sin(x)); mcs=lambda x:(mp.cos(x),mp.sin(x))
worst=[]; viol=0; n=0; tight=0
for line in open(sys.argv[1]):
    l,r=line.split('|'); A,B=parse(l.split()); r=r.split(); w=int(r[0]); g,ch,d=map(float,r[1:4])
    ta,tb=A[2],B[2]
    G=9
    st=[(ta[0]+(ta[1]-ta[0])*i/(G-1), tb[0]+(tb[1]-tb[0])*j/(G-1)) for i in range(G) for j in range(G)]
    f=solve(A,B,ta,tb,float,fcs,st,25)
    m=solve(A,B,ta,tb,mpf,mcs,[(f[1],f[2])],12)
    D=mp.sqrt(m[0]); n+=1
    over=mpf(g)-D
    terms=mpf(ch)/16/U
    if abs(over)<100*ch: tight+=1
    pt=mk(A,float,fcs)(ta[0])[0]; coord=max(map(abs,pt))
    worst.append((float(over/(U*(terms+coord))), float(over), float(D), ch, w, float(terms), coord))
    if over>ch+16*U*coord: viol+=1; print("PAST CHARGE",float(over),ch,float(D),w,line.strip()[:700])
worst.sort(reverse=True)
print("pairs",n,"tight",tight,"past the charge",viol)
for x in worst[:8]: print(x)
