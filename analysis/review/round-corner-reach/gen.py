import math,random
from orc import *
def outline(R):
    k=R.choice(['half','seg','pie','lens','rand','rand','rand','rand','bite'])
    if k=='half': return k,[(1,0,1.0),(-1,0,0)]
    if k=='seg': b=R.uniform(.25,1.8); return k,[(1,0,b),(-1,0,0)]
    if k=='pie': a=R.uniform(.7,4.6); return k,[(0,0,0),(1,0,math.tan(a/4)),(math.cos(a),math.sin(a),0)]
    if k=='lens': return k,[(1,0,R.uniform(.2,.9)),(-1,0,R.uniform(.2,.9))]
    if k=='bite': return k,[(-1,-1,0),(1,-1,0),(1,1,0),(.5,1,-R.uniform(.3,1.0)),(-.5,1,0),(-1,1,0)]
    n=R.randint(3,6); A=sorted(R.uniform(0,2*math.pi) for _ in range(n))
    return k,[(R.uniform(.6,1.5)*math.cos(a),R.uniform(.6,1.5)*math.sin(a),R.choice([0,0,R.uniform(.08,.8),-R.uniform(.05,.45)])) for a in A]
def scene(R):
    while True:
        k,V=outline(R); V=[tuple(round(c,6) for c in v) for v in V]
        if k=='half': V=[(1,0,1.0),(-1,0,0)]
        r=R.choice([.05,.1,.15,.2,.3,.4])*R.uniform(.8,1.2); verb=R.choice(['fillet','fillet','chamfer'])
        try:
            S,ch=chain(V,r); n=len(V); 
            T=[abs(cmath.phase(tang(S[i],complex(*V[i][:2]))/tang(S[i-1],complex(*V[i][:2])))) for i in range(n)]
            if min(T)<.15 or max(T)>2.95 or ch[0].area()<.2: continue
            if not any(S[i][0]=='c' or S[i-1][0]=='c' for i in range(n)): continue
            i=R.randrange(n); P=complex(*V[i][:2]); 
            c=P+cmath.rect(r*R.uniform(.05,2.4),R.uniform(0,2*math.pi)); w=R.choice([.002,.02,.1,.3])*R.uniform(.7,1.3)*(1 if R.random()<.5 else r)
            a=R.uniform(0,1.5); f=[c+cmath.rect(w/math.sqrt(2),a+math.pi/2*j) for j in range(4)]; foot=[(round(z.real,6),round(z.imag,6)) for z in f]
            kind=R.choice(['blind','blind','through','post','void']); t1=0.0 if kind in('through','post') else R.uniform(.02,.97)*r
            if min(ch[0].dist(complex(*p)+0) for p in foot)<.004 or margin(V,S,ch,foot,2*r,r,verb)[0]<.004: continue
            return dict(k=k,V=V,r=r,verb=verb,foot=foot,kind=kind,t1=t1,corner=i,pocket=R.random()<.25 and kind in('through','post'))
        except (ValueError,ZeroDivisionError): continue
