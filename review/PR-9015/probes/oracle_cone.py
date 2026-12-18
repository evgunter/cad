#!/usr/bin/env python3
import sys, struct
from fractions import Fraction as F
from mpmath import mp, mpf, sqrt, cos, sin
mp.dps = 70
def fl(h): return struct.unpack('>d', bytes.fromhex(h))[0]
def vec(s): return [mpf(fl(x)) for x in s.split(',')]
def dot(a,b): return sum(x*y for x,y in zip(a,b))
K=10.0
rows={}
for name in sys.argv[1:]:
    for line in open(name):
        r=line.rstrip('\n').split('\t')
        if r[0]!='cone': continue
        rows.setdefault(tuple(r[1:14]),{})[name]=r[14]
tall={}; shown=0
for key,vs in rows.items():
    eps=float(key[0]); place,alpha_s,rho,big,k=key[1:6]
    q=vec(key[6]); d=vec(key[7]); apex=vec(key[8]); a=vec(key[9]); al=mpf(fl(key[10])); t0=fl(key[11]); t1=fl(key[12])
    aa=dot(a,a); c2=cos(al)**2
    w=[x-y for x,y in zip(q,apex)]
    # G = (w.a)^2/aa - |w|^2 cos^2
    A=dot(d,a)**2/aa-dot(d,d)*c2; B=dot(d,a)*dot(w,a)/aa-dot(w,d)*c2; C=dot(w,a)**2/aa-dot(w,w)*c2
    disc=B*B-A*C
    tv=-B/A
    x=[wi+di*tv for wi,di in zip(w,d)]
    h=dot(x,a)/sqrt(aa); perp=[xi-ai*h/sqrt(aa) for xi,ai in zip(x,a)]
    grad=2*sqrt((c2**2)*dot(perp,perp)+((1-c2)**2)*h*h)
    Gv=C-B*B/A   # G at vertex = -disc/A ; Q=-G
    depth=-(-Gv)/grad  # signed: Q>0 outside the cone ... crossing iff disc>0
    cross= disc>0
    dist=abs(Gv)/grad
    outside = dist>K*eps
    roots=None
    if cross:
        s=sqrt(disc); roots=sorted([(-B-s)/A,(-B+s)/A])
    for name,v in vs.items():
        t=tall.setdefault((name,eps,place,alpha_s),dict(n=0,wrong=0,refused_out=0,refused_in=0,ok_out=0))
        t['n']+=1
        wrong=False
        if v.startswith('two'):
            if not cross and dist>eps: wrong=True
            if cross:
                ts=sorted(fl(z) for z in v[4:].split(','))
                # root placement: residual distance of each computed root's point from the cone
                for tc in ts:
                    xx=[wi+di*mpf(tc) for wi,di in zip(w,d)]
                    hh=dot(xx,a)/sqrt(aa); pp=dot(xx,xx)-hh*hh
                    Q=c2*pp-(1-c2)*hh*hh
                    g=2*sqrt((c2**2)*pp+((1-c2)**2)*hh*hh)
                    if abs(Q)/g>eps and min(abs(mpf(tc)-r_) for r_ in roots)>eps:
                        wrong=True; t['maxoff']=max(t.get('maxoff',0),float(abs(Q)/g))
        elif v=='miss':
            # a miss is over the RUN? ConeRoots::Miss = a definite miss of the line
            if cross and dist>eps and any(t0<=r_<=t1 for r_ in roots): wrong=True
        elif v=='apex': wrong=True
        else:
            t['refused_out' if outside else 'refused_in']+=1
        if wrong:
            t['wrong']+=1
            if shown<25: shown+=1; print('WRONG',name.split('/')[-1],key[:6],float(dist),cross,v[:60])
        elif outside and (v.startswith('two') or v=='miss'): t['ok_out']+=1
for k_ in sorted(tall): print(k_[0].split('/')[-1],k_[1:],tall[k_])
# moved verdicts between first two files
if len(sys.argv)>2:
    a_,b_=sys.argv[1],sys.argv[2]; mv={}
    cls=lambda v: v.split(':')[0]
    for key,vs in rows.items():
        if a_ in vs and b_ in vs and cls(vs[a_])!=cls(vs[b_]):
            mv[(key[1],key[2],cls(vs[a_]),cls(vs[b_]))]=mv.get((key[1],key[2],cls(vs[a_]),cls(vs[b_])),0)+1
    for k_ in sorted(mv): print('MOVED',k_,mv[k_])
