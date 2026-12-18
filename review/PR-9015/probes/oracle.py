#!/usr/bin/env python3
"""Exact oracle for the reviewer's direct battery. Reads TSV rows, computes the
true depth (r - line-to-axis/centre distance) and true roots of the STORED
numbers with rationals + 60-digit mpmath, and judges each reading."""
import sys, struct
from fractions import Fraction as F
from mpmath import mp, mpf, sqrt
mp.dps = 60
def fx(h): return F(struct.unpack('>d', bytes.fromhex(h))[0])
def fl(h): return struct.unpack('>d', bytes.fromhex(h))[0]
def vec(s): return [fx(x) for x in s.split(',')]
def dot(a,b): return sum(x*y for x,y in zip(a,b))
def sub(a,b): return [x-y for x,y in zip(a,b)]
def cross(a,b): return [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
def M(fr): return mpf(fr.numerator)/mpf(fr.denominator)
K=10.0
def judge(row):
    fam,kind,eps,place,r_s,beta,big,k,q,d,c,a,rh,rname,t0,t1,verdict = row[:17]
    eps=float(eps); q=vec(q); d=vec(d); c=vec(c); a=vec(a); r=fx(rh)
    w0=sub(q,c)
    if kind=='wall':
        # |(w0 + d t) x a|^2 = r^2 |a|^2
        da=cross(d,a); wa=cross(w0,a); aa=dot(a,a)
        A=dot(da,da); B=dot(wa,da); C=dot(wa,wa)-r*r*aa
        scale=aa   # A t^2+2Bt+C in units of |a|^2 m^2
        # distance^2 of line from axis = (C' - B^2/A)/aa + r^2
        p2=(dot(wa,wa)-B*B/A)/aa
        speed2=A/aa/dot(d,d)  # sin^2 of angle to axis
    else:
        A=dot(d,d); B=dot(w0,d); C=dot(w0,w0)-r*r
        p2=dot(w0,w0)-B*B/A
        speed2=F(1)
    p=sqrt(M(p2)); depth=M(r)-p   # >0 crosses
    disc=B*B-A*C
    roots=None
    if disc>0:
        s=sqrt(M(disc)); roots=((-M(B)-s)/M(A), (-M(B)+s)/M(A))
    return dict(fam=fam,kind=kind,eps=eps,place=place,r=float(r),beta=float(beta),big=float(big),k=float(k),
                rname=rname,t0=fl(t0),t1=fl(t1),verdict=verdict,depth=depth,roots=roots,
                q=q,d=d,c=c,a=a,rr=r,sin2=speed2)
def resid(j,t):
    # exact distance of the line's point at f64 t from the quadric
    t=F(t); x=[qi+di*t for qi,di in zip(j['q'],j['d'])]; w=sub(x,j['c'])
    if j['kind']=='wall':
        wa=cross(w,j['a']); return sqrt(M(dot(wa,wa)/dot(j['a'],j['a'])))-M(j['rr'])
    return sqrt(M(dot(w,w)))-M(j['rr'])
def main():
    tallies={}; worst=[]
    for line in sys.stdin:
        row=line.rstrip('\n').split('\t')
        if len(row)<17 or row[0] not in('ray','door'): continue
        j=judge(row); eps=j['eps']; v=j['verdict']; depth=j['depth']
        key=(j['fam'],j['kind'],eps)
        t=tallies.setdefault(key,dict(n=0,wrong=0,wrong_strict=0,refused_out=0,refused_in=0,root_bad=0,maxres=0.0,maxterr=0.0,definite_in=0))
        t['n']+=1
        outside=abs(depth)>K*eps
        cls=None
        if j['fam']=='ray':
            if v.startswith('two'):
                if depth< -eps: cls='wrong'
                ts=[fl(x) for x in v[4:].split(',')]
                for tc,tt in zip(ts,j['roots'] or (None,None)):
                    res=abs(resid(j,tc)); t['maxres']=max(t['maxres'],float(res))
                    if tt is not None:
                        terr=abs(mpf(tc)-tt); t['maxterr']=max(t['maxterr'],float(terr))
                    if res>eps:
                        t['root_bad']+=1; worst.append(('ROOTOFF',float(res),row[:8],row[13],v))
            elif v=='miss':
                # a miss is right when depth<0; ALSO right if both true roots lie outside? no: the fn answers the infinite line
                if depth> eps: cls='wrong'
            elif v=='tangent':
                if outside: cls='wrong'
            elif v=='refused':
                t['refused_out' if outside else 'refused_in']+=1
            elif v=='parallel':
                pass
        else:
            # the door over the run [t0,t1]: count true roots strictly inside by more than K eps (metres along the line), and outside by more
            n=int(v[4]) if v.startswith('meet') else None
            if n is None:
                t['refused_out' if outside else 'refused_in']+=1
            else:
                lo,hi=j['t0'],j['t1']
                if j['roots'] is None: must=0; may=0
                else:
                    must=sum(1 for x in j['roots'] if lo+K*eps*1e3< x < hi-K*eps*1e3)
                    may=sum(1 for x in j['roots'] if lo-K*eps*1e3<= x <= hi+K*eps*1e3)
                if outside:
                    if depth<0 and n>0 and 'Touch' not in v: cls='wrong'
                    if depth<0 and 'Touch' in v: cls='wrong'
                    if depth>0 and (n<must or n>may): cls='wrong'
                    if depth>0 and 'Touch' in v: cls='wrong'
        if cls=='wrong':
            t['wrong']+=1
            if outside: t['wrong_strict']+=1
            worst.append(('WRONG',float(depth),row[:8],row[13],v[:90]))
        if not outside and (v.startswith('two') or v=='miss' or (v.startswith('meet') )): t['definite_in']+=1
    for key in sorted(tallies): print(key, tallies[key])
    for w in worst[:int(sys.argv[1]) if len(sys.argv)>1 else 40]: print(w)
    print('total flagged', len(worst))
main()
