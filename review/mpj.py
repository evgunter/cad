import sys; sys.path.insert(0,'/root/.local/share/cad-work/ovoid/rev-d2/review')
from judge import *
import mpmath as mp
mp.mp.dps=50
M=mp.mpf
class S50:
    def __init__(s,sh):
        k,x=sh; s.k=k; x=[M(v) for v in x]; s.a=mp.mpc(x[0],x[1]); s.b=mp.mpc(x[2],x[3])
        if k=='L': s.T=abs(s.b-s.a); s.u=(s.b-s.a)/s.T
        elif k=='A': s.c=mp.mpc(x[4],x[5]); s.r=x[6]; s.w=x[7]; s.T=abs(s.w); s.u=(s.a-s.c)/abs(s.a-s.c)
        else:
            s.c=mp.mpc(x[4],x[5]); 
            # the principal direction is the f64 (cos, sin), normalized
            import math
            d=mp.mpc(M(math.cos(sh[1][6])),M(math.sin(sh[1][6]))); s.e=d/abs(d); s.p,s.q,s.w=x[7:10]; s.T=abs(s.w)
            l=(s.a-s.c)*mp.conj(s.e); vx,vy=l.real/s.p,l.imag/s.q; n=mp.hypot(vx,vy); r=(n-1)*n; k=s.p/s.q
            vx,vy=vx*(1-min(r/(vx**2+(vy*k)**2),M('.5'))),vy*(1-min(r/(vy**2+(vx/k)**2),M('.5')))
            s.t0=mp.atan2(vy,vx); s.c=s.a-s.e*mp.mpc(s.p*mp.cos(s.t0),s.q*mp.sin(s.t0))
    def at(s,t):
        if s.k=='L': return s.a+t*s.u
        g=t*mp.sign(s.w)
        if s.k=='A': return s.c+s.r*s.u*mp.expj(g)
        return s.c+s.e*mp.mpc(s.p*mp.cos(s.t0+g),s.q*mp.sin(s.t0+g))
def near(p,S,guess):
    """least distance from p to the span S about parameter guess (golden search)"""
    lo,hi=max(M(0),guess[0]),min(S.T,guess[1]); f=lambda t:abs(S.at(t)-p)
    for _ in range(170):
        a=lo+(hi-lo)*M('0.382'); b=lo+(hi-lo)*M('0.618')
        if f(a)<f(b): hi=b
        else: lo=a
    return f((lo+hi)/2),(lo+hi)/2
def closest(c,which,t):
    """distance of point t on span `which` from the other, 50 digits"""
    sh=[(k,list(x)) for k,x in c['sh']]; A,B=spans(c); O=(A,B)[1-which]
    S=[S50(s) for s in sh]; p=S[which].at(M(float(t)))
    G=grid(O.T,4000); v=np.array(sh[0][1][2:4] if (c['ends'] and c['ends'][0][0]=='1') else sh[0][1][0:2])
    q=np.array([float(p.real-M(float(v[0]))),float(p.imag-M(float(v[1])))])
    d=hyp(O.at(G)-q); i=int(np.argmin(d)); return near(p,S[1-which],(M(G[max(i-2,0)]),M(G[min(i+2,len(G)-1)])))
