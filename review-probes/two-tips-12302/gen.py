"""gen.py tips|octants|swallow <n>: members whose corners meet at one point (the origin) of a face that another member joins"""
import sys,os; H=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,H+'/../names-12230'); WH=sys.argv[1]; N=int(sys.argv[2]); sys.argv=['x','none']
from zn_gen import *
import zn_gen
which=WH; q=random.Random(11)
def pr(i,pts,z0,z1): return f'ext {i} {fr(((0.,0.,z0),X,Y))} {z1-z0!r} '+' '.join(f'{p[0]!r},{p[1]!r},{(p[2] if len(p)>2 else 0.)!r}' for p in pts)
def bx(i,x0,x1,y0,y1,z0,z1): return pr(i,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1)
P=lambda r,a:(r*math.cos(a*D),r*math.sin(a*D))
def sec(i,a,b,z0,z1,r=2.2): return [pr(i,[(0.,0.),P(r,a),P(r,b)],z0,z1)]
def wedge(i,a,w,h=.5,up=True):
    "rises from its tip along bearing a"
    c,s=math.cos(a*D),math.sin(a*D); W=math.tan(w/2*D)*2.2
    k=[f'ext {i}p {fr(((0.,0.,-1. if not up else 0.),(c,s,0.),(-s,c,0.)))} {(1. if not up else 2.)!r} 0.0,0.0,0.0 2.2,{-W!r},0.0 2.2,{W!r},0.0',
       f'ext {i}q {fr(((-s*2.,c*2.,0.),(c,s,0.),(0.,0.,1. if up else -1.)))} 4.0 0.0,0.0,0.0 '+f'2.2,0.0,0.0 2.2,{h!r},0.0']
    if not up: k[1]=f'ext {i}q {fr(((s*2.,-c*2.,0.),(c,s,0.),(0.,0.,-1.)))} 4.0 0.0,0.0,0.0 2.2,0.0,0.0 2.2,{h!r},0.0'
    return k,[f'I {i} {i}p {i}q']
def frame(i,z0,z1): return [bx(i+'o',-3.,3.,-3.,3.,z0,z1),bx(i+'i',-1.5,1.5,-1.5,1.5,z0-1,z1+1)],[f'S {i} {i}o {i}i']
def orders(ids,n):
    a=list(itertools.permutations(ids)); return a if len(a)<=n else [tuple(ids),tuple(ids[::-1])]+q.sample(a,n-2)
def go(name,parts,ids,n=6): 
    S=[];A=[]
    for p in parts:
        s,a=p if isinstance(p,tuple) else (p,[]); S+=s; A+=a
    scene(name,S,A+list(dict.fromkeys(f'U =U{"".join(o)} {" ".join(o)}' for o in orders(ids,n))))
POSES=[np.eye(3),rot((1,2,3),37),rot(X,90)]
def corner(i,b,w,k): 
    if k=='w': return wedge(i,b,w)
    if k=='d': return wedge(i,b,w,.5,False)
    z0,z1={'u':(0.,1.),'t':(-1.,0.),'l':(0.,.6),'b':(-1.,1.)}[k]
    return sec(i,b-w/2,b+w/2,z0,z1)
def swal(i):
    s=q.choice([-1,1]); k=q.choice(['face','edge','corner','over','face2'])
    if k=='face': return [bx(i,0. if s>0 else -1.,1. if s>0 else 0.,-1.,1.,-.3,.3)]
    if k=='face2': return [bx(i,-1.,1.,-1.,1.,0.,.4)]
    if k=='edge': return [pr(i,[(0.,0.),P(1.2,q.choice([-45,30,135])),P(1.2,q.choice([80,170]))],-.4,.4)]
    if k=='corner': return [bx(i,0.,.9,0.,.9,0.,.7)]
    return [bx(i,-.7*q.random(),.8,-.5,.6,-.2,.3)]
if which=='one':
    for nm,b in {'behind':(-.9,0.,-.5,.5,0.,.4),'beside':(-.9,.4,0.,.5,0.,.4),'under':(-.9,0.,-.5,.5,-.4,0.),'half':(-.9,0.,0.,.5,0.,.4),'low':(-.9,0.,-.5,.5,-.4,.4)}.items():
        for ph in (90,180): go(f'one_{nm}_{ph}',[wedge('a',0,18),wedge('b',ph,18),frame('f',0.,1.),[bx('s',*((b[0],b[1],b[2],b[3]) if ph==180 else (-b[3],-b[2],-b[1],-b[0])),b[4],b[5])]],'abfs',24)
    N=0
for k in range(N):
    zn_gen.G=q.choice(POSES); m=q.choice([2,2,3]) if which!='octants' else q.choice([2,3])
    parts=[];ids='';nm=[]
    if which=='octants':
        cells=q.sample(list(itertools.product((-1,1),repeat=3)),m)
        for j,c in enumerate(cells):
            i='abc'[j]; ids+=i; lo=[min(0.,2.2*x) for x in c]; hi=[max(0.,2.2*x) for x in c]; hi[2]=min(hi[2],1.); lo[2]=max(lo[2],-1.); parts.append([bx(i,lo[0],hi[0],lo[1],hi[1],lo[2],hi[2])]); nm.append(''.join('+' if x>0 else '-' for x in c))
    else:
        t=0
        for j in range(m):
            i='abc'[j]; ids+=i; w=q.choice([18,40,60,90]); kind=q.choice('wwwdutlb'); parts.append(corner(i,t+w/2,w,kind)); t+=w+q.choice([0,20,35,50,60]) if m==3 else w+q.choice([0,40,90,150]); nm.append(f'{kind}{w}')
    f=q.choice([(0.,1.),(0.,1.),(-1.,0.),(-1.,1.),(0.,.5)]); parts.append(frame('f',*f)); ids+='f'; nm.append(f'f{f[0]:.0f}{f[1]}')
    if q.random()<.25: parts.append([bx('g',-3.,3.,-3.,3.,*q.choice([(1.,2.),(-2.,-1.)]))]); ids+='g'; nm.append('slab')
    if which=='swallow': parts.append(swal('s')); ids+='s'; nm.append('s')
    go(f'{which}{k}_{"_".join(nm)}',parts,ids,6 if len(ids)==3 else 10)
print('\n'.join(zn_gen.out))
