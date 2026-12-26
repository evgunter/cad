"""p3.py <seed> <n>: PR 11184's regions at a rounded corner written out in space, against what the ball takes. MUT: noread (planes stated unread), half (the ball half as big), nopatch"""
import sys,os,math,cmath,random,collections
import orc
from two import *
import two
MUT=os.environ.get('MUT','')
def secd(V,S,ch,d,up,sg=1):
    r=ch[-1].d; f=sect(V,S,ch,d); return f,Ex(f),r-d
def outlines(R):
    k=R.choice(['half','seg','lens','cres','horn','tear','x','x','x','x'])
    if k=='half': return [(1,0,1.0),(-1,0,0)]
    if k=='seg': return [(1,0,R.uniform(.05,3.5)),(-1,0,0)]
    if k=='lens': return [(1,0,R.uniform(.05,.99)),(-1,0,R.uniform(.05,.99))]
    if k=='cres': return [(1,0,R.uniform(.5,3.0)),(-1,0,-R.uniform(.05,2.0))]
    if k=='horn': b=R.uniform(.3,1.5); return [(1,0,b),(-1,0,-b*R.uniform(.2,.95)),(R.uniform(-.5,.8),R.uniform(.05,.5),R.choice([0,0,-R.uniform(.05,1.5)]))]
    if k=='tear': return [(1.2,0,0),(R.uniform(-.2,.3),R.uniform(.2,.8),R.uniform(.5,2.0)),(R.uniform(-.2,.3),-R.uniform(.2,.8),0)]
    return outl(R)
def one(sd):
    R=random.Random(sd); V=outlines(R); r=R.uniform(.01,.6); n=len(V); bad=[]
    try:
        S,ch=chain(V,r,24); T=[cmath.phase(tang(S[i],complex(*V[i][:2]))/tang(S[i-1],complex(*V[i][:2]))) for i in range(n)]
        if max(map(abs,T))>3.12 or ch[0].area()<.01: return None
    except (ValueError,ZeroDivisionError,OverflowError): return None
    up=[]
    for i in range(n):
        if T[i]<=1e-3 or not('c' in(S[i-1][0],S[i][0])): continue
        C=ch[-1].P[i]; ok=True; ft=[]
        for j,s in((i-1,S[i-1]),(i,S[i])):
            a,b,w=ch[0].piece(j%n)
            if w is None: ft.append(C-s[2]*1j*r); f=dot(C-a,s[2]); ok&=0<f<abs(b-a)
            else: g=(cmath.phase((C-s[1])/(a-s[1]))*s[3])%(2*math.pi); ok&=0<g<w; ft.append(C+(C-s[1])/abs(C-s[1])*s[3]*r)
        if ok: up.append((i,C,ft))
    if not up: return None
    E0=Ex(ch[0]); cnt=0
    B=[F for F in reach(V,S,r,ch)]
    for i,C,(fa,fb) in up:
        p=complex(*V[i][:2]); c=(C.real,C.imag,-r); pv=(p.real,p.imag,0.0); d3=lambda a,b:sum(x*y for x,y in zip(a,b)); sub=lambda a,b:tuple(x-y for x,y in zip(a,b))
        Fs={'top':(C.real,C.imag,0.0),'A':(fa.real,fa.imag,-r),'B':(fb.real,fb.imag,-r)}; planes=[]
        def hs(nv,ends):
            g=d3(nv,sub(pv,c)); sg=1 if g>=0 else -1; h=lambda y:-sg*d3(nv,sub(y,c))      # <=0 inside
            if MUT=='noread' or (h(pv)<=1e-12 and all(h(q)<=1e-12 for k,q in Fs.items() if k not in ends)): planes.append(h)
        hs(sub(c,pv),())
        for s,w,far in((S[i-1],'A',complex(*V[i-1][:2])),(S[i],'B',complex(*V[(i+1)%n][:2]))):
            if s[0]=='c': t=(C-s[1])*1j; hs((t.real,t.imag,0.0),('top',w))
            else:
                t=far-p
                if dot(t,C-p)>0: hs((t.real,t.imag,0.0),('top',w))
        hs((0,0,-1.0),('A','B'))
        rb=math.dist(pv,c)*(.5 if MUT=='half' else 1)
        near=[(nm,t) for nm,t in B if nm[0]!='turn' and nm[1] in((i-1)%n,i)]
        for _ in range(40):
            t=r*R.random(); d=dof(t,r,'fillet'); x=C+cmath.rect(r*R.uniform(0,3) if R.random()<.7 else abs(p-C)*R.uniform(.3,1.1),R.uniform(0,6.283)) if R.random()<.6 else p+(C-p)*R.random()+cmath.rect(r*R.uniform(0,.4),R.uniform(0,6.283))
            if E0.dist(x)<1e-7: continue
            f=sect(V,S,ch,d); D=Ex(f).dist(x); z=x-C; u=cmath.phase((fb-C)/(fa-C)); v=cmath.phase(z/(fa-C)) if z else 0
            insec=u*v>=0 and abs(v)<=abs(u) and abs(z)<=abs(p-C)+1e-9
            if insec: D=min(D,(r-d)-abs(z))
            if D>-1e-7 or abs(x-p)>4*r+abs(p-C): continue
            # which side's removal: only judge points this corner or its two rims take
            y=(x.real,x.imag,-t); okp=MUT!='nopatch' and math.dist(y,c)<=rb+1e-12 and all(h(y)<=1e-12 for h in planes)
            for s in(S[i-1],S[i]): okp=okp and (short(s,x)>=-1e-9 if short(s,C)>=0 else short(s,x)<=1e-9)
            okb=False
            for nm,tst in near:
                if not tst(x,d): continue
                if nm[0]=='line':
                    s=S[nm[1]]; st=dot(C-x,s[2]); 
                    if (nm[1]==i and st>1e-12) or (nm[1]==(i-1)%n and st<-1e-12): continue     # past the centre's station
                okb=True
            if not(okp or okb):
                # taken by another corner or side?
                if any(tst(x,d) for nm,tst in B if nm[0]=='turn' or nm[1] not in((i-1)%n,i)): continue
                if any(abs(x-c2)<=abs(complex(*V[j][:2])-c2)+r for j,c2,_ in up if j!=i): continue
                bad.append((i,x,round(t/r,3),round(-D,5)))
            cnt+=1
    return V,r,bad,cnt
if __name__=='__main__':
    from concurrent.futures import ProcessPoolExecutor as X
    a,n=map(int,sys.argv[1:3]); c=collections.Counter()
    with X(3) as x:
        for sd,q in zip(range(a,a+n),x.map(one,range(a,a+n),chunksize=100)):
            if q is None: c['skip']+=1; continue
            c['shapes']+=1; c['points']+=q[3]
            if q[2]: c['BAD']+=1; (c['BAD']<=6) and print(sd,[tuple(round(z,4) for z in v) for v in q[0]],round(q[1],4),len(q[2]),q[2][0])
    print(MUT,dict(c))
