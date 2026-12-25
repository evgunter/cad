from t1 import *
from n1 import col,az
from t3 import mesh_half
from s2 import splitter
import random
"""Chains: a wall and rings, then two more operations, then a split, each step
checked by volume and by 'a name that says whole is whole'; and a pattern."""
scenes={}
def chain(name,mk):
    def g():
        d=Doc(); steps=mk(d)      # [(op,a,b)] built lazily: mk returns list of (op,node,a,b,xnode)
        ev=evaluate(d); out={}
        def V(n):
            if not ev.succeeded(n): return None
            try: b=ev.value(n).body()
            except Exception: return 0.
            return 0. if b is None else float(repr(b.mass_properties(Settle.resolution(1e-5*m).within(65536.)).met().volume))
        for i,(op,n,a,b,x) in enumerate(steps):
            if op=='P':
                if not (ev.succeeded(a) and ev.succeeded(n)): out[i]=op+' ERR'; continue
                sp=ev.value(n).split(); w=mesh_of(ev,a); hv=[mesh_half(ev,n,p) if sp[p] is not None else {} for p in(0,1)]
                hs=[whole_names(w,h) for h in hv]
                # the same bare name in both halves: neither is the whole
                import json as J
                bare=[{k for k in h if len(J.loads(k)['path'])==1 and 'From' in J.loads(k)['path'][0] and J.loads(k)['kind']=='Edge'} for h in hv]
                vs=[0. if b_ is None else float(repr(b_.mass_properties(Settle.resolution(1e-5*m).within(65536.)).met().volume)) for b_ in sp]
                out[i]=dict(op='P',sh=[h for h in hs if h[0] or h[1]],twice=len(bare[0]&bare[1]),dv=sum(vs)-V(a)); continue
            if not (ev.succeeded(a) and ev.succeeded(b)): out[i]=op+' upstream'; continue
            if not ev.succeeded(n):
                try: ev.value(n)
                except Exception as e: out[i]=op+' ERR '+tidy(e)[-150:]
                continue
            bd=ev.value(n).body()
            if bd is None: out[i]='empty'; continue
            try: bd.validate(); ok=''
            except Exception as e: ok=tidy(e)
            ns=mesh_of(ev,n); sh=whole_names({**mesh_of(ev,a),**mesh_of(ev,b)},ns)
            va,vb,vx,vn=V(a),V(b),V(x),V(n)
            want=None if None in(va,vb,vx) else {'U':va+vb-vx,'S':va-vx}[op]
            out[i]=dict(op=op,f=len(ev.all_faces(n)),e=len(ev.all_edges(n)),tied=sum(len(v)>1 for v in ns.values()),**({'bad':ok} if ok else {}),**({'sh':sh} if sh[0] or sh[1] else {}),dv=None if want is None else round(vn-want,8))
        return out
    scenes[name]=g
def step(d,op,a,b): return (op,{'U':U,'S':S}[op](d,a,b),a,b,X(d,a,b))
def rnd(seed):
    def mk(d):
        q=random.Random(seed); u=lambda a,b:round(q.uniform(a,b),3); st=[]
        c=q.choice(['cyl','col2','cup','ring'])
        if c=='cyl': w=cyl(d,1,2)
        elif c=='col2': w=U(d,rev(d,[(0,0),(1,0),(1,1),(0,1)],axes_at((0,0,0),(1,0,0),(0,0,1))),rev(d,[(0,0),(1,0),(1,1),(0,1)],axes_at((0,0,1),(math.cos(u(0,6)),math.sin(1),0),(0,0,1))))
        elif c=='cup': w=S(d,cyl(d,1,2),cyl(d,.75,3,slid(0,0,.3)))
        else: w=ring(d,1,.3,0,rot(u(0,360),(0,0,1)))
        def rg():
            a=u(0,360)
            f=q.choice([lambda:UP(u(.6,1.15),u(.4,1.7),q.choice([0,u(0,360),180])),lambda:rot(u(0,360),(u(.7,1.2),u(-.2,.2),u(.4,1.6)))])()
            return ring(d,u(.4,.7),u(.08,.22),0,f)
        s=step(d,'U',w,rg()); st.append(s)
        for i in range(q.choice([2,3])):
            k=q.choice(['ring','box','box','box2','cyl'])
            t=rg() if k=='ring' else cyl(d,u(.1,.5),4,axes_at((u(-1,1.4),u(-.6,.6),-1),(1,0,0),(0,1,0))) if k=='cyl' else box(d,(x0:=u(-.5,1.5),x0+u(.2,1.5)),(y0:=u(-1.2,.7),y0+u(.2,1.5)),(z0:=u(0,1.7),z0+u(.2,1.5)))
            s=step(d,q.choice('SSU'),s[1],t); st.append(s)
        a=u(0,3.1); st.append(('P',splitter(d,s[1],(u(.2,1.2),0,u(.5,1.5)),(math.cos(a),0,math.sin(a)),(0,1,0)),s[1],None,None))
        return st
    return mk
for i in range(70): chain(f'rnd_{i}',rnd(5000+i))
def pat(name,mk):
    def g():
        d=Doc(); f,n,extra=mk(d); ev=evaluate(d); out={}
        for q,k in {'u':n,**extra}.items():
            if not ev.succeeded(k):
                try: ev.value(k)
                except Exception as e: out[q]='ERR '+tidy(e)[-250:]; continue
            if ev.value(k).kind=='family':
                out[q]=[len(mm.bodies()) for _,mm in ev.value(k).members()]; continue
            ns=mesh_of(ev,k); out[q]=(len(ev.all_faces(k)),len(ev.all_edges(k)),sum(len(v)>1 for v in ns.values()),repr(ev.value(k).body().mass_properties(Settle.resolution(1e-5*m).within(65536.)).met().volume)[:14],hashlib.md5(re.sub(r'\d+:[0-9a-f]{16}','H','|'.join(sorted(ns))).encode()).hexdigest()[:6])
        return out
    scenes[name]=g
for s in (0,40):
    def mk(d,s=s):
        r=ring(d,.4,.1,0,UP(1,.6,s))
        fam=d.linear_pattern(3,r,d.world,[('z',L(.9))])
        w=cyl(d,1,3.2); a=d.insert(Node.union([w,*[fam[i] for i in range(3)]])); b=d.insert(Node.subtract(w,[fam[i] for i in range(3)]))
        c=S(d,a,box(d,(1.2,1.6),(-.5,.5),(-1,4))); one=U(d,w,r); fam2=d.linear_pattern(2,one,d.world,[('y',L(2.5))]); z=d.insert(Node.union([fam2[0],fam2[1]])); zz=S(d,z,box(d,(1.2,1.6),(-.5,3.5),(-1,4)))
        return fam,a,dict(sub=b,cutu=c,two=z,twocut=zz)
    pat(f'pat_s{s}',mk)
