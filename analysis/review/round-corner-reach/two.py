"""two.py <seed> <n>: the reach of PR 11308 written out in the plane, against what goes at each offset d"""
import sys,random,math,cmath,collections
sys.path[:0]=[__import__('os').path.dirname(__import__('os').path.abspath(__file__))]
from orc import *
class Ex:
    def __init__(o,f): o.f=f
    def dist(o,p):
        D=1e9; wn=0; f=o.f
        for i,s in enumerate(f.S):
            a,b,w=f.piece(i)
            if p==a or p==b: return 0
            wn+=cmath.phase((b-p)/(a-p))
            if w is None:
                t=((p-a)*s[2].conjugate()).real; D=min(D,abs(p-(a+s[2]*min(max(t,0),abs(b-a)))))
            else:
                c=s[1]; t=(cmath.phase((p-c)/(a-c))*s[3])%(2*math.pi) if p!=c else 0
                D=min(D,abs(abs(p-c)-s[2]) if t<=w else min(abs(p-a),abs(p-b)))
                if abs(p-c)<s[2] and ((b-a).conjugate()*(p-a)).imag*s[3]<0: wn+=2*math.pi*s[3]
        return D if wn>math.pi else -D
def outl(R):
    n=R.randint(2,6); A=sorted(R.uniform(0,2*math.pi) for _ in range(n)); m=R.random()
    B=lambda:R.choice([0,0,R.uniform(.05,1),R.uniform(1,5)*m,-R.uniform(.05,.9),-R.uniform(.9,3)*m])
    return [(R.uniform(.15,1.5)*math.cos(a),R.uniform(.15,1.5)*math.sin(a),B()) for a in A]
def second(a,b,v):
    c=cross(a,b); return max(c,key=lambda z:abs(z-v)) if len(c)>1 else None
dot=lambda a,b:(a.conjugate()*b).real
import os
CUT=float(os.environ.get('CUT','.98')); MUT=os.environ.get('MUT','')
def reach(V,S,r,ch):
    """list of (name, test(x,d))"""
    n=len(V); P=[complex(*v[:2]) for v in V]; out=[]; L=[]
    info=[]
    for i in range(n):
        p,a,b=P[i],S[i-1],S[i]                       # a comes in, b goes out
        ta,tb=-tang(a,p),tang(b,p)                    # ways out of the vertex
        na,nb=-ta*1j, tb*1j                            # inward normals
        lead=dot(ta,nb),dot(tb,na)
        pts=lead[0]>1e-12 and lead[1]>1e-12
        rnd=a[0]=='c' or b[0]=='c'
        rad=None
        if pts and rnd:
            rad=min(abs(P[i-1]-p),abs(P[(i+1)%n]-p)); w=second(a,b,p)
            if w is not None: rad=min(rad,abs(w-p))
        if MUT=='inf' and rad: rad=1e9
        if MUT=='noagain' and rad: rad=min(abs(P[i-1]-p),abs(P[(i+1)%n]-p))
        if MUT=='nofar' and rad: rad=abs(w-p) if w is not None else 1e9
        if MUT=='x1.3' and rad: rad*=1.3
        if MUT=='x1.02' and rad: rad*=1.02
        info.append((p,ta,tb,na,nb,pts,rnd,rad))
        if not pts and MUT!='noturn':
            far=max(abs(o.P[i]-p) for o in ch)+1e-9
            def t(x,d,p=p,ta=ta,tb=tb,a=a,b=b,far=far): return dot(x-p,ta)<=1e-9 and dot(x-p,tb)<=1e-9 and short(a,x)<d+1e-9 and short(b,x)<d+1e-9 and abs(x-p)<=far
            out.append((('turn',i),t))
    def near(i,s,x,sidept):
        p,ta,tb,na,nb,pts,rnd,rad=info[i]
        if not pts: return True
        g=short(s,x)
        if not rnd: return g>=-1e-9
        return g>=-1e-9 or abs(x-p)>rad-1e-9
    for i in range(n):
        s=S[i]; j=(i+1)%n; p,q=P[i],P[j]
        if s[0]=='l':
            def t(x,d,i=i,j=j,s=s,p=p,q=q):
                k=dot(x-p,s[2]); ln=dot(q-p,s[2])
                pi,pj=info[i],info[j]
                lo=0 if (pi[6] or not pi[5]) else -1e9
                hi=ln if (pj[6] or not pj[5]) else 1e9
                return lo-1e-9<=k<=hi+1e-9 and -1e-9<=short(s,x)<d+1e-9 and near(i,S[i-1],x,0) and near(j,S[j],x,0)
            out.append((('line',i),t))
        else:
            w=4*math.atan(abs(V[i][2])); N=max(1,math.ceil(w/(math.pi*CUT)-1e-12))
            for k in range(N):
                def t(x,d,k=k,N=N,w=w,i=i,j=j,s=s,p=p):
                    if x==s[1]: return True
                    a=(cmath.phase((x-s[1])/(p-s[1]))*s[3])%(2*math.pi)
                    if a>2*math.pi-1e-9: a=0
                    if not (w*k/N-1e-9<=a<=w*(k+1)/N+1e-9): return False
                    if not -1e-9<=short(s,x)<d+1e-9: return False
                    return (k>0 or near(i,S[i-1],x,0)) and (k<N-1 or near(j,S[j],x,0))
                out.append((('arc',i,k),t))
    return out
def short(s,x):
    """how far x lies in from the side's carrier"""
    return dot(x-s[1],s[2]*1j) if s[0]=='l' else s[3]*(s[2]-abs(x-s[1]))
def run(sd):
    R=random.Random(sd); V=outl(R); r=R.uniform(.01,.6)
    try:
        S,ch=chain(V,r,24); n=len(V)
        T=[abs(cmath.phase(tang(S[i],complex(*V[i][:2]))/tang(S[i-1],complex(*V[i][:2])))) for i in range(n)]
        if max(T)>3.05 or ch[0].area()<.01: return None
    except (ValueError,ZeroDivisionError,OverflowError): return None
    F=reach(V,S,r,ch); bad=[]; E0=Ex(ch[0])
    for _ in range(60):
        k=R.choice([len(ch)-1,R.randrange(1,len(ch))]); d=ch[k].d
        i=R.randrange(n); p=complex(*V[i][:2])
        if R.random()<.5: x=p+cmath.rect(d*R.uniform(0,3),R.uniform(0,2*math.pi))
        else:
            a,b,w=ch[0].piece(i); f=R.random(); s=S[i]
            x=a+(b-a)*f if w is None else s[1]+(a-s[1])*cmath.exp(1j*s[3]*w*f)
            x+=(s[2]*1j if w is None else (s[1]-x)/abs(s[1]-x)*s[3])*d*R.uniform(.0,1.05)
        if E0.dist(x)<1e-6 or Ex(ch[k]).dist(x)>-1e-6: continue
        if not any(t(x,d) for _,t in F): bad.append((x,d))
    return V,r,bad
if __name__=='__main__':
    from concurrent.futures import ProcessPoolExecutor as X
    a,n=map(int,sys.argv[1:3]); c=collections.Counter()
    with X(4) as x:
        for sd,q in zip(range(a,a+n),x.map(run,range(a,a+n),chunksize=200)):
            if q is None: c['skip']+=1; continue
            c['ok']+=1
            if q[2]: c['BAD']+=1; (c['BAD']<=12) and print(sd,[tuple(round(z,4) for z in v) for v in q[0]],round(q[1],4),len(q[2]),q[2][0])
    print(c)
