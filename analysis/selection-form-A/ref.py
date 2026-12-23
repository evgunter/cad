import sys,re,math
from flint import arb,acb,acb_poly,arb_poly,ctx
from multiprocessing import Pool
ctx.prec=600
def rt(x):
    m=x.real.mid() if hasattr(x,'real') else x.mid()
    return m.sqrt() if float(m)>0 else arb(0)
def dot(a,b): return a[0]*b[0]+a[1]*b[1]+a[2]*b[2]
def cr(a,b): return [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
def nz(a): n=dot(a,a).sqrt(); return [x/n for x in a]
I=acb(0,1)
class T: # laurent in z, dict k->acb
    def __init__(s,d): s.d=d
    def __add__(s,o): return T({k:s.d.get(k,acb(0))+o.d.get(k,acb(0)) for k in set(s.d)|set(o.d)})
    def scale(s,c): return T({k:v*c for k,v in s.d.items()})
    def __mul__(s,o):
        r={}
        for a,x in s.d.items():
            for b,y in o.d.items(): r[a+b]=r.get(a+b,acb(0))+x*y
        return T(r)
    def der(s): return T({k:v*I*k for k,v in s.d.items()})
    def at(s,z): return sum((v*z**k for k,v in s.d.items()),acb(0)).real
def lin(c0,cc,cs): return T({0:acb(c0),1:(acb(cc)-I*cs)/2,-1:(acb(cc)+I*cs)/2})
def setup(P):
    c,a,u,R,o,d,size,radii=P
    c,a,u,o,d=[[arb(x) for x in v] for v in (c,a,u,o,d)]; R=arb(R)
    a=nz(a); k=dot(u,a); u=nz([x-k*y for x,y in zip(u,a)]); v=cr(a,u); d=nz(d)
    q=arb(0.7); cs,sn=q.cos(),q.sin(); U=[cs*x+sn*y for x,y in zip(u,v)]; V=[cs*y-sn*x for x,y in zip(u,v)]
    p=[x-y for x,y in zip(c,o)]
    h=lin(dot(p,d),R*dot(U,d),R*dot(V,d)); n=lin(dot(p,p)+R*R,2*R*dot(p,U),2*R*dot(p,V))
    S=n+(h*h).scale(acb(-1))
    return h,n,S,R
def roots(F,m):
    p1=acb_poly([1,I]);p2=acb_poly([1,-I]); q=acb_poly([0])
    for k,v in F.d.items(): q+= acb_poly([v])*p1**(m+k)*p2**(m-k)
    co=[q[i].real.mid() for i in range(2*m+1)]
    mx=max(abs(float(x)) for x in co)
    while len(co)>1 and abs(float(co[-1]))<mx*1e-100: co.pop()
    r=acb_poly(co).roots(tol=arb(10)**-100,maxprec=20000)
    return [(1+I*x.real)/(1-I*x.real) for x in r if x.imag.contains(arb(0))]
def allroots(F,m):
    p1=acb_poly([1,I]);p2=acb_poly([1,-I]); q=acb_poly([0])
    for k,v in F.d.items(): q+= acb_poly([v])*p1**(m+k)*p2**(m-k)
    co=[q[i].real.mid() for i in range(2*m+1)]
    mx=max(abs(float(x)) for x in co)
    while len(co)>1 and abs(float(co[-1]))<mx*1e-100: co.pop()
    return acb_poly(co).roots(tol=arb(10)**-100,maxprec=20000)
def shift(P,kind):
    '''least over phi of the shift of the partner that makes the pair tangent there (foot azimuth held); cone: max(|g|-r, R*sine)'''
    h,n,S,R=setup(P); size=arb(P[6]); h1,S1,n1=h.der(),S.der(),n.der(); L=levels(P)
    if kind==0: F=S1;m=2
    elif kind==1: F=n1*n1*S+(S1*S1).scale(acb(-size*size));m=4
    else:
        ca,sa=size.cos(),size.sin(); F=(S1*S1).scale(acb(ca*ca))+(h1*h1*S).scale(acb(-4*sa*sa));m=4
    def T(t):
        z=(1+I*t)/(1-I*t); z=acb(z.real.mid(),z.imag.mid()); best=None
        S0=S.at(z);H=h.at(z);S_=S1.at(z)/2;N_=n1.at(z)/2;H_=h1.at(z);rho=rt(S0)
        for sg in ((0,) if kind==0 else (-1,1)):
            if kind==2:
                g=ca*rho-(-sg)*sa*H; g1=ca*S_/rho-(-sg)*sa*H_ if float(rho)>0 else arb(0)
                pt2=R*R-H_*H_-(S_/rho)**2 if float(rho)>0 else arb(0); a=abs(g1)/rt(1+ca*ca*pt2/(rho*rho)) if float(rho)>0 else arb(0); a=max((a,sa*abs(H_)-ca*rt(R*R-H_*H_)),key=float); v=rt((abs(g)-L[0])**2+a*a)
            else:
                if kind==0:
                    gg=S_; # w.p'
                    D2=S0; pull2=R*R-H_*H_
                else:
                    r1=S_/rho if float(rho)>1e-150 else arb(0); gg=N_+sg*size*r1; D2=(rho+sg*size)**2+H*H; ac=rho+sg*size; pull2=r1*r1+H_*H_+((ac/rho)**2*(R*R-H_*H_-r1*r1) if float(rho)>1e-150 else 0)
                pl=rt(pull2+D2);  a=abs(gg)/pl if float(pl)>1e-150 else arb(0); b=rt(D2-a*a); a=a if kind==0 else max((a,(abs(N_)-size*rt(R*R-H_*H_))/R),key=float);
                v=min((rt(a*a+(b-l)**2) for l in L),key=float)
            if best is None or float(v)<float(best): best=v
        return best
    out=None
    for z in allroots(F,m):
        x,y=z.real.mid(),abs(z.imag.mid()); v=T(x)
        w=float(y)*4+1e-30
        if out is None or float(v)<float(out): out=v
        if float(y)>1e-40 and w<0.5:
            gr=[x+arb(y)*k/8 for k in range(-32,33)]; vs=[(float(T(q)),i) for i,q in enumerate(gr)]; _,i=min(vs)
            lo,hi=gr[max(i-1,0)],gr[min(i+1,64)]; ph=arb(0.6180339887498949)
            for _ in range(40):
                p=(hi-ph*(hi-lo)).mid();q=(lo+ph*(hi-lo)).mid()
                if float(T(p))<float(T(q)): hi=q
                else: lo=p
            v=T(((lo+hi)/2).mid())
            if float(v)<float(out): out=v
    if kind:
        for x in allroots(S1,2):
            z=(1+I*x.real.mid())/(1-I*x.real.mid()); z=acb(z.real.mid(),z.imag.mid())
            rho=rt(S.at(z));H=h.at(z);H_=h1.at(z);pp=rt(R*R-H_*H_)
            if kind==1: ok=float(abs(n1.at(z)/2)-size*pp)<=0; d=rt(size*size+H*H); v=min((rt(rho*rho+(d-l)**2) for l in L),key=float)
            else: ok=float(abs(sa*H_)-ca*pp)<=0; v=rt(rho*rho+(abs(sa*H)-L[0])**2)
            if ok and (out is None or float(v)<float(out)): out=v
    return float(out)
def crits(P,kind):
    h,n,S,R=setup(P); size=arb(P[6]); out=[]
    if kind==0:
        for z in roots(S.der(),2): out.append((z,0,rt(S.at(z))))
    elif kind==1:
        n1,S1=n.der(),S.der(); F=n1*n1*S+(S1*S1).scale(acb(-size*size))
        for z in roots(F,4):
            s=-1 if float(n1.at(z)*S1.at(z))>0 else 1
            out.append((z,s,rt((rt(S.at(z))+s*size)**2+h.at(z)**2)))
    else:
        h1,S1=h.der(),S.der(); ca,sa=size.cos(),size.sin()
        F=(S1*S1).scale(acb(ca*ca))+(h1*h1*S).scale(acb(-4*sa*sa))
        for z in roots(F,4):
            t=1 if float(S1.at(z)*h1.at(z))>0 else -1
            out.append((z,t,abs(ca*rt(S.at(z))-t*sa*h.at(z))))
    return out
def levels(P):
    a,b=[arb(x) for x in P[7]]; return [a+b,abs(a-b)]
def parse(l):
    A,B,C=l.strip().split(' | '); t=A.split(); from ast import literal_eval
    C=re.sub(r'\] \[','],[',C); C=re.sub(r'\] (-?\d)',r'],\1',C); C=re.sub(r'(\d) \[',r'\1,[',C)
    return float(t[1]),int(t[2]),int(t[3]),B.split(),literal_eval('('+C+')')
def one(l):
    try:
        e,fam,kind,B,P=parse(l); L=levels(P); cs=crits(P,kind)
        g=min((abs(v-x) for _,_,v in cs for x in L),key=float) if cs else arb(1e9)
        o=max(abs(x) for x in P[0]+P[4])+P[3]+P[6]*(kind==1)
        H=float(g)
        if H>0.5*e and any(x in 'ZE' for x in B[::3]): H=min(H,shift(P,kind))
        return (e,fam,kind,B,float(g),1.1e-16*o,l,H)
    except Exception as x: return ('X',repr(x)[:80],l)
if __name__=='__main__':
    ls=[l for f in sys.argv[1:] for l in open(f) if l.startswith('POSE')]
    with Pool(4) as p: R=p.map(one,ls,chunksize=20)
    import collections,pickle; bad=[r for r in R if r[0]=='X']; R=[r for r in R if r[0]!='X']
    print(len(R),'ref failures',len(bad),bad[:1] and bad[0][1]); pickle.dump(R,open('/tmp/selection-form-A/ref.pkl','wb'))
    modes=['base','raw','wp','iv'][:len(R[0][3])//3]
    for kind in (0,1,2):
        for e in (1e-6,1e-9,1e-12):
            for fam in (None,):
                Q=[r for r in R if r[0]==e and r[2]==kind]
                if not Q: continue
                s=[]
                for i,m in enumerate(modes):
                    sl=lambda r:64*r[5]
                    ft=sum(r[3][3*i]=='T' and r[4]<10*e-sl(r) for r in Q); fz=sum(r[3][3*i]=='Z' and r[4]>e+sl(r) for r in Q)
                    un=sum(r[3][3*i]=='E' and r[4]>10*e+sl(r) for r in Q); u2=sum(r[3][3*i]=='E' and r[4]>20*e for r in Q); uz=sum(r[3][3*i]=='E' and r[4]<e-sl(r) for r in Q)
                    hz=sum(r[3][3*i]=='Z' and r[7]>1.5*e+sl(r) for r in Q); hu=sum(r[3][3*i]=='E' and r[7]>10*e+sl(r) for r in Q); hu2=sum(r[3][3*i]=='E' and r[7]>20*e for r in Q); us=sorted(float(r[3][3*i+1]) for r in Q); s.append(f'{m}: falseT {ft} falseZ {fz} und>10e {un} (>20e {u2}) und<e {uz} | by shift: falseZ {hz} und>10e {hu} (>20e {hu2}) | us {us[len(us)//2]:.0f}/{sum(us)/len(us):.0f}/{us[-1]:.0f}')
                print(['line','circle','cone'][kind],e,len(Q),'clear',sum(r[4]>10*e for r in Q),'tan',sum(r[4]<e for r in Q)); [print('    ',x) for x in s]
