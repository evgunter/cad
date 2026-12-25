"""gen.py <seed> <n> <mode>: random integer shapes; writes shapes + oracle tables."""
import random,sys
sys.path.insert(0,__import__('os').path.dirname(__import__('os').path.abspath(__file__)))
from oracle import table
seed,n,mode=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3]; out=sys.argv[4]
R=random.Random(seed)
def prism(loop,z0,dz): return f"0,0,{z0}/1,0,0/0,1,0/{dz}/"+' '.join(f"{x},{y}" for x,y in loop)
def box(x0,x1,y0,y1,z0,z1): return prism([(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1-z0),[(x0,x1,y0,y1,z0,z1)]
def L(X,Y,a,b,z0,z1): return prism([(0,0),(X,0),(X,b),(a,b),(a,Y),(0,Y)],z0,z1-z0),[(0,X,0,b,z0,z1),(0,a,0,Y,z0,z1)]
def U(X,Y,a,c,b,z0,z1): return prism([(0,0),(X,0),(X,Y),(c,Y),(c,b),(a,b),(a,Y),(0,Y)],z0,z1-z0),[(0,X,0,b,z0,z1),(0,a,0,Y,z0,z1),(c,X,0,Y,z0,z1)]
def T(X,Y,a,c,b,z0,z1): return prism([(0,0),(X,0),(X,b),(c,b),(c,Y),(a,Y),(a,b),(0,b)],z0,z1-z0),[(0,X,0,b,z0,z1),(a,c,0,Y,z0,z1)]
def O(X,Y,a,c,b,d,z0,z1): return prism([(0,0),(X,0),(X,Y),(0,Y)],z0,z1-z0)+f"|{a},{b} {a},{d} {c},{d} {c},{b}",[(0,X,0,b,z0,z1),(0,X,d,Y,z0,z1),(0,a,0,Y,z0,z1),(c,X,0,Y,z0,z1)]
def rr(a,b): return R.randint(a,b)
def flush():
    x0=rr(-2,6); y0=rr(-2,6); return box(x0,x0+rr(2,6),y0,y0+rr(1,5),R.choice([0,0,1]),2)
def base():
    X=Y=rr(4,7); Y=rr(4,7); k=R.choice('BLUTO'); z=(0,2)
    if k=='B': return box(0,X,0,Y,*z)
    if k=='L': return L(X,Y,rr(1,X-1),rr(1,Y-1),*z)
    a=rr(1,X-2); c=rr(a+1,X-1); b=rr(1,Y-2)
    if k=='U': return U(X,Y,a,c,b,*z)
    if k=='T': return T(X,Y,a,c,b,*z)
    return O(X,Y,a,c,b,rr(b+1,Y-1),*z)
def tool(hi=8):
    # thin walls and posts cutting the top z=2
    s=R.random()
    x0=rr(-1,6); y0=rr(-1,6)
    if s<.35: w,h=1,rr(3,9)
    elif s<.7: w,h=rr(3,9),1
    else: w,h=rr(1,3),rr(1,3)
    z0=R.choice([0,1,1,2,-1]); z1=R.choice([2,3,3,4,5])
    if z1<=z0: z1=z0+2
    return box(x0,x0+w,y0,y0+h,z0,z1)
shapes=open(out+'.txt','w'); tabs=open(out+'.oracle','w'); k=0; tries=0
while k<n:
    tries+=1
    m=R.choice([3,3,4]) if mode!='u5' else 5
    mem={'p':base()}
    for i in range(m-1): mem['abcdef'[i]]=(flush() if mode=='fl' and R.random()<.5 else tool())
    ks=list(mem)
    if mode in('u','u5','fl'): e=('U',*ks)
    elif mode=='d': e=('D','p',('U',*ks[1:]))
    elif mode=='i': e=('I','p',('U',*ks[1:])) if len(ks)>2 else ('U',*ks)
    elif mode=='mix':
        r=ks[1:]; q=rr(1,len(r)-1); c=R.randrange(4)
        u=lambda l:l[0] if len(l)==1 else('U',*l)
        e=[('D',('U','p',*r[:q]),u(r[q:])),('U',('D','p',u(r[:q])),*r[q:]),('I',('U','p',*r[:q]),u(['p']+r[q:])),('D','p',*r)][c]
    try: t=table({a:b for a,(_,b) in mem.items()},e)
    except (AssertionError,KeyError): continue
    if t is None or sum('{' in x for x in t if x.count('{'))<2: continue
    if not any(x.split('] ')[1].startswith('p:z=2') and '{' in x for x in t): continue
    sh=lambda e:e if isinstance(e,str) else e[0]+'('+','.join(map(sh,e[1:]))+')'
    shapes.write(f"{mode}{seed}-{k}; "+' & '.join(f"{a}={s}" for a,(s,_) in mem.items())+f"; {sh(e)}\n")
    tabs.write(f"== {mode}{seed}-{k}\n"+'\n'.join(t)+'\n'); k+=1
