import os
"""scenes aimed at PR 11308's two new regions: a tiny bit where the other wall's carrier would have cut it off, or past both ends"""
import two
from two import *
def sceneb(R):
    while True:
        V=[tuple(round(z,6) for z in v) for v in outl(R)]; r=R.uniform(.03,.45); verb=R.choice(['fillet','chamfer']); n=len(V)
        if not any(v[2] for v in V) and R.random()<.8: continue
        try:
            S,ch=chain(V,r)
            T=[abs(cmath.phase(tang(S[i],complex(*V[i][:2]))/tang(S[i-1],complex(*V[i][:2])))) for i in range(n)]
            if max(T)>2.95 or min(T)<.12 or ch[0].area()<.1: continue
            I=[]
            for i in range(n):
                p,a,b=complex(*V[i][:2]),S[i-1],S[i]; ta,tb=-tang(a,p),tang(b,p)
                I.append((p,a,b,ta,tb,dot(ta,tb*1j)>0))
            E0=Ex(ch[0])
            for _ in range(300):
                i=R.randrange(n); a0,b0,w0=ch[0].piece(i); f=R.random(); s=S[i]; d=r*R.uniform(.05,.95); g=d*R.choice([R.uniform(.3,.97),R.uniform(.9,.97),R.uniform(1.03,1.12)])
                if R.random()<.5:
                    x=a0+(b0-a0)*f if w0 is None else s[1]+(a0-s[1])*cmath.exp(1j*s[3]*w0*f); x+=(s[2]*1j if w0 is None else (s[1]-x)/abs(s[1]-x)*s[3])*g
                else: x=I[i][0]+cmath.rect(r*R.uniform(.05,1.6),R.uniform(0,2*math.pi))
                if E0.dist(x)<.006: continue
                odd=False
                for j,(p,a,b,ta,tb,out) in enumerate(I):
                    if out and 'c' in(a[0],b[0]): odd|=(j in(i,(i+1)%n)) and (short(a,x)<0 or short(b,x)<0)
                    elif not out: odd|=dot(x-p,ta)<0 and dot(x-p,tb)<0 and abs(x-p)<2.5*r
                if not odd: continue
                t1=(r-d) if verb=='chamfer' else r-math.sqrt(max(0,r*r-(r-d)**2))
                if t1<.004 : continue
                a_=R.uniform(0,1.5); h=.0015; foot=[(round(z.real,6),round(z.imag,6)) for z in (x+cmath.rect(h,a_+math.pi/2*k) for k in range(4))]
                kind=R.choice(['blind','blind','void'])
                return dict(k='far',V=V,r=r,verb=verb,foot=foot,kind=kind,t1=t1,corner=i,pocket=False)
        except (ValueError,ZeroDivisionError,OverflowError): continue
def hair(R):
    """one corner within a hair of straight on, either way"""
    while True:
        B=lambda:R.choice([0,0,R.uniform(.05,.5),-R.uniform(.05,.5)]); b1,b2=B(),B(); dl=R.choice([-1,1])*10**R.uniform(-4,-.6); c1,c2=R.uniform(.15,1.2),R.uniform(.15,1.2)
        pr=-cmath.rect(c1,math.pi-2*math.atan(b1)); nx=cmath.rect(c2,math.pi+dl+2*math.atan(b2)); r=R.uniform(.03,.3); verb=R.choice(['fillet','chamfer'])
        V=[(pr.real,pr.imag,b1),(0.0,0.0,b2),(nx.real,nx.imag,0),(-1.5,-1.4,0),(1.5,-1.5,0)]; V=[tuple(round(z,9) for z in v) for v in V]
        try:
            S,ch=chain(V,r); E0=Ex(ch[0])
            if ch[0].area()<.1: continue
            for _ in range(200):
                d=r*R.uniform(.05,.95); g=R.choice([R.uniform(.3,.97),R.uniform(.9,.97),R.uniform(1.03,1.15)])*d; x=complex(R.uniform(-1.3,1.3)*r,0)
                x+=-1j*g + (0 if R.random()<.5 else 1j*R.uniform(-.1,.1)*r)
                t1=(r-d) if verb=='chamfer' else r-math.sqrt(max(0,r*r-(r-d)**2))
                if E0.dist(x)<.005 or t1<.004: continue
                a_=R.uniform(0,1.5); foot=[(round(z.real,6),round(z.imag,6)) for z in (x+cmath.rect(.0015,a_+math.pi/2*k) for k in range(4))]
                return dict(k='hair%+d'%round(math.log10(abs(dl))*math.copysign(1,dl)*-1),V=V,r=r,verb=verb,foot=foot,kind=R.choice(['blind','blind','void']),t1=t1,corner=1,pocket=False,dl=dl)
        except (ValueError,ZeroDivisionError,OverflowError): continue

def tanr(R):
    """an outline with a line that runs tangent into an arc beside a corner, and a bit beside a corner"""
    while True:
        V=outl(R); n=len(V); I=[i for i in range(n) if V[i][2]==0]
        if not I: continue
        i=R.choice(I); p,q=complex(*V[i][:2]),complex(*V[(i+1)%n][:2]); L=abs(q-p); f=R.uniform(.1,.9); q1=p+(q-p)*f; b=R.choice([-1,1])*R.uniform(.05,1.2)
        z=q1+cmath.rect(R.uniform(.1,1)*L,cmath.phase(q-p)+2*math.atan(b)); r=R.uniform(.03,.35); verb=R.choice(['fillet','chamfer'])
        W=V[:i+1]+[(q1.real,q1.imag,b,'t'),(z.real,z.imag,0 if R.random()<.6 else R.uniform(-.5,.5))]+(V[i+1:] if R.random()<.5 else V[i+2:])
        if R.random()<.5: W=[(-v[0],v[1])for v in W]; W=W[::-1]; continue
        V=W; n=len(V)
        if n<3: continue
        try:
            S,ch=chain(V,r); T=[abs(cmath.phase(tang(S[k],complex(*V[k][:2]))/tang(S[k-1],complex(*V[k][:2])))) for k in range(n) if len(V[k])<4]
            if max(T)>2.95 or min(T)<.1 or ch[0].area()<.1: continue
            E0=Ex(ch[0])
            for _ in range(100):
                k=R.choice([x for x in range(n) if len(V[x])<4]); d=r*R.uniform(.05,.95); x=complex(*V[k][:2])+cmath.rect(r*R.uniform(.03,2),R.uniform(0,2*math.pi)); t1=(r-d) if verb=='chamfer' else r-math.sqrt(max(0,r*r-(r-d)**2))
                if E0.dist(x)<.006 or t1<.004 or Ex(sect(V,S,ch,d)).dist(x)>.05: continue
                a_=R.uniform(0,1.5); foot=[(round(w.real,6),round(w.imag,6)) for w in (x+cmath.rect(.0015,a_+math.pi/2*j) for j in range(4))]
                return dict(k='tan',V=V,r=r,verb=verb,foot=foot,kind=R.choice(['blind','blind','void']),t1=t1,corner=k,pocket=False)
        except (ValueError,ZeroDivisionError,OverflowError): continue
def jog(R):
    """a long side, a short blunt one, and a next side that turns away; a bit in the long side's section run on past the short one"""
    while True:
        al=R.choice([R.uniform(.03,.3),R.uniform(.2,.9)]); s_=R.uniform(.04,.35); be=al-R.uniform(.1,1.6); r=R.uniform(.05,.4); verb=R.choice(['fillet','chamfer']); L3=R.uniform(.5,1.2)
        q=cmath.rect(s_,al); z=q+cmath.rect(L3,be); W=[complex(-1.3,1.2),complex(-1.2,0),0j,q,z,complex(z.real+R.uniform(-.1,.2),1.3)]; bl=R.choice([0,0,0,R.uniform(-.3,.3)])
        V=[(w.real,w.imag,0) for w in W]; V[3]=(q.real,q.imag,bl)
        if R.random()<.5: V=[(-x,y,V[(i-1)%6][2]*1.0) for i,(x,y,_) in enumerate(V)][::-1]
        V=[tuple(round(c,6) for c in v) for v in V]; mir=V[0][0]!=-1.3
        try:
            S,ch=chain(V,r); T=[abs(cmath.phase(tang(S[i],complex(*V[i][:2]))/tang(S[i-1],complex(*V[i][:2])))) for i in range(6)]
            if min(T)<.02 or ch[0].area()<.2: continue
            E0=Ex(ch[0])
            for _ in range(300):
                g=R.uniform(0,1.4*r+.1); x=q.real+g*R.uniform(.2,1); y=R.uniform(-.6*r,1.0*r); X_=complex(-x if V[2][0]>=0 and any(v[0]==1.3 for v in V) else x,y); d=r*R.uniform(.05,.95); t1=(r-d) if verb=='chamfer' else r-math.sqrt(max(0,r*r-(r-d)**2))
                if y>=d*.97 or E0.dist(X_)<.006 or t1<.004 or (os.environ.get('JOG')=='clear' and Ex(sect(V,S,ch,d)).dist(X_)<.004): continue
                a_=R.uniform(0,1.5); foot=[(round(w.real,6),round(w.imag,6)) for w in (X_+cmath.rect(.0015,a_+math.pi/2*j) for j in range(4))]
                return dict(k='jog',V=V,r=r,verb=verb,foot=foot,kind=R.choice(['void','void','blind']),t1=t1,corner=2,pocket=False)
        except (ValueError,ZeroDivisionError,OverflowError): continue
