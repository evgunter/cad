import re,sys
from decimal import Decimal as D, getcontext
getcontext().prec=50
num=r'-?\d+\.\d+e-?\d+'
def dot(a,b): return sum(x*y for x,y in zip(a,b))
def cross(a,b): return [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
def sc(k,a): return [k*x for x in a]
def add(*v): return [sum(c) for c in zip(*v)]
def nrm(a): return dot(a,a).sqrt()
def unit(a): return sc(1/nrm(a),a)
def vec(s): return [ (D(a)+D(b))/2 for a,b in re.findall(r'lo: (-?[\d.e-]+), hi: (-?[\d.e-]+)',s)]
def f(x): return '%.3e'%x
def grads(sph,tor,p):
    c,r=sph; q=add(p,sc(D(-1),c))
    F=(dot(q,q)-r*r)/2; gF=q; HF=lambda t: dot(t,t)
    o,n,R,rr=tor; w=add(p,sc(D(-1),o)); z=dot(w,n); rad=add(w,sc(-z,n)); rho=nrm(rad); e=sc(1/rho,rad)
    G=((rho-R)**2+z*z-rr*rr)/2
    gG=add(sc(rho-R,e),sc(z,n))
    def HG(t):  # second derivative of G along t: rho' ^2+(rho-R)rho''+z'^2
        r1=dot(t,e); z1=dot(t,n); perp=dot(t,t)-r1*r1-z1*z1
        return r1*r1+(rho-R)*perp/rho+z1*z1
    return F,gF,HF,G,gG,HG
def exact(sph,tor,p):
    # newton onto the section, in span of gradients
    p0=p
    for _ in range(8):
        F,gF,HF,G,gG,HG=grads(sph,tor,p)
        a,b,c=dot(gF,gF),dot(gF,gG),dot(gG,gG); det=a*c-b*b
        l=(-F*c+G*b)/det; m=(-G*a+F*b)/det
        p=add(p,sc(l,gF),sc(m,gG))
    F,gF,HF,G,gG,HG=grads(sph,tor,p)
    X=cross(gF,gG); sine=nrm(X)/(nrm(gF)*nrm(gG)); T=unit(X)
    a,b,c=dot(gF,gF),dot(gF,gG),dot(gG,gG); det=a*c-b*b
    A,B=-HF(T),-HG(T)
    K=add(sc((A*c-B*b)/det,gF),sc((B*a-A*b)/det,gG))
    return p,nrm(add(p,sc(D(-1),p0))),sine,T,K
def chart(kind,fr,p,t,k):
    # chart velocity and acceleration per arc length, (u,v)
    c,n,u,v=fr['c'],fr['n'],fr['u'],fr['v']; w=add(p,sc(D(-1),c))
    x,y,z=[ (dot(w,a),dot(t,a),dot(k,a)) for a in (u,v,n)]
    r2=x[0]**2+y[0]**2; r=r2.sqrt()
    L=x[0]*y[1]-y[0]*x[1]; S=x[0]*x[1]+y[0]*y[1]
    u1=L/r2; u2=(x[0]*y[2]-y[0]*x[2])/r2-2*S*L/r2**2
    r1=S/r; rr2=(x[1]**2+y[1]**2+x[0]*x[2]+y[0]*y[2])/r-S*S/r**3
    a,a1,a2=(r-fr['R'],r1,rr2) if kind=='T' else (r,r1,rr2)
    q2=a*a+z[0]**2; M=a*z[1]-z[0]*a1; Q=a*a1+z[0]*z[1]
    v1=M/q2; v2=(a*z[2]-z[0]*a2)/q2-2*Q*M/q2**2
    return u1,v1,u2,v2
def kap(c): return (c[0]*c[3]-c[1]*c[2])/((c[0]**2+c[1]**2)**D('1.5'))
for u in sys.argv[1:]:
    txt=open(u).read(); fr={}
    for m in re.finditer(r'^  (SPHERE|TORUS) c (.*?) n (Vec3.*?) u (Vec3.*?) v (Vec3.*?\}) (.*)$',txt,re.M):
        k=m[1][0]; vs=vec(m[0])
        fr[k]=dict(c=vs[0:3],n=vs[3:6],u=vs[6:9],v=vs[9:12],tail=vs[-2:])
    # square the frames in extended precision
    for g in fr.values():
        g['n']=unit(g['n']); g['u']=unit(add(g['u'],sc(-dot(g['u'],g['n']),g['n']))); g['v']=cross(g['n'],g['u'])
    fr['S']['r']=fr['S']['tail'][-1]; fr['T']['R'],fr['T']['r']=fr['T']['tail']
    sph=(fr['S']['c'],fr['S']['r']); tor=(fr['T']['c'],fr['T']['n'],fr['T']['R'],fr['T']['r'])
    print('==',u, 'sphere r',sph[1],'torus',tor[2],tor[3])
    parts=re.split(r'^ FACE ',txt,flags=re.M)[1:]
    for part in parts:
        kind='S' if 'SPHERE' in part else 'T'
        for vb in re.split(r'^  VERTEX ',part,flags=re.M)[1:]:
            name=re.match(r'VertexKey\((\w+)\)',vb)[1]
            es=[]
            for b in re.split(r'^   E\d+ ',vb,flags=re.M)[1:]:
                g=lambda tag:[ (D(a),D(e)) for a,e in re.findall('('+num+')±('+num+')',re.search(tag+' (.*)',b)[1])]
                es.append(dict(k=re.match(r'EdgeKey\((\w+)\)',b)[1],pt=[a for a,_ in g('pt')],T=[a for a,_ in g('T3')],Te=max(e for _,e in g('T3')),K=[a for a,_ in g('K3')],Ke=max(e for _,e in g('K3')),rate=g('RATE')))
            print(f"-- {name} on {'sphere' if kind=='S' else 'torus'} edges {[e['k'] for e in es]}")
            p,off,sine,T,K=exact(sph,tor,es[0]['pt'])
            print(f"  point off section {f(off)}; sine of the faces' crossing {float(sine):.4f}; |K| {float(nrm(K)):.6f}")
            Ts=[unit(e['T']) for e in es]
            print(f"  3D: sine(E1,E2) {f(nrm(cross(*Ts)))} cos {float(dot(*Ts)):.15f}  err {f(sum(e['Te'] for e in es))}; |K1-K2| {f(nrm(add(es[0]['K'],sc(D(-1),es[1]['K']))))}")
            cs=[]
            for e,t in zip(es,Ts):
                s=1 if dot(t,T)>0 else -1
                ex=chart(kind,fr[kind],p,sc(D(s),T),K); got=chart(kind,fr[kind],e['pt'],t,e['K']); cs.append(got)
                row=[a for a,_ in e['rate']]; h=(row[0]**2+row[1]**2).sqrt(); hx=(ex[0]**2+ex[1]**2).sqrt()
                srow=(row[0]*ex[1]-row[1]*ex[0])/h/hx
                print(f"  {e['k']}: tangent off grad x grad {f(nrm(cross(t,T)))} |K-Kexact| {f(nrm(add(e['K'],sc(D(-1),K))))}; chart kappa {float(kap(got)):.8f} exact {float(kap(ex)):.8f}; row's chart dir off exact {f(srow)}")
            a,b=cs; ch=(a[0]*b[1]-a[1]*b[0])/((a[0]**2+a[1]**2)*(b[0]**2+b[1]**2)).sqrt()
            r=[[x for x,_ in e['rate']] for e in es]
            rs=(r[0][0]*r[1][1]-r[0][1]*r[1][0])/((r[0][0]**2+r[0][1]**2)*(r[1][0]**2+r[1][1]**2)).sqrt()
            print(f"  chart: sine(E1,E2) via carrier {f(ch)}, via the rows' own rates {f(rs)}")
