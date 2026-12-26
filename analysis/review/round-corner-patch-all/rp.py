"""rp.py <seed> <n> <jobs> <out>: fillets of a rim with the uprights of its corners, a round side among them; a bit just in or just out of what goes.
The section at depth t is the outline moved in by d(t), each corner whose upright is asked for rounded at r-d(t) about the point r in."""
import sys,os
import run,orc,two
from run import *
from two import Ex,outl
from orc import *
from concurrent.futures import ProcessPoolExecutor as X
import cmath,random
import numpy as np
W0=7
BIG=os.environ.get('BIG')
def num(l): return float(re.search(r'-?[\d.]+(e-?\d+)?',str(l))[0])
class Sec:
    def __init__(o,V,S,ch,d,sg,up):
        r=ch[-1].d; o.f=sect(V,S,ch,d); o.sg=sg; o.rho=r-d; o.C={}; n=len(V); o.ex=Ex(o.f)
        for i in up:
            C=ch[-1].P[i]; T=[]
            for s in(S[i-1],S[i]):
                e=-sg*s[2]*1j if s[0]=='l' else (C-s[1])/abs(C-s[1])*s[3]*sg
                T.append(C+e*o.rho)
            o.C[i]=(C,T[0],T[1])
    def cut(o,i):
        """what the rounding takes off the sharp corner, as an area"""
        C,a,b=o.C[i]; P=o.f.P[i]; k=o.f.S; n=len(k); A=0
        for s,p,q in((k[i-1],a,P),(k[i],P,b)):
            A+=(p.conjugate()*q).imag/2
            if s[0]=='c':
                w=cmath.phase((q-s[1])/(p-s[1])); A+=s[2]**2*(w-math.sin(w))/2
        w=cmath.phase((b-C)/(a-C)) if o.rho>0 else 0
        A-=((a.conjugate()*b).imag/2+o.rho**2*(w-math.sin(w))/2); return A*o.sg
    def dist(o,x):
        D=o.sg*o.ex.dist(x)
        if o.rho<=0: return D
        for i_,(C,a,b) in o.C.items():
            z=(x-C)
            if z==0: continue
            u=cmath.phase((b-C)/(a-C)); v=cmath.phase(z/(a-C))
            if u*v>=0 and abs(v)<=abs(u) and abs(z)<=abs(o.f.P[i_]-C)+.02: D=min(D,o.rho-abs(z))
        return D
def sec(q,t):
    V,S,ch,sg,up,r=q; return Sec(V,S,ch,dof(min(t,r),r,'fillet'),sg,up)
def goes(q,H):
    V,S,ch,sg,up,r=q; x,w=np.polynomial.legendre.leggauss(28); A0=ch[0].area(); v=0
    for xi,wi in zip(x,w):
        a=math.pi/4*(xi+1); t=r*(1-math.cos(a)) if 0 else r*math.sin(a)*0+r*(1-math.cos(math.pi/2-a)) ; j=r*math.cos(a)       # t=r(1-sin a)
        s=sec(q,t); v+=wi*math.pi/4*j*(sg*(A0-s.f.area())+sum(s.cut(i) for i in up))
    s=sec(q,r); return float(v+(H-r)*sum(s.cut(i) for i in up))
def base_outline(R):
    if os.environ.get('PARTF'):
        j=lambda a:R.uniform(-a,a); b=lambda:R.choice([0,R.uniform(.1,1.0),-R.uniform(.1,.6)]); x=R.uniform(.2,.9)
        V=[(-1.2+j(.1),-1,0),(1.2+j(.1),-1,0),(1.1+j(.25),.2+j(.2),0),(x,.9+j(.3),0),(-x+j(.2),.9+j(.3),0),(-1.1+j(.25),.2+j(.2),0)]; k=R.choice([2,3,3,3,4]); V[k]=V[k][:2]+(R.choice([R.uniform(.15,1.0),-R.uniform(.1,.6)]),)
        if R.random()<.4: V[R.choice([2,3,4])]=V[3][:2]+(V[3][2],) if 0 else V[R.choice([k])]; 
        out=[]; [out.append(v) for v in V if v[:2] not in [q[:2] for q in out]]; return out
    if os.environ.get('HARD'):
        k=R.choice(['horn','horn','tear','cres','flat','flat','x'])
        if k=='horn': b=R.uniform(.4,1.4); return [(1,0,b),(-1,0,-b*R.uniform(.3,.9)),(R.uniform(-.5,.7),R.uniform(.08,.4),-R.uniform(.05,1.2) if R.random()<.5 else 0)]
        if k=='flat': b1,b2=R.uniform(.1,.6)*R.choice([1,1,-1]),R.uniform(.1,.6)*R.choice([1,1,-1]); dl=10**R.uniform(-2.7,-.8); p=-cmath.rect(R.uniform(.4,1.2),math.pi-2*math.atan(b1)); z=cmath.rect(R.uniform(.4,1.2),math.pi+dl+2*math.atan(b2)); return [(p.real,p.imag,b1),(0,0,b2),(z.real,z.imag,0),(-1.6,-1.6,0),(1.6,-1.6,0)]
        if k=='tear': return [(1.2,0,0),(R.uniform(-.2,.3),R.uniform(.3,.8),R.uniform(1.2,3.0)),(R.uniform(-.2,.3),-R.uniform(.3,.8),0)]
        if k=='cres': return [(1,0,R.uniform(1.0,3.0)),(-1,0,-R.uniform(.1,1.8))]
        return outl(R)
    k=R.choice(['half','seg','pie','lens','cres','horn','tear','rand','rand','rand','clip'])
    if k=='half': return [(1,0,1.0),(-1,0,0)]
    if k=='seg': return [(1,0,R.uniform(.2,2.2)),(-1,0,0)]
    if k=='pie': a=R.uniform(.7,4.6); return [(0,0,0),(1,0,math.tan(a/4)),(math.cos(a),math.sin(a),0)]
    if k=='lens': return [(1,0,R.uniform(.2,.95)),(-1,0,R.uniform(.2,.95))]
    if k=='cres': return [(1,0,R.uniform(1.0,2.0)),(-1,0,-R.uniform(.1,.7))]
    if k=='horn': b=R.uniform(.5,1.2); return [(1,0,b),(-1,0,-b*R.uniform(.3,.75)),(R.uniform(-.3,.6),R.uniform(.15,.35),0)]
    if k=='tear': return [(1.2,0,0),(R.uniform(-.2,.3),R.uniform(.4,.8),R.uniform(.8,2.0)),(R.uniform(-.2,.3),-R.uniform(.4,.8),0)]
    if k=='clip': c=R.uniform(.2,.6); return [(0,0,0),(2-c,0,R.choice([0,.1,.3])),(2,c,0),(2,2,R.choice([.3,.6,-.3])),(0,2,0)]
    return outl(R)
def scene(R):
    site=R.choice(['plate','plate','plate','floor','floor','mouth','foot']); sg=1 if site in('plate','floor') else -1
    while True:
        V=[tuple(round(z,6) for z in v) for v in base_outline(R)]; r=R.choice([R.uniform(.02,.12),R.uniform(.08,.4)]); n=len(V)
        orc.SG[0]=sg; orc.MASK[0]=None
        try:
            S0=carriers(V); part=(bool(os.environ.get('PARTF')) or R.random()<.3) and n>=4
            if part:
                k0=R.randrange(2,n); a0=R.randrange(n); e=(a0+k0-1)%n
                if V[a0-1][2] or V[a0][2] or V[e][2] or V[(e+1)%n][2]: continue
                mask=[(i-a0)%n<k0 for i in range(n)]
            else: mask=[True]*n
            T=[cmath.phase(tang(S0[i],complex(*V[i][:2]))/tang(S0[i-1],complex(*V[i][:2]))) for i in range(n)]
            if max(map(abs,T))>3.0 or min(map(abs,T))<(.001 if os.environ.get('HARD') else .01 if R.random()<.3 else .1): continue
            can=[i for i in range(n) if T[i]*sg>0 and mask[i] and mask[i-1]]; rnd=[i for i in can if V[i][2] or V[i-1][2]]
            if not rnd: continue
            up=sorted(can if R.random()<.6 else set(R.sample(can,R.randint(1,len(can))))|{R.choice(rnd)})
            orc.MASK[0]=mask if part else None
            S,ch=chain(V,r)
            if ch[0].area()<.1: continue
            q=(V,S,ch,sg,up,r); E0=Ex(ch[0]); H=1.0; c=None
            # every rounded corner's tangent points stand on their sides
            for i in up:
                C=ch[-1].P[i]
                for j,s in((i-1,S[i-1]),(i,S[i])):
                    a,b,w=ch[0].piece(j%n); 
                    if w is None: f=dot(C-a,s[2]); ok=0<f<abs(b-a)
                    else: g=(cmath.phase((C-s[1])/(a-s[1]))*s[3])%(2*math.pi); ok=0<g<w
                    if not ok: raise ValueError('foot')
            for _ in range(400):
                i=R.choice(up); C=ch[-1].P[i]; x=(C+cmath.rect(r*R.uniform(.5,2.5),R.uniform(0,6.283))) if R.random()<.8 else complex(R.uniform(-1.5,2),R.uniform(-1.5,2))
                kind=R.choice(['void','void','blind','dimple','post']) if site in('plate','mouth') else 'float'
                if BIG and site in('plate','mouth'): kind=R.choice(['dimple','post','void','blind'])
                if BIG and kind in('dimple','post'): t=0.0
                t=0.0 if kind in('dimple','post') else r*R.choice([R.uniform(.02,1),R.uniform(.02,1),R.uniform(1,1.8)])
                if kind not in('dimple','post') and (t<.004 or t>.7): continue
                if sg*E0.dist(x)<.006: continue
                sc=sec(q,t); a_=R.uniform(0,1.5); hw=R.uniform(.01,.12) if BIG else .0015; foot=[x+cmath.rect(hw,a_+math.pi/2*j) for j in range(4)]; D=min(sc.dist(foot[j-1]+(foot[j]-foot[j-1])*u_/12) for j in range(4) for u_ in range(12)) if BIG else min(sc.dist(p) for p in foot+[(foot[j]+foot[j-1])/2 for j in range(4)])
                if BIG and min(sg*E0.dist(foot[j-1]+(foot[j]-foot[j-1])*u_/12) for j in range(4) for u_ in range(12))<.006: continue
                if abs(D)>.05 or (abs(D)>.02 and R.random()<.7) or (BIG and D<.002 and R.random()<.85): continue
                return dict(site=site,V=V,r=r,up=up,mask=mask,part=part,kind=kind,t1=t,foot=[(round(z.real,6),round(z.imag,6)) for z in foot],T=[round(z,4) for z in T]),q,D
        except (ValueError,ZeroDivisionError,OverflowError): continue
dot=lambda a,b:(a.conjugate()*b).real
def make(doc,s,feat):
    site=s['site']; big=[(-W0,-W0),(W0,-W0),(W0,W0),(-W0,W0)]; o=prof(doc,s['V'])
    if site=='plate': b=doc.insert(Node.extrude(o,L(1.0)))
    elif site=='floor': h=poly(doc,big,2.0); b=sub(doc,h,at(doc,doc.insert(Node.extrude(o,L(2.0))),h,z=1.0))
    elif site=='mouth': h=poly(doc,big,1.0); b=sub(doc,h,at(doc,doc.insert(Node.extrude(o,L(3.0))),h,z=-1.0))
    else: h=poly(doc,big,1.0); b=doc.insert(Node.union([h,at(doc,doc.insert(Node.extrude(o,L(1.5))),h,z=.5)]))
    if feat:
        f=s['foot']; t=s['t1']; k=s['kind']
        if k=='float': b=doc.insert(Node.union([b,at(doc,poly(doc,f,.003),b,z=1+t)]))
        elif k=='void': b=sub(doc,b,at(doc,poly(doc,f,.003),b,z=1-t-.003))
        elif k=='blind': b=sub(doc,b,at(doc,poly(doc,f,2-t),b,z=-1))
        elif k=='dimple': b=sub(doc,b,at(doc,poly(doc,f,3.5),b,z=.99 if not BIG else .75))
        else: b=doc.insert(Node.union([b,at(doc,poly(doc,f,.3),b,z=.9)]))
    return b
def edges(ev,b,s):
    """{('side',i)|('up',i): name} by the frames, on the body in place"""
    out={}; V=s['V']; S=carriers(V); n=len(V)
    al=list(ev.all_edges(b))
    for j,e in enumerate(al):
        try: f=ev.edge_frame(b,e)
        except Exception: continue
        o=[num(c) for c in f.origin]; a=f.axis; z=complex(o[0],o[1])
        if f.u_ref is None and abs(a[2])>.999:
            for i in range(n):
                if abs(z-complex(*V[i][:2]))<1e-7: out[('up',i)]=j
        elif abs(o[2]-1)<1e-9:
            for i in range(n):
                sd=S[i]
                if sd[0]=='l' and f.u_ref is None and abs(a[2])<1e-9 and abs((sd[2].conjugate()*(z-sd[1])).imag)<1e-7 and abs((sd[2].conjugate()*complex(a[0],a[1])).imag)<1e-7:
                    p,q=complex(*V[i][:2]),complex(*V[(i+1)%n][:2]); g=dot(z-p,sd[2])
                    if -1e-7<=g<=abs(q-p)+1e-7: out[('side',i)]=j
                if sd[0]=='c' and f.u_ref is not None and abs(a[2])>.999 and abs(z-sd[1])<1e-7:
                    u=complex(f.u_ref[0],f.u_ref[1]); m_=[i2 for i2 in range(n) if S[i2][0]=='c' and abs(S[i2][1]-sd[1])<1e-7]
                    if len(m_)==1: out[('side',i)]=j
                    elif i==m_[0]:
                        k_=[i2 for i2 in m_ if ('side',i2) not in out]
                        if k_: out[('side',k_[0])]=j
    return out,al
def pose_(s):
    R=random.Random(s['seed']*7+1); g=lambda:tuple(R.gauss(0,1) for _ in range(3)); return ((R.uniform(-3,3),R.uniform(-3,3),R.uniform(-3,3)),g(),g())
def go(s,feat,extra=None):
    doc=Doc(); b=make(doc,s,feat); ev=evaluate(doc); B=ev.value(b).body(); B.validate(); E,al=edges(ev,b,s)
    want=[('side',i) for i in range(len(s['V'])) if s['mask'][i]]+[('up',i) for i in s['up']]
    if any(w not in E for w in want): return 'EDGES',str([w for w in want if w not in E]),None
    ids=[E[w] for w in want]; random.Random(s['seed']).shuffle(ids)
    if s.get('pose'): b=doc.place(b,doc.world,Placed.unmated(placing.moves(doc,placing.axes_at(*pose_(s))))); ev=evaluate(doc); B=ev.value(b).body(); al=list(ev.all_edges(b))
    v0=vol(B); n=doc.insert(Node.fillet(b,L(s['r']),[al[i] for i in ids])); ev=evaluate(doc)
    try: O=ev.value(n).body()
    except Exception as e: return 'REF',re.sub(r'^\w+ \w+ failed: ','',str(e)),None
    try: O.validate(); O.validate_geometric()
    except Exception as e: return 'INVALID',str(e)[:260],None
    q=meshcheck(O,.02,''); 
    if extra is not None: extra.append((doc,n,ev,O))
    pm=''
    try: O.validate_pseudomanifold()
    except Exception as e: pm=' PM '+str(e)[:120]
    return 'OK',vol(O)-v0,('ok' if q!='OPEN' and not any(q[1:]) else str(q))+pm
def job(sd):
    R=random.Random(sd); s,q,D=scene(R); s['seed']=sd; s['pose']=R.random()<.5; H=1.5-.5 if s['site']!='foot' else 1.0
    j='clear' if D>.002 else 'crosses' if D<-.002 else 'near'
    try:
        T=goes(q,1.0)*(-1 if s['site'] in('plate','mouth') else 1); base=go(s,False)
        if base[0]!='OK': return s,j,D,'BASE '+base[0]+' '+str(base[1])[:260],T
        if abs(base[1]-T)>1e-6 or base[2]!='ok': return s,j,D,'BASEVOL %.8f %.8f %s'%(base[1],T,base[2]),T
        w=go(s,True)
        if w[0]!='OK': return s,j,D,w[0]+' '+str(w[1])[:330],T
        return s,j,D,('OK' if abs(w[1]-T)<1e-6 else 'VOL %.8f %.8f'%(w[1],T))+('' if w[2]=='ok' else ' MESH '+w[2]),T
    except Exception as e: return s,'?',0,'EXC '+type(e).__name__+' '+str(e)[:260],0
if __name__=='__main__':
    a,n,j=map(int,sys.argv[1:4])
    with X(j) as x, open(sys.argv[4],'w') as f:
        for q in x.map(job,range(a,a+n)): f.write(repr(q)+'\n'); f.flush()
