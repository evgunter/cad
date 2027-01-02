"""Cases for spline_trim: curves with known second passes. Writes name;p;U;P;start;end;closed;u and truth.json"""
import sys,numpy as np
from mut import fitc
from st import cev
u=1e-6; out=open('tp.in','w'); tr=open('tp.truth','w')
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
for g in(.5,.9,1.1,2,5,9,11,30):
    C=hair(g*u); T=C[1][-1]; h=T/2
    s,e=find(C,[.2,0,0],0,h*.9),find(C,[.6,0,0],0,h*.9); s2,e2=find(C,[.2,g*u,0],h*1.1,T),find(C,[.6,g*u,0],h*1.1,T)
    put(f'hair-g{g}-out',C,s,e); put(f'hair-g{g}-round',C,s,e2); put(f'hair-g{g}-back',C,e2,s2); put(f'hair-g{g}-fromstart',C,0.,e)
    mid=[.6,g*u/2,0]; put(f'hair-g{g}-mid',C,0.,mid)
    for L in(1,2,5,8,12,25):
        q=find(C,[.2+L*u,0,0],0,h*.9); put(f'short-g{g}-L{L}',C,s,q,note='edge %gu long'%L)
        q=find(C,[.2+L*u,g*u,0],h*1.1,T); put(f'shortround-g{g}-L{L}',C,s,q,note='round the bulb, ends %gu apart'%L)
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
put('cross-in',C,.02,a); put('cross-out',C,b,.98); put('cross-loop',C,a,b); put('cross-whole',C,0.,1.); put('cross-past',C,.02,.98); put('cross-oneV',C,a,b,1)
for d in(.1,.5,.9,1.5,3,6,9,12,30):
    k=d*u/sp
    put(f'cross-in-beside{d}',C,.02,a-k); put(f'cross-in-past{d}',C,.02,a+k); put(f'cross-loop-short{d}',C,a+k,b-k); put(f'cross-loop-over{d}',C,a-k,b+k)
    put(f'cross-tiny1-{d}',C,a,a+k,note='edge %gu long from the crossing'%d); put(f'cross-tiny2-{d}',C,b,b+k,note='edge %gu long from the crossing, second pass'%d); put(f'cross-tiny0-{d}',C,a-k,a,note='edge %gu long to the crossing'%d)
# a shallow crossing
# a cusp
K=(3,np.r_[np.zeros(4),np.ones(4)],np.array([[0,0,0],[1,1,0],[0,1,0],[1,0,0.]]),np.ones(4))
put('cusp-in',K,.1,.5); put('cusp-out',K,.5,.9); put('cusp-past',K,.1,.9)
for d in(1e-3,3e-3,1e-2): put(f'cusp-near{d}',K,.1,.5+d); put(f'cusp-nearb{d}',K,.1,.5-d); put(f'cusp-across{d}',K,.5-d,.5+d)
# closed spline
t=np.linspace(0,2*np.pi,121); O=fitc(np.c_[np.cos(t),.6*np.sin(t),.1*np.sin(3*t)]); T=O[1][-1]; sp=6.
for d in(0,.3,.9,1.5,5,20,1000):
    k=d*u/5.5
    put(f'ring-start+{d}',O,k,.4); put(f'ring-start-{d}',O,T-k,.4); put(f'ring-end+{d}',O,.4,k); put(f'ring-end-{d}',O,.4,T-k); put(f'ring-across{d}',O,T-k,k)
put('ring-one',O,0.,0.,1); put('ring-over',O,.8,.2); put('ring-mid',O,.2,.8)
# a closed figure of eight
E8=fitc(np.c_[np.sin(t+.3),np.sin(2*t+.6)*.5,0*t]); z=(np.pi-.3)/(2*np.pi); c1=find(E8,[0,0,0],0,.6); c1=find(E8,[0,0,0],.3,.6); c2=find(E8,[0,0,0],.85,1.)
put('eight-from-cross',E8,c1,.7); put('eight-to-cross',E8,.1,c1); put('eight-lobe',E8,c1,c2); put('eight-lobe2',E8,c2,c1); put('eight-mid',E8,.1,.3); put('eight-overseam',E8,.7,.1)
E9=fitc(np.c_[np.sin(t),np.sin(2*t)*.5,0*t]); put('eight0-from',E9,0.,.25); put('eight0-half',E9,0.,find(E9,[0,0,0],.3,.7)); put('eight0-to',E9,.25,find(E9,[0,0,0],.3,.7)); put('eight0-end',E9,.75,1.)
# a small curl in a long edge
def curl(D):
    t=np.linspace(0,1,241); x=np.linspace(-1,1,81); q=np.linspace(0,1,61)[1:-1]
    # a straight run with a loop of height D at 0
    L=np.stack([np.r_[-1+0*q*0][:0],[]]) if 0 else None
    A=np.stack([np.linspace(-1,-4*D,80),0*np.linspace(0,1,80)],1); th=np.linspace(0,1,80)
    B=np.array([[-4*D,0],[6*D,0],[3*D,2.2*D],[-3*D,2.2*D],[-6*D,0],[4*D,0]]); from math import comb
    M=sum(comb(5,i)*(th[:,None]**i)*((1-th)[:,None]**(5-i))*B[i] for i in range(6)); Z=np.stack([np.linspace(4*D,1,80),0*np.linspace(0,1,80)],1)
    X=np.r_[A,M[1:-1],Z]; return fitc(np.c_[X,0*X[:,0]])
for D in(1,2,4,8,15,40,300):
    C=curl(D*u); tt=np.linspace(0,1,40001); X=dens(C,tt); w=np.abs(X[:,0])<4*D*u; iw=np.where(w)[0]; 
    f=np.linspace(tt[iw[0]],tt[iw[-1]],4001); Y=dens(C,f); 
    # its crossing: the pair of parameters farthest apart at one point
    d=np.linalg.norm(Y[:,None,::]-Y[None,::4],axis=2) if 0 else None
    sym=(f[0]+f[-1])/2; r=np.linspace(0,(f[-1]-f[0])/2,4001); G=dens(C,sym+r)[:,0]-dens(C,sym-r)[:,0]; j=[i for i in range(5,len(r)-1) if G[i]*G[i+1]<=0]
    if not j: print('no crossing',D); continue
    a,b=sym-r[j[-1]],sym+r[j[-1]]; far=np.linalg.norm(dens(C,np.linspace(a,b,2001))-dens(C,a)[0],axis=1).max()/u
    put(f'curl{D}-to',C,0.,a,note='loop reaches %.3gu'%far); put(f'curl{D}-from',C,b,1.,note='loop reaches %.3gu'%far); put(f'curl{D}-loop',C,a,b,note='loop reaches %.3gu'%far); put(f'curl{D}-past',C,0.,1.)
# the bend between two samples of a piece: near the vertex at the piece's two ends and its middle, and far between
def hidden(h=3*u,F=.5,n=33):
    # a polyline spline of degree 1 on a uniform knot row of 64: p at 0
    P=np.zeros((65,3)); 
    P[:16,0]=np.linspace(-1,-h,16)
    P[16]=[0,h,0]; P[15]=[0,0,0]; P[17:24,0]=F; P[17:24,1]=np.linspace(h,F,7); P[24]=[0,h,0]; P[25:32,0]=-F; P[25:32,1]=np.linspace(F,2*F,7); P[32]=[0,h,0]; P[33]=[0,0,0]; P[34:,0]=np.linspace(h,1,31); P[34:,1]=-np.linspace(0,1,31)
    return 1,np.r_[0,np.linspace(0,1,65),1],P,np.ones(65)
for h in(1.5,3,8):
    C=hidden(h*u); put(f'hidden{h}-to',C,0.,[0,0,0]); put(f'hidden{h}-from',C,[0,0,0],1.)
# cost
def coil(N,turns):
    t=np.linspace(0,1,N); return fitc(np.c_[np.cos(2*np.pi*turns*t),np.sin(2*np.pi*turns*t),t]) 
for N in(100,300,1000): C=coil(N,N/20); put(f'coil{N}',C,.101,.733)
# a polyline spline that comes back to one point many times
for N in(20,200,2000):
    P=np.zeros((2*N+1,3)); P[1::2,0]=np.cos(np.arange(N)); P[1::2,1]=np.sin(np.arange(N)); C=(1,np.r_[0,np.linspace(0,1,2*N+1),1],P,np.ones(2*N+1))
    f=lambda x:' '.join(repr(float(y)) for y in np.ravel(x)); out.write(f"star{N};1;{f(C[1])};{f(P)};{f(P[1])};0. 0. 0.;0;1e-06\n".replace('0. 0. 0.','0 0 0')); tr.write(f'star{N}\t\t\t\t\t\n')
    out.write(f"starend{N};1;{f(C[1])};{f(P)};{f(P[1])};{f(P[-2])};0;1e-06\n"); tr.write(f'starend{N}\t\t\t\t\t\n')
