import math,re
exec(open('stuckj_check.py').read().split("for u in sys.argv[1:]:")[0])
getcontext().prec=28
def load(u):
    txt=open(u).read(); fr={}
    for m in re.finditer(r'^  (SPHERE|TORUS) c (.*?) n (Vec3.*?) u (Vec3.*?) v (Vec3.*?\}) (.*)$',txt,re.M):
        vs=vec(m[0]); fr[m[1][0]]=dict(c=vs[0:3],n=vs[3:6],u=vs[6:9],v=vs[9:12],tail=vs[-2:])
    fr['S']['r']=fr['S']['tail'][-1]; fr['T']['R'],fr['T']['r']=fr['T']['tail']
    V={}
    for m in re.finditer(r'^  VERTEX VertexKey\((\w+)\) ('+num+')±\S+ ('+num+')±\S+ ('+num+')±',txt,re.M): V[m[1]]=[D(m[i]) for i in (2,3,4)]
    return fr,V
def ang(kind,f,p):
    w=add(p,sc(D(-1),f['c'])); x,y,z=[float(dot(w,a)) for a in (f['u'],f['v'],f['n'])]; r=math.hypot(x,y)
    return math.atan2(y,x), math.atan2(z,r-float(f['R'])) if kind=='T' else math.atan2(z,r)
for name,start in (('spline','16v1'),('ballabout','6v1'),('aboutball','6v1')):
    fr,V=load(f'stuckj-{name}.err'); sph=(fr['S']['c'],fr['S']['r']); tor=(fr['T']['c'],fr['T']['n'],fr['T']['R'],fr['T']['r'])
    for s in (1,-1):
        p=exact(sph,tor,V[start])[0]; h=D('0.01'); path=[p]; n=0; prev=None
        un={k:[list(ang(k,fr[k],p))] for k in 'ST'}
        while n<1500:
            _,_,sine,T,K=exact(sph,tor,p); 
            p=exact(sph,tor,add(p,sc(h*s,T),sc(h*h/2,K)))[0]; n+=1
            for k in 'ST':
                a=ang(k,fr[k],p); l=un[k][-1]; un[k].append([l[i]+((a[i]-l[i]+math.pi)%(2*math.pi)-math.pi) for i in (0,1)])
            hit=[v for v,q in V.items() if v!=start and nrm(add(p,sc(D(-1),q)))<h*D('0.6')]
            if hit or (n>5 and nrm(add(p,sc(D(-1),V[start])))<h*D('0.6')): break
        out=[f"{k}: "+' '.join(f"{ax} reach {(max(q[i] for q in un[k])-min(q[i] for q in un[k]))/(2*math.pi):.3f} turn" for i,ax in enumerate('uv')) for k in 'ST']
        print(name,start,'dir',s,'-> ',hit,'length %.2f'%(n*.01),'|',' | '.join(out))
