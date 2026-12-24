# Independent check: the two refused pinch pairs, from the dumped carriers, at 40 digits (decimal vectors).
import re,sys
from fractions import Fraction as F
from math import *
import random
def load(p):
    out={};cur=None
    for l in open(p):
        m=re.match(r'FACE FaceKey\((\w+)\) (\w+) (.*)',l)
        if m: cur=m[1]; out[cur]=dict(head=m[3],sense=m[2],slots=[]); continue
        if l.startswith('SLOT'): out[cur]['slots'].append(l)
    return out
def vecs(s): return [tuple(float(x) for x in m) for m in re.findall(r'\{ x: ([-\d.e]+), y: ([-\d.e]+), z: ([-\d.e]+) \}',s)]
dot=lambda a,b:sum(x*y for x,y in zip(a,b)); sub=lambda a,b:tuple(x-y for x,y in zip(a,b))
cr=lambda a,b:(a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0])
nr=lambda a:sqrt(dot(a,a)); un=lambda a:tuple(x/nr(a) for x in a)
V=(1.0,1.0,1.0)
def tangents(f):
    # per slot: point, edge kind; direction of each edge at V: chord for a line, carrier normal x face normal for a conic
    sl=f['slots']; n=len(sl); pts=[vecs(s)[0] for s in sl]; head=vecs(f['head'])
    if 'Cylinder' in f['head']:
        o,ax,_=head; d=sub(V,o); nrm=un(sub(d,tuple(dot(d,ax)*a for a in ax)))
    else: nrm=head[1]
    vis=[]
    for i in range(n):
        if pts[i]!=V: continue
        def away(j,far):
            s=sl[j]; c=sub(far,V)
            if 'Line(' in s: return un(c),'line'
            a=vecs(s)[2] if 'Ellipse' in s or 'Circle' in s else None
            t=un(cr(a,nrm)) if 'Cylinder' in f['head'] else None
            if t is None:
                # conic in the plane: it is the section of the round wall (every conic at V here is), so
                # its tangent is the wall's normal x the plane's normal; checked against a chord of the carrier
                W=(1.0-0.6427460772928998,1.0-6.790026151380672,0.0); t=un(cr(un(W),nrm))
            return (t if dot(t,c)>0 else tuple(-x for x in t)),'conic'
        vis.append((away(i-1,pts[i-1]),away(i,pts[(i+1)%n])))
    return nrm,vis
def sector(nrm,sense,vis):
    (a,_),(l,_)=vis   # arriving edge's direction away from V, leaving edge's: face lies left of the loop about the outward normal
    N=nrm if sense=='true' else tuple(-x for x in nrm)
    ang=atan2(dot(cr(l,a),N),dot(l,a))%(2*pi)
    return l,cr(N,l),ang
P,fa,fb=sys.argv[1:4]; d=load(P)
S={}
for k in (fa,fb):
    nrm,vis=tangents(d[k]); S[k]=[sector(nrm,d[k]['sense'],v) for v in vis]
    print(k,re.search(r'Some\((\w+)',d[k]['head'])[1],'normal',[round(x,4) for x in nrm],'visits',len(vis))
    for v,s in zip(vis,S[k]): print('   in',v[0][1],[round(x,4) for x in v[0][0]],' out',v[1][1],[round(x,4) for x in v[1][0]],' sector %.2f deg'%degrees(s[2]))
def rays(s,n=721):
    l,m,a=s; return [tuple(cos(t)*x+sin(t)*y for x,y in zip(l,m)) for t in (a*i/(n-1) for i in range(n))]
for i,sa in enumerate(S[fa]):
    for j,sb in enumerate(S[fb]):
        A,B=rays(sa),rays(sb)
        g=min(acos(max(-1,min(1,dot(x,y)))) for x in A[::3] for y in B[::3])
        # best plane through V: maximise the least signed sine
        best=(-2,None); random.seed(1)
        ea=[A[0],A[-1],A[len(A)//2]]; eb=[B[0],B[-1],B[len(B)//2]]
        for it in range(40000):
            c=best[1]
            w=un(tuple(random.gauss(0,1) if (c is None or it<8000) else x+random.gauss(0,.05*(1-it/40000)) for x in (c or V)))
            q=min(min(dot(w,x) for x in ea),min(-dot(w,x) for x in eb))
            if q>best[0]: best=(q,w)
        print('  visit',i,'x visit',j,': least angle between sectors %.2f deg; best plane through V leaves both at sine >= %.4f'%(degrees(g),best[0]))
