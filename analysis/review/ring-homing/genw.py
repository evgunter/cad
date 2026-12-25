"""genw.py <seed> <n> <out> <walls,comma> [ops] : scenes and their exact volumes"""
import random,sys,math,numpy as np
GX,GW=np.polynomial.legendre.leggauss(48)
def prof(k):
    n,_,v=k.partition(':'); b=float(v or .55)
    if n in('pipe','bored','boredturned'): return (lambda y:1.0),(lambda y:b),[(0,2)]
    if n=='cup': return (lambda y:1.0),(lambda y:0.0 if y<.3 else b),[(0,.3),(.3,2)]
    if n=='cone': return (lambda y:1.2-.15*y),(lambda y:.75-.15*y),[(0,2)]
    if n=='rod': return (lambda y:1.0),(lambda y:0.0),[(0,2)]
    if n=='apex': return (lambda y:1.2-.6*y),(lambda y:0.0),[(0,2)]
    if n=='ball': h=math.sqrt(1-b*b); return (lambda y:math.sqrt(max(0,1-(y-1)**2))),(lambda y:b),[(1-h,1+h)]
    if n=='sphere': return (lambda y:math.sqrt(max(0,1-(y-1)**2))),(lambda y:0.0),[(0,2)]
    if n=='torus': m=lambda y:math.sqrt(max(0,b*b-(y-1)**2)); return (lambda y:1+m(y)),(lambda y:1-m(y)),[(1-b,1+b)]
def F(r,x0,x1):
    if r<=0: return 0
    g=lambda x:.5*(x*math.sqrt(max(0,r*r-x*x))+r*r*math.asin(max(-1,min(1,x/r)))); c=lambda x:max(-r,min(r,x)); return g(c(x1))-g(c(x0))
def quad(f,a,b):   # endpoint-crowding substitution
    if b<=a: return 0
    s=0
    for x,w in zip(GX,GW): t=(x+1)*math.pi/2; s+=w*math.pi/2*f(a+(b-a)*(1-math.cos(t))/2)*(b-a)/2*math.sin(t)
    return s
def parse(t): k,v=t.split(':'); return k,[float(x) for x in v.split(',')]
def yr(t):
    k,v=parse(t)
    if k=='w': return v[2],v[3]
    return (v[3],v[4]) if k=='s' else (v[3]-v[1],v[3]+v[1])
def xr(t): k,v=parse(t); return (v[1],v[2]) if k=='s' else (v[2]-v[1],v[2]+v[1])
def reach(t): return parse(t)[1][-1]
def az(t): return parse(t)[1][0]
def shared(k,t):
    if t[0]=='w':
        R,B,bands=prof(k); _,v=parse(t); return sum(quad(lambda y:math.radians(v[1]-v[0])/2*(R(y)**2-B(y)**2),max(a,v[2]),min(b,v[3])) for a,b in bands if min(b,v[3])>max(a,v[2]))
    R,B,bands=prof(k); kk,v=parse(t); y0,y1=yr(t)
    def xs(y):
        if kk=='s': return v[1],v[2]
        d=math.sqrt(max(0,v[1]**2-(y-v[3])**2)); return v[2]-d,v[2]+d
    cuts=set()
    for a,b in bands: cuts|={a,b}
    for x in xr(t):   # where the wall's radius passes the slot's side
        for f in (R,B):
            Y=np.linspace(0,2,2001); g=[f(q)-abs(x) for q in Y]
            for i in range(2000):
                if g[i]*g[i+1]<0:
                    lo,hi=Y[i],Y[i+1]
                    for _ in range(50):
                        m=(lo+hi)/2
                        if (f(m)-abs(x))*g[i]>0: lo=m
                        else: hi=m
                    cuts.add(lo)
    s=0
    for a,b in bands:
        p=sorted({max(a,y0),min(b,y1)}|{c for c in cuts if max(a,y0)<c<min(b,y1)})
        if min(b,y1)<=max(a,y0): continue
        for u,w in zip(p,p[1:]): s+=quad(lambda y:F(R(y),*xs(y))-F(B(y),*xs(y)),u,w)
    return s*(2 if reach(t)>1.5 else 1)
def own(k):
    R,B,bands=prof(k); return sum(quad(lambda y:math.pi*(R(y)**2-B(y)**2),a,b) for a,b in bands)
def tv(t):
    k,v=parse(t)
    if k=='w': return 4.5*math.sin(math.radians(v[1]-v[0]))*(v[3]-v[2])
    L=4 if reach(t)>1.5 else 2; return ((v[2]-v[1])*(v[4]-v[3]) if k=='s' else math.pi*v[1]**2)*L
def inside(a,b,m=.02):
    if b[0]=='w':
        y=yr(a); Y=yr(b); _,v=parse(b)
        if not (Y[0]+m<=y[0] and y[1]<=Y[1]-m): return False
        if a[0]=='w': u=parse(a)[1]; A=(u[0],u[1])
        else:
            if reach(a)>1.5 or KB<.1 or max(map(abs,xr(a)))>=KB*.98: return False
            x=xr(a); A=(az(a)+math.degrees(math.asin(x[0]/KB)),az(a)+math.degrees(math.asin(x[1]/KB)))
        return any(v[0]+2<=A[0]+n*360 and A[1]+n*360<=v[1]-2 for n in (-1,0,1))
    if a[0]=='w': return False
    d=(az(a)-az(b))%360; fl=1
    if d==180: fl=-1
    elif d!=0: return False
    if reach(b)<1.5 and (d==180 or reach(a)>1.5): return False
    x=sorted(fl*q for q in xr(a)); X=xr(b); y=yr(a); Y=yr(b)
    if parse(b)[0]=='s': return X[0]+m<=x[0] and x[1]<=X[1]-m and Y[0]+m<=y[0] and y[1]<=Y[1]-m
    v=parse(b)[1]; return all(math.hypot(p-v[2],q-v[3])<v[1]-m for p in x for q in y)
def clear(k,a,b,m=.05):
    (p,q),(r,s)=yr(a),yr(b)
    if q+m<=r or s+m<=p: return True
    R,B,_=prof(k); lo=max(p,r); hi=min(q,s); bm=min(B(lo),B(hi),B((lo+hi)/2))
    if bm<.1 and not(a[0]==b[0]=='w'): return False
    def arcs(t):
        if t[0]=='w': u=parse(t)[1]; return [(u[0],u[1])]
        x=xr(t); 
        if max(map(abs,x))>=bm*.98: return None
        ra=[math.degrees(math.asin(q/w)) for q in x for w in (bm,max(R(lo),R(hi),R((lo+hi)/2)))]; c=[min(ra),max(ra)]; A=[(az(t)+c[0],az(t)+c[1])]
        if reach(t)>1.5: A.append((az(t)+180-c[1],az(t)+180-c[0]))
        return A
    X,Y=arcs(a),arcs(b)
    if X is None or Y is None: return False
    for u in X:
        for w in Y:
            for n in range(-3,4):
                if not(u[1]+3<=w[0]+360*n or w[1]+360*n+3<=u[0]): return False
    return True
if __name__=='__main__':
    Rn=random.Random(int(sys.argv[1])); r=Rn.choice; walls=sys.argv[4].split(','); ops=sys.argv[5] if len(sys.argv)>5 else 'D I U V E'
    XS=[-.3,-.2,-.15,-.1,-.05,0,.05,.1,.15,.2,.3]; YS=[.4,.5,.6,.7,.85,1.0,1.15,1.3,1.4,1.5,1.6]
    MODE=sys.argv[6] if len(sys.argv)>6 else 'sw'
    def tool(kd,big):
        if 'w' in MODE and ('s' not in MODE or Rn.random()<.45):
            c=r([0,0,0,10,-20,.2,30,180]) if big else r([0,20,45,-30,90,180,137,200,270]); d=r([20,40,60,90,100]) if big else r([6,10,20]); sh=r([0,0,.1,.2,-.13]) if big else 0
            y=sorted(Rn.sample(YS,2)) if big else [q:=r(YS[:-1]),q+r([.05,.1])]
            if big and Rn.random()<.15: y[1]=2.5
            return f"w:{c-d*(.5+sh):.6g},{c+d*(.5-sh):.6g},{y[0]:.6g},{y[1]:.6g}"
        a=r([0,0,0,1,4,-3,5,.5,2,180]) if big else r([0,0,1,4,8,45,90,90,137,180,200,270])
        rc=r([2,2,2,1]) if big else r([1,1,2])
        if kd=='torus' or kd.startswith('torus'): pass
        if 'p' in MODE and r([0,0,1]): 
            rho=r([.05,.1,.2,.3]) if big else r([.04,.05,.1]); x=r([0,0,0,.1,-.05]); return f"p:{a},{rho},{x},{r(YS)},{rc}"
        x=sorted(Rn.sample(XS,2)); y=sorted(Rn.sample(YS,2)) if big else [q:=r(YS[:-1]),q+r([.05,.1])]
        if big and Rn.random()<.15: y[1]=2.5
        if not big: x=[x[0],x[0]+r([.05,.1,.15])]
        return f"s:{a},{x[0]:.6g},{x[1]:.6g},{y[0]:.6g},{y[1]:.6g},{rc}"
    n=int(sys.argv[2]); S=open(sys.argv[3]+'.txt','w'); j=0; tries=0
    while j<n and tries<200000:
        tries+=1; k=r(walls); R,B,bands=prof(k); T=tool(k,True); H=[]; KB=min(B(y) for y in np.linspace(max(bands[0][0]+.05,.35 if k.startswith('cup') else 0),bands[-1][1]-.05,40))
        def fits(t):
            y=yr(t); x=0 if t[0]=='w' else max(map(abs,xr(t))); 
            return bands[0][0]+.04<=y[0] and y[1]<=bands[-1][1]-.04 and all(R(q)>x+.05 for q in (y[0],y[1],(y[0]+y[1])/2))
        if yr(T)[0]<bands[0][0]+.04 or (yr(T)[1]<2.2 and not fits(T)): continue
        if k.startswith('cup') and yr(T)[0]<.36: continue
        want=r([1,1,2,3])
        for _ in range(60):
            if len(H)>=want: break
            h=tool(k,False)
            if h[0]=='s' and False: continue
            if not fits(h) or (k.startswith('cup') and yr(h)[0]<.36): continue
            if any(not clear(k,h,g) for g in H): continue
            if inside(h,T) or clear(k,h,T): H.append(h)
        if not H: continue
        V=own(k)-sum(shared(k,h) for h in H); X=shared(k,T)-sum(shared(k,h) for h in H if inside(h,T)); t=tv(T)
        e={'D':V-X,'I':X,'J':X,'U':V+t-X,'V':V+t-X,'E':t-X}
        S.write(f"{k.replace(':','')}_{sys.argv[1]}-{j}; {k}; {'m' if Rn.random()<.12 else '0'}; {' '.join(H)}; {T}; {ops}; {V:.9f}; {' '.join('%s=%.9f'%(o,e[o]) for o in ops.split())}; {sum(inside(h,T) for h in H)}\n"); j+=1
    print(j)
