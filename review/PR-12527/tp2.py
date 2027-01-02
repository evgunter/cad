"""Cases for spline_trim: curves with known second passes. Writes name;p;U;P;start;end;closed;u and truth.json"""
import sys,numpy as np
from mut import fitc
from st import cev
u=1e-6; out=open('tp2.in','w'); tr=open('tp2.truth','w')
def dens(C,ts): return cev(C,np.atleast_1d(np.asarray(ts,float)))[0]
def passes(C,v,r):
    """independent: dense sample, then refine each local minimum; stretches within r of v, told apart where the curve between goes past 10u"""
    lo,hi=C[1][0],C[1][-1]; t=np.unique(np.r_[np.linspace(lo,hi,6001),C[1]]); d=np.linalg.norm(dens(C,t)-v,axis=1); c=[]
    for i in range(len(t)):
        if (i==0 or d[i]<=d[i-1]) and (i==len(t)-1 or d[i]<=d[i+1]):
            a,b=t[max(i-1,0)],t[min(i+1,len(t)-1)]
            for _ in range(60):
                m=np.linspace(a,b,5); e=np.linalg.norm(dens(C,m)-v,axis=1); k=int(np.argmin(e)); a,b=m[max(k-1,0)],m[min(k+1,4)]
            e=np.linalg.norm(dens(C,[(a+b)/2])-v)
            if e<=r: c.append(((a+b)/2,e))
    o=[]
    for x in c:
        if o:
            s=np.linspace(o[-1][0],x[0],401)
            if np.linalg.norm(dens(C,s)-v,axis=1).max()<=10*u:
                if x[1]<o[-1][1]: o[-1]=x
                continue
        o.append(x)
    return o
def put(name,C,a,b,closed=0,uu=u,note=''):
    """a, b: parameters, or points"""
    P=lambda x: np.asarray(x,float) if np.ndim(x) else dens(C,x)[0]
    A,B=P(a),P(b); f=lambda x:' '.join(repr(float(y)) for y in np.ravel(x))
    out.write(f"{name};{C[0]};{f(C[1])};{f(C[2])};{f(A)};{f(B)};{closed};{uu!r}\n")
    pa,pb=passes(C,A,u),passes(C,B,u); g=lambda q:' '.join('%.7f(%.2g)'%(t,e/u) for t,e in q)
    tr.write(f"{name}\t{a if not np.ndim(a) else '-'}\t{b if not np.ndim(b) else '-'}\t{g(pa)}\t{g(pb)}\t{note}\n")
def at(C,x,leg): pass
def find(C,pt,lo,hi):
    a,b=lo,hi
    for _ in range(80):
        m=np.linspace(a,b,9); e=np.linalg.norm(dens(C,m)-pt,axis=1); k=int(np.argmin(e)); a,b=m[max(k-1,0)],m[min(k+1,8)]
    return (a+b)/2
def hair(g,R=.2,n=40):
    x=np.linspace(0,1,n); th=np.linspace(-np.pi/2,np.pi/2,31)[1:-1]
    bulb=np.stack([1+R*1.2*np.cos(th)*1.0,g/2+(R*np.sin(2*th))*np.cos(th)+ (g/2)*np.sin(th)],1)
    X=np.r_[np.stack([x,0*x],1),bulb,np.stack([x[::-1],0*x+g],1)]; return fitc(np.c_[X,0*X[:,0]])
def dom_half(C): return (C[1][-1]+C[1][0])/2
# a crossing
def loop(ang=1.):
    t=np.linspace(0,1,81); y=lambda a:a
    B=np.array([[0,0],[3*ang,2],[-2*ang,2],[1,0]]); b=np.stack([(1-t)**3,3*t*(1-t)**2,3*t*t*(1-t),t**3],1); X=b@B; return 3,np.r_[np.zeros(4),np.ones(4)],np.c_[B,np.zeros(4)],np.ones(4)
C=loop(); lo,hi=.01,.49
for _ in range(100):
    m=(lo+hi)/2; ap=lambda t:dens(C,1-t)[0][0]-dens(C,t)[0][0]
    if ap(m)*ap(.01)>0: lo=m
    else: hi=m
a=lo; b=1-a; sp=np.linalg.norm(dens(C,a+1e-6)[0]-dens(C,a-1e-6)[0])/2e-6

for st in(.1,.3,.6,.9):
    for L in(1,2,3,5,7,9,11):
        put(f'b{st}-out2-L{L}',C,b+st*u/sp,b+(st+L)*u/sp,note='second pass, edge %gu'%L); put(f'b{st}-in1-L{L}',C,a-(st+L)*u/sp,a-st*u/sp,note='first pass, edge %gu, ends beside'%L)
        put(f'b{st}-out1-L{L}',C,a+st*u/sp,a+(st+L)*u/sp,note='first pass, edge %gu'%L); put(f'b{st}-in2-L{L}',C,b-(st+L)*u/sp,b-st*u/sp,note='second pass, edge %gu, ends beside'%L)
