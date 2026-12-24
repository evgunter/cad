import sys,struct
from multiprocessing import Pool
import gmpy2
from gmpy2 import mpfr,sqrt,cos,sin
gmpy2.get_context().precision=170
MAX=struct.unpack('>Q',struct.pack('>d',sys.float_info.max))[0]
def dot(a,b): return a[0]*b[0]+a[1]*b[1]+a[2]*b[2]
def cr(a,b): return (a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0])
def unit(a):
    n=sqrt(dot(a,a)); return tuple(x/n for x in a)
def judge(line):
    w=line.split(); s,c=w[0],w[1]
    g=[[]]
    for h in w[2:]:
        q=int(h,16)
        if q==MAX: g.append([])
        else: g[-1].append(mpfr(struct.unpack('>d',struct.pack('>Q',q))[0]))
    S,C,(t0,t1,close,bound)=g
    o=S[:3]; a=unit(S[3:6]); D=S[6:]
    if c in('circle','ellipse'):
        n=unit(C[3:6]); u=C[6:9]; d=dot(u,n); u=unit([u[i]-d*n[i] for i in range(3)]); v=cr(n,u)
        f=lambda t:[C[i]+C[9]*cos(t)*u[i]+C[10]*sin(t)*v[i] for i in range(3)]
        size=max(abs(C[9]),abs(C[10]))
    elif c=='line':
        f=lambda t:[C[i]+t*C[3+i] for i in range(3)]; size=max(abs(t0),abs(t1))
    else:
        P=[C[i:i+4] for i in range(0,len(C),4)]
        def f(t):
            b=((1-t)**2,2*t*(1-t),t*t)
            W=sum(b[k]*P[k][3] for k in range(3))
            return [sum(b[k]*P[k][3]*P[k][i] for k in range(3))/W for i in range(3)]
        size=mpfr(0)
    def dist(p):
        q=[p[i]-o[i] for i in range(3)]
        h=dot(q,a); w=[q[i]-h*a[i] for i in range(3)]; rho=sqrt(dot(w,w))
        if s=='plane': return abs(h)
        if s=='cylinder': return abs(rho-D[0])
        if s=='sphere': return abs(sqrt(dot(q,q))-D[0])
        if s=='cone': return abs(rho*cos(D[0])-abs(h)*sin(D[0]))
        if s=='torus': return abs(sqrt((rho-D[0])**2+h*h)-D[1])
        R,r=D
        m=sqrt((rho-R)**2+h*h)
        foot=R+(rho-R)*r/m
        if foot>=0: return abs(m-r)
        z=sqrt(r*r-R*R)
        return min(sqrt(rho*rho+(h-z)**2),sqrt(rho*rho+(h+z)**2))
    N=48
    worst=max(dist(f(t0+(t1-t0)*k/N)) for k in range(N+1))
    # rounding of the stored frames, of the operands' size
    scale=size+max(abs(x) for x in o)+max(abs(x) for x in C[:3])
    exc=float((worst-bound)/scale) if worst>bound else 0.0
    return s+'/'+c,float(worst/bound),exc,float(close),line
if __name__=='__main__':
    L=[l for l in open(sys.argv[1]).read().split("\n") if l.count("7fefffffffffffff")==2 and len(l.rsplit("7fefffffffffffff",1)[1].split())==4]
    with Pool(4) as p: R=p.map(judge,L,chunksize=200)
    T={}
    for k,r,e,cl,l in R:
        t=T.setdefault(k,[0,0,0.0,0.0]); t[0]+=1; t[1]+=r>1; t[2]=max(t[2],r); t[3]=max(t[3],e)
    for k in sorted(T): print('%-18s n=%6d over=%4d maxratio=%.9f maxexcess/scale=%.2e'%((k,)+tuple(T[k])))
    bad=sorted([x for x in R if x[1]>1],key=lambda x:-x[2])[:5]
    for b in bad: print(b[0],b[1],b[2],b[3])
