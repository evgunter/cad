"""Oracle: what a rolling ball (or a chamfer) takes round a whole top rim, from the outline alone.
Outline: [(x,y,bulge)], counterclockwise. At depth t under the top the rounded solid's section is the outline with
every side moved in by d(t) and neighbours met at the crossing that grows out of their corner."""
import math,cmath,random
def carriers(V):
    """each side: ('l',p,u) or ('c',centre,R,sg): sg=+1 where the arc bulges out of the material (ccw)."""
    out=[]; n=len(V)
    for i,(x,y,b) in enumerate(v[:3] for v in V):
        p=complex(x,y); q=complex(*V[(i+1)%n][:2]); c=q-p
        if b==0: out.append(('l',p,c/abs(c)))
        else:
            m=(p+q)/2; h=(1-b*b)/(4*b); cen=m+c*1j*h      # bulge: ccw positive, centre left of the chord for |b|<1
            out.append(('c',cen,abs(p-cen),1 if b>0 else -1))
    return out
def off(s,d): return ('l',s[1]+s[2]*1j*d,s[2]) if s[0]=='l' else ('c',s[1],s[2]-s[3]*d,s[3])
def cross(a,b):
    if a[0]=='l' and b[0]=='l':
        k=(a[2].conjugate()*b[2]).imag
        if abs(k)<1e-9: return []
        return [a[1]+a[2]*((b[1]-a[1]).conjugate()*b[2]).imag/k]
    if a[0]=='c' and b[0]=='l': a,b=b,a
    if a[0]=='l':
        w=(b[1]-a[1])*a[2].conjugate(); D=b[2]**2-w.imag**2
        return [] if D<0 or b[2]<=0 else [a[1]+a[2]*(w.real+e*math.sqrt(D)) for e in(-1,1)]
    v=b[1]-a[1]; L=abs(v)
    if L<1e-12 or a[2]<=0 or b[2]<=0: return []
    x=(L*L+a[2]**2-b[2]**2)/(2*L); D=a[2]**2-x*x
    return [] if D<0 else [a[1]+v/L*complex(x,e*math.sqrt(D)) for e in(-1,1)]
def tang(s,p): return s[2] if s[0]=='l' else (p-s[1])/abs(p-s[1])*1j*s[3]
MASK=[None]      # which sides are blended; None: all
SG=[1]           # -1: the face lies outside the outline
class Off:
    """the outline moved in by d, or None where a side is gone or two corners' crossings part"""
    def __init__(o,V,S,d,prev=None):
        o.S=[off(s,SG[0]*d if MASK[0] is None or MASK[0][i] else 0.0) for i,s in enumerate(S)]; n=len(S); P=[]
        for i in range(n):
            at=prev.P[i] if prev else complex(*V[i][:2]); v_=complex(*V[i][:2])
            if (len(V[i])>3 and V[i][3]=='t'): P.append(v_+tang(S[i],v_)*1j*SG[0]*(d if MASK[0] is None or MASK[0][i] else 0.0)); continue
            c=cross(o.S[i-1],o.S[i])
            if not c: raise ValueError('part')
            P.append(min(c,key=lambda z:abs(z-at)))
        o.P=P; o.d=d
        for i,s in enumerate(o.S):
            a,b=P[i],P[(i+1)%n]
            if s[0]=='l':
                if ((b-a)*s[2].conjugate()).real<=1e-9: raise ValueError('gone')
            else:
                w=cmath.phase((b-s[1])/(a-s[1]))*s[3]; w0=o.sweep0(V,i); w=w%(2*math.pi)
                if w<1e-9 or abs(w-w0)>math.pi*.9 : raise ValueError('gone')
    def sweep0(o,V,i): return 4*math.atan(abs(V[i][2]))
    def piece(o,i):
        s=o.S[i]; a,b=o.P[i],o.P[(i+1)%len(o.P)]
        if s[0]=='l': return a,b,None
        return a,b,(cmath.phase((b-s[1])/(a-s[1]))*s[3])%(2*math.pi)
    def area(o):
        A=0
        for i,s in enumerate(o.S):
            a,b,w=o.piece(i); A+=(a.conjugate()*b).imag/2
            if w is not None: A+=s[3]*s[2]**2*(w-math.sin(w))/2
        return A
    def dist(o,p):
        """distance to the boundary, positive inside"""
        D=1e9; wn=0
        for i,s in enumerate(o.S):
            a,b,w=o.piece(i)
            if w is None:
                t=((p-a)*s[2].conjugate()).real; L=abs(b-a); D=min(D,abs(p-(a+s[2]*min(max(t,0),L)))); wn+=cmath.phase((b-p)/(a-p))
            else:
                t=(cmath.phase((p-s[1])/(a-s[1]))*s[3])%(2*math.pi) if p!=s[1] else 0
                D=min(D,abs(abs(p-s[1])-s[2]) if t<=w else min(abs(p-a),abs(p-b)))
                k=max(8,int(w*40)); q=a
                for j in range(1,k+1):
                    z=s[1]+(a-s[1])*cmath.exp(1j*s[3]*w*j/k); 
                    if z!=p and q!=p: wn+=cmath.phase((z-p)/(q-p))
                    q=z
        return D if wn>math.pi else -D
def simple(o,k=24):
    pts=[]
    for i,s in enumerate(o.S):
        a,b,w=o.piece(i)
        pts+= [a+(b-a)*j/6 for j in range(6)] if w is None else [s[1]+(a-s[1])*cmath.exp(1j*s[3]*w*j/k) for j in range(k)]
    n=len(pts); X=lambda a,b:(a.conjugate()*b).imag
    for i in range(n):
        a,b=pts[i],pts[(i+1)%n]
        for j in range(i+2,n):
            if i==0 and j==n-1: continue
            c,e=pts[j],pts[(j+1)%n]
            if X(b-a,c-a)*X(b-a,e-a)<0 and X(e-c,a-c)*X(e-c,b-c)<0: return False
    return True
def dof(t,r,verb): return max(0.0,r-t) if verb=='chamfer' else (0.0 if t>=r else r-math.sqrt(max(0,r*r-(r-t)**2)))
def chain(V,r,k=40):
    """offsets 0..r, each crossing followed from the last; ValueError past the size that exists"""
    S=carriers(V); out=[Off(V,S,0.0)]
    for i in range(1,k+1): out.append(Off(V,S,r*i/k,out[-1]))
    if not all(simple(o) for o in(out[0],out[k//2],out[-1])): raise ValueError('self')
    return S,out
def sect(V,S,ch,d):
    r=ch[-1].d; i=min(len(ch)-1,int(d/r*(len(ch)-1))); return Off(V,S,d,ch[i])
def taken(V,S,ch,r,verb,n=24):
    """volume between the walls and the bands"""
    import numpy as np
    x,w=np.polynomial.legendre.leggauss(n); A0=ch[0].area(); v=0
    for xi,wi in zip(x,w):
        if verb=='chamfer': t=r*(xi+1)/2; v+=wi*r/2*(A0-sect(V,S,ch,r-t).area())
        else:
            a=math.pi/4*(xi+1); v+=wi*math.pi/4*r*math.sin(a)*(A0-sect(V,S,ch,r*(1-math.sin(a))).area()) if False else wi*math.pi/4*r*math.sin(a)*(A0-sect(V,S,ch,r-r*math.sin(a)).area())
    return float(v)
def margin(V,S,ch,foot,t1,r,verb):
    """(least, greatest) distance of the footprint inside the section at depth t1: >0 clear, greatest<0 swallowed there"""
    o=sect(V,S,ch,dof(t1,r,verb)); n=len(foot); D=[]
    for i in range(n):
        a,b=complex(*foot[i]),complex(*foot[(i+1)%n]); k=max(2,int(abs(b-a)/r*12))
        D+=[o.dist(a+(b-a)*j/k) for j in range(k)]
    if any(o.dist(p)>0 for p in ()): pass
    # a crossing of the boundary inside a footprint whose edge is all outside, or a corner of the section inside it
    ins=lambda p:sum(cmath.phase((complex(*foot[(i+1)%n])-p)/(complex(*foot[i])-p)) for i in range(n))>math.pi
    if any(ins(p) for p in o.P): D.append(-1e-1*r); D.append(1e-1*r)
    return min(D),max(D)
