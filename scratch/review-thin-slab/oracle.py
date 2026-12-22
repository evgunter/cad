#!/usr/bin/env python3
"""Reviewer's own exact-rational oracle: reads PROBE V lines, computes
face-to-face part distances on the stored coordinates (midpoints for
intervals; widths reported)."""
import sys, re, itertools
from fractions import Fraction as F
from decimal import Decimal, getcontext
getcontext().prec = 60

def dot(a,b): return sum(x*y for x,y in zip(a,b))
def sub(a,b): return tuple(x-y for x,y in zip(a,b))
def add(a,b): return tuple(x+y for x,y in zip(a,b))
def mul(a,s): return tuple(x*s for x in a)
def cross(a,b): return (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0])
def clamp(x): return max(F(0), min(F(1), x))

def pt_seg2(p,a,b):
    ab=sub(b,a); L=dot(ab,ab)
    t = F(0) if L==0 else clamp(dot(sub(p,a),ab)/L)
    d=sub(p,add(a,mul(ab,t))); return dot(d,d)

def seg_seg2(p1,q1,p2,q2):
    # exact: min over endpoint-to-segment and interior critical point
    best=min(pt_seg2(p1,p2,q2),pt_seg2(q1,p2,q2),pt_seg2(p2,p1,q1),pt_seg2(q2,p1,q1))
    d1=sub(q1,p1); d2=sub(q2,p2); r=sub(p1,p2)
    a=dot(d1,d1); e=dot(d2,d2); b=dot(d1,d2); c=dot(d1,r); f=dot(d2,r)
    den=a*e-b*b
    if den!=0:
        s=(b*f-c*e)/den; t=(a*f-b*c)/den
        if 0<=s<=1 and 0<=t<=1:
            d=sub(add(p1,mul(d1,s)),add(p2,mul(d2,t))); best=min(best,dot(d,d))
    return best

def pt_tri2(p,a,b,c):
    n=cross(sub(b,a),sub(c,a)); nn=dot(n,n)
    best=min(pt_seg2(p,a,b),pt_seg2(p,b,c),pt_seg2(p,c,a))
    if nn!=0:
        t=dot(sub(p,a),n)/nn; q=sub(p,mul(n,t))
        # inside test
        def side(u,v): return dot(cross(sub(v,u),sub(q,u)),n)
        s=[side(a,b),side(b,c),side(c,a)]
        if all(x>=0 for x in s) or all(x<=0 for x in s):
            d=sub(p,q); best=min(best,dot(d,d))
    return best

def seg_tri2(p,q,a,b,c):
    best=min(pt_tri2(p,a,b,c),pt_tri2(q,a,b,c),seg_seg2(p,q,a,b),seg_seg2(p,q,b,c),seg_seg2(p,q,c,a))
    # crossing check
    n=cross(sub(b,a),sub(c,a)); sp=dot(sub(p,a),n); sq=dot(sub(q,a),n)
    if sp*sq<0:
        t=sp/(sp-sq); x=add(p,mul(sub(q,p),t))
        if pt_tri2(x,a,b,c)==0: return F(0)
    return best

def order_quad(vs, edges):
    # vs: vertex keys of the face; edges: set of frozenset body edges
    cyc=[vs[0]]
    while len(cyc)<len(vs):
        for v in vs:
            if v not in cyc and frozenset((cyc[-1],v)) in edges:
                cyc.append(v); break
        else: raise SystemExit("no cycle")
    return cyc

def seg_face2(p,q,quad):
    a,b,c,d=quad
    r1=min(seg_tri2(p,q,a,b,c),seg_tri2(p,q,a,c,d))
    r2=min(seg_tri2(p,q,a,b,d),seg_tri2(p,q,b,c,d))
    return r1,r2

def sqrtF(x):
    return (Decimal(x.numerator)/Decimal(x.denominator)).sqrt()

bodies={}; band=None
for line in open(sys.argv[1]):
    m=re.match(r'PROBE scalar (\S+) eps (\S+) k (\S+) zero (\S+) escalate (\S+)',line)
    if m: band=float(m.group(5)); scalar=m.group(1); continue
    if not line.startswith('PROBE V '): continue
    what,key,coords,faces=[s.strip() for s in line[len('PROBE V '):].split('|')]
    nums=re.findall(r'\(([^,]+), ([^)]+)\)',coords)
    lo=tuple(F(float(a)) for a,b in nums); hi=tuple(F(float(b)) for a,b in nums)
    bodies.setdefault((scalar,what),{})[key]=(lo,hi,faces.split(','))
B=F(band)
only=sys.argv[2] if len(sys.argv)>2 else None
for (scalar,what),vs in bodies.items():
    if only and only not in what: continue
    mid={k:tuple((l+h)/2 for l,h in zip(lo,hi)) for k,(lo,hi,_) in vs.items()}
    wid=max(float(h-l) for (lo,hi,_) in vs.values() for l,h in zip(lo,hi))
    faces={}
    for k,(_,_,fs) in vs.items():
        for f in fs: faces.setdefault(f,[]).append(k)
    edges=set()
    for a,b in itertools.combinations(vs,2):
        if len(set(vs[a][2])&set(vs[b][2]))==2: edges.add(frozenset((a,b)))
    quads={f:order_quad(ks,edges) for f,ks in faces.items()}
    print(f"== {scalar} {what}  (max coord width {wid:.3g}, band {band!r})")
    for fx,fy in itertools.combinations(sorted(faces),2):
        shared=set(faces[fx])&set(faces[fy])
        if len(shared)==1: continue
        out=[]
        for (x,y) in ((fx,fy),(fy,fx)):
            qy=[mid[k] for k in quads[y]]
            cx=quads[x]
            for i in range(4):
                a,b=cx[i],cx[(i+1)%4]
                if a in shared or b in shared: continue
                r1,r2=seg_face2(mid[a],mid[b],qy)
                for r in {r1,r2}:
                    rel=sqrtF(r)/sqrtF(B*B)-1
                    cmp='<' if r<B*B else ('=' if r==B*B else '>')
                    out.append((x,y,cmp,rel))
        tight=[o for o in out if abs(o[3])<Decimal('0.2')]
        for x,y,cmp,rel in tight:
            print(f"   part of {x} vs {y}: d {cmp} band, d/band-1 = {rel:+.3E}")
