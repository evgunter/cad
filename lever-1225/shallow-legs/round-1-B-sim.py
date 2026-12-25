import math
from decimal import Decimal as D, getcontext
getcontext().prec=60
nx=lambda x,d: math.nextafter(x,d)
INF=math.inf
class I:
    def __init__(s,l,h=None): s.l=l; s.h=l if h is None else h
    @staticmethod
    def c(x): return x if isinstance(x,I) else I(float(x))
    def out(l,h,n=1):
        for _ in range(n): l=nx(l,-INF); h=nx(h,INF)
        return I(l,h)
    def __add__(a,b):
        b=I.c(b)
        if a.l==a.h==0: return b
        if b.l==b.h==0: return a
        return I.out(a.l+b.l,a.h+b.h)
    __radd__=__add__
    def __neg__(a): return I(-a.h,-a.l)
    def __sub__(a,b): return a+(-I.c(b))
    def __mul__(a,b):
        b=I.c(b)
        if (a.l==a.h==0) or (b.l==b.h==0): return I(0.0)
        p=[a.l*b.l,a.l*b.h,a.h*b.l,a.h*b.h]; return I.out(min(p),max(p))
    __rmul__=__mul__
    def __truediv__(a,b):
        b=I.c(b); assert b.l>0 or b.h<0
        p=[a.l/b.l,a.l/b.h,a.h/b.l,a.h/b.h]; return I.out(min(p),max(p))
    def sqrt(a): return I.out(math.sqrt(max(a.l,0)),math.sqrt(a.h))
    def w(a): return a.h-a.l
def dsincos(t):
    t=D(t); s=D(0);c=D(0);term=D(1);n=0
    while abs(term)>D(10)**-58 or n<4:
        if n%2==0: c+= term if n%4==0 else -term
        else: s+= term if n%4==1 else -term
        n+=1; term=term*t/n
    return s,c
class F:  # lanes
    pass
def lane(k):
    f=F()
    if k=='f':
        f.num=float; f.sqrt=math.sqrt; f.sc=lambda t:(math.sin(t),math.cos(t))
    elif k=='d':
        f.num=lambda x:D(x); f.sqrt=lambda x:x.sqrt(); f.sc=dsincos
    else:
        f.num=lambda x:I(float(x)); f.sqrt=lambda x:x.sqrt()
        def sc(t):
            s,c=math.sin(t),math.cos(t); return I.out(s,s,4),I.out(c,c,4)
        f.sc=sc
    return f
def run(prog,k,keep=False):
    f=lane(k); x=y=ux=uy=None; pts=[]
    for op,*a in prog:
        if op=='at': x,y=map(f.num,a); pts.append((x,y))
        elif op=='toward':
            dx,dy=map(f.num,a); n=f.sqrt(dx*dx+dy*dy); ux,uy=dx/n,dy/n
        elif op=='angle': uy,ux=f.sc(a[0])
        elif op=='turn':
            s,c=f.sc(a[0]); ux,uy=ux*c-uy*s,ux*s+uy*c
        elif op=='line':
            L=f.num(a[0]); x,y=x+ux*L,y+uy*L; pts.append((x,y))
        elif op in('aty','atx'):
            t=f.num(a[0])
            if op=='aty': L=(t-y)/uy; x,y=x+ux*L,(t if keep else y+uy*L)
            else: L=(t-x)/ux; x,y=(t if keep else x+ux*L),y+uy*L
            pts.append((x,y))
    return pts
def rep(name,prog,eps=1e-9):
    for keep in(False,True):
        f=run(prog,'f',keep)[-1]; d=run(prog,'d',keep)[-1]; i=run(prog,'i',keep)[-1]
        e=max(abs(float(D(f[j])-d[j])) for j in(0,1))
        w=max(max(abs(i[j].h-f[j]),abs(f[j]-i[j].l)) for j in(0,1))
        print(f"{name:46s} keep={keep!s:5} err={e/eps:10.3g}eps  encl={w/eps:10.3g}eps")
if __name__=='__main__':
    rep("0.1 m rising 10um",[('at',0,0),('toward',0.1,1e-5),('aty',1e-5)])
    rep("canal 1:5000 900m",[('at',0,0),('toward',5000,1),('aty',0.18)])
    rep("canal 1:5000 100m at 600",[('at',0,600),('toward',5000,1),('aty',600.02)])
    rep("canal 1:10000 500m",[('at',0,0),('toward',10000,1),('aty',.05)])
    for sl in(1e-4,1e-5,1e-6,5e-7):
        w=(0,)
        for k in range(12):
            up=900*(1+.0137*k)
            p=[('at',0,0),('toward',.6,.8),('line',up),('toward',.3,-1),('aty',1e-3),('toward',1,sl),('aty',1e-3+sl)]
            e=abs(float(D(run(p,'f')[-1][0])-run(p,'d')[-1][0]))
            if e>w[0]: w=(e,p)
        rep(f"spike 900 slope {sl:g} (worst of 12)",w[1])
        w=(0,)
        for k in range(40):
            up=900*(1+.0137*k)
            p=[('at',0,0),('toward',.6,.8),('line',up),('toward',.3,-1),('line',up*.8/ (1/math.sqrt(1.09))),('toward',1,sl),('aty',sl)]
            y=run(p[:5],'d')[-1][1]
            e=abs(float(D(run(p,'f')[-1][0])-run(p,'d')[-1][0]))
            if e>w[0]: w=(e,p)
        rep(f"spike by lengths, slope {sl:g} (worst of 40)",w[1])
    for n in(8,20,40,60,100,200):
        p=[('at',0,0),('angle',0.1)]
        for i in range(n): p+=[('line',1.0+.01*i),('turn',math.pi/4*(1 if (i//2)%2 else -1))]
        q=p+[('toward',1,0.5),('aty',-60.0)]
        rep(f"{n} turns of 45deg, then steep at_y",q)
    for n in(20,60,200):
        p=[('at',0,0),('angle',0.0)]
        for i in range(n): p+=[('line',1.0+.01*i),('turn',math.pi/2*(1 if (i//2)%2 else -1))]
        rep(f"{n} turns of 90deg, then steep at_y",p+[('toward',1,0.5),('aty',-60.0)])
    rep("own: 10m part, tray by lengths then 1:1e5",[('at',0,0),('angle',.7),('line',10),('turn',-1.9),('line',7),('toward',1,-1e-5),('aty',run([('at',0,0),('angle',.7),('line',10),('turn',-1.9),('line',7)],'f')[-1][1]-5e-5)])
    # trace: pen y0 typed, wall held one ulp off at 600
    for sl in(1e-3,1e-4,1e-5,1e-6): print("wall one ulp off at 600, slope",sl, 1.1368683772161603e-13/sl/1e-9,"eps; lever/R=",600/sl/(9e-9/(32*2**-53)))
    # sum defined: y0+rise
    for sl in (2e-4,1e-5,1e-6):
        y0,r=600.1,sl*1.0
        e=abs(float(D(y0+r)-D(y0)-D(r)))/sl
        print("defined y0+rise at 600.1, slope",sl,e/1e-9,"eps")
    print("R",9e-9/(32*2**-53), "R at 1.37e-12", 9*1.37e-12/(32*2**-53))
