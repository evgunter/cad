from math import *
M=(1<<64)-1
class R:
    def __init__(s,x): s.x=x&M
    def u(s):
        x=s.x; x^=(x<<13)&M; x^=x>>7; x^=(x<<17)&M; s.x=x; return (x>>11)/(1<<53)
    def r(s,a,b): return a+(b-a)*s.u()
    def i(s,n): return int(s.u()*n)
def case(i,kind=2):
    g=R(0x77775678_9abcdef1 if False else (0x7777_5678_9abc_def1 ^ (((kind+1)*1000033*(i+7))*0x9e3779b97f4a7c15 & M)))
    for _ in range(5): g.u()
    t=g.i(2)
    if t: [g.r(-1,1) for _ in range(3)]; g.r(-1,1); g.r(.1,3)
    ms=g.i(7); g.u(); tl=g.i(8); of=g.i(5); big=g.r(1.2,2.5); r=g.r(.2,.6); span=g.i(6); hole=big-r; far=big+r
    if span==0: x=(0,hole*g.r(.2,.9))
    elif span==1: x=(0,big+r*g.r(-.8,-.2))
    elif span==2: x=(0,big)
    elif span==3: x=(0,far*1.3)
    elif span==4: x=(big+r*g.r(.1,.8),far*1.4)
    else: x=(big-r*.5,big+r*.7)
    h=r*g.r(-.9,.9); return t,ms,tl,of,span,big,r,x,h
def ts(bs,f):
    s=0; bs=sorted(bs)
    for a,b in zip(bs,bs[1:]):
        if b-a<1e-13: continue
        for i in range(-130,131):
            t=.03*i;q=pi/2*sinh(t);X=tanh(q);w=pi/2*cosh(t)/cosh(q)**2;z=.5*(a+b)+.5*(b-a)*X
            if a<z<b: s+=.03*w*.5*(b-a)*f(z)
    return s
import sys
for i in map(int,sys.argv[1:]):
    t,ms,tl,of,span,big,r,x,h=case(i)
    def f(z):
        if z<h or abs(z)>=r: return 0
        w=sqrt(r*r-z*z); lo=max(big-w,x[0]); hi=min(big+w,x[1]); return pi*(hi*hi-lo*lo) if hi>lo else 0
    bs=[h,r,0,-r,h+2*r]
    k=[s*sqrt(r*r-(v-big)**2) for v in x if r*r>(v-big)**2 for s in(1,-1)]
    a,b=ts(bs,f),ts(bs+k,f); print(i,'t',t,'span',span,'naive',a,'with the kink',b,'diff %.2e'%(b-a))
