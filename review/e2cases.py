import sys,math,random
eps=float(sys.argv[1]); random.seed(int(sys.argv[2]) if len(sys.argv)>2 else 5); out=[]
def E(a,b,t): return (a*math.cos(t),b*math.sin(t))
def ell(a,b,t0,w): x,y=E(a,b,t0); return f'E {x!r} {y!r} 0 0 1 0 {a!r} {b!r} {w!r};'
def L(p): return f'L {p[0]!r} {p[1]!r};'
def back(a,b,t,h):   # phase step whose chord the arc bows h from
    lo,hi=0,1
    for _ in range(200):
        m=(lo+hi)/2; p,q,r=E(a,b,t),E(a,b,t-m),E(a,b,t-m/2)
        l=math.dist(p,q)
        bow=abs((q[0]-p[0])*(r[1]-p[1])-(q[1]-p[1])*(r[0]-p[0]))/l if l else 0
        lo,hi=(m,hi) if bow<h else (lo,m)
    return lo
def fold(a,b,t0,t1,h,long,extra,tag):
    p=E(a,b,t1); s=back(a,b,t1,h*eps); q=E(a,b,t1-s); l=math.dist(p,q); u=((q[0]-p[0])/l,(q[1]-p[1])/l)
    e=(p[0]+u[0]*long,p[1]+u[1]*long)
    if extra:  # four segments: the leg is in two pieces, the first ending past the crossing
        m=(p[0]+u[0]*long*.3,p[1]+u[1]*long*.3); n=(u[1],-u[0]); e=(e[0]+n[0]*.05,e[1]+n[1]*.05)
        out.append(f'{tag}|{ell(a,b,t0,t1-t0)}{L(p)}{L(m)}{L(e)}')
    else: out.append(f'{tag}|{ell(a,b,t0,t1-t0)}{L(p)}{L(e)}')
for h in (.1,.3,.5,.9): fold(2,1,-.1,.7,h,.8,False,f'e2 M1 {h}'); fold(2,1,-.1,.7,h,.8,True,f'e2 M1 4seg {h}')
a,b=40.5967,126.2923
out.append(f'e2 far|{ell(a,b,-.7,.7)}L 40.596697196059 0;L 40.59405284631249 -49.99999993;')
for _ in range(3000):
    a=10**random.uniform(-2,1.5); b=a*10**random.uniform(-1.3,1.3); t1=random.uniform(0,6.28); w=random.uniform(.2,2)
    fold(a,b,t1-w,t1,10**random.uniform(-1.5,0),.4*min(a,b)*random.uniform(.05,1),random.random()<.5,'draw fold')
# two ellipse arcs with the same two corners, crossing once near one of them
for _ in range(3000):
    a=10**random.uniform(-1.5,1); b=a*10**random.uniform(-1,1); t=random.uniform(0,6.28); w=random.uniform(.2,2)
    p,q=E(a,b,t),E(a,b,t+w); s=back(a,b,t+w,10**random.uniform(-1.5,0)*eps); m=E(a,b,t+w-s)
    # the second ellipse, homothetic by k about a centre, through p, q and m: solve circle through three in the stretched plane
    P,Q,M=[(x[0]/a,x[1]/b) for x in (p,q,m)]
    k=1+random.choice([-1,1])*10**random.uniform(-6,-.5)
    # a circle of radius k through Q and M, in the unit plane: misses p by a lot, so its last leg is a line
    mx,my=(Q[0]+M[0])/2,(Q[1]+M[1])/2; dx,dy=M[0]-Q[0],M[1]-Q[1]; d=math.hypot(dx,dy)
    hh=math.sqrt(max(k*k-d*d/4,0)); c=(mx-dy/d*hh,my+dx/d*hh)
    if math.hypot(*c)>1: c=(mx+dy/d*hh,my-dx/d*hh)
    t2=math.atan2(Q[1]-c[1],Q[0]-c[0]); w2=-random.uniform(.1,.9)*w; z=(c[0]+k*math.cos(t2+w2),c[1]+k*math.sin(t2+w2))
    out.append(f'draw two arcs|{ell(a,b,t,w)}E {q[0]!r} {q[1]!r} {c[0]*a!r} {c[1]*b!r} 1 0 {k*a!r} {k*b!r} {w2!r};L {z[0]*a!r} {z[1]*b!r};')
print('\n'.join(out))
