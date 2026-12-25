"""genrim.py <seed> <n> <out> <kind> : members on a coarse grid, so that edges share lines.
kind: u i d m mix ; add 's' for a sheared, turned plan."""
import random,sys
import oracle
R=random.Random(int(sys.argv[1])); n=int(sys.argv[2]); out=sys.argv[3]; kind=sys.argv[4]
shear=kind.endswith('s'); kind=kind.rstrip('s')
if shear: oracle.PLAN=(0.9,0.55,-0.3,1.1)
r=R.choice; T=oracle.tmap; g=lambda v:repr(round(v,12))
def loop(l,z0,z1): return f"0,0,{z0}/1,0,0/0,1,0/{z1-z0}/"+' '.join(f"{g(T(x,y,0)[0])},{g(T(x,y,0)[1])}" for x,y in l)
X=[0,2,3,5,7]; Z=[(0,2),(0,2),(0,2),(0,2),(1,3),(1,3),(1,4),(2,3),(-1,3)]
def body(first=False):
    (x0,x1),(y0,y1)=sorted(R.sample(X,2)),sorted(R.sample(X,2)); z=(r([(0,2),(0,2),(0,3)]) if first else r([(2,3),(2,3),(2,4),(1,3),(1,3),(0,3),(-1,2)])) if kind in 'md' else r([(0,2),(0,2),(0,2),(1,2),(0,3),(-1,3)]) if kind=='i' else r(Z)
    if R.random()<.25 and x1-x0>2 and y1-y0>2:
        cx=r([c for c in X if x0<c<x1] or [x0+1]); cy=r([c for c in X if y0<c<y1] or [y0+1])
        return loop([(x0,y0),(x1,y0),(x1,cy),(cx,cy),(cx,y1),(x0,y1)],*z),[(x0,x1,y0,cy,*z),(x0,cx,y0,y1,*z)]
    return loop([(x0,y0),(x1,y0),(x1,y1),(x0,y1)],*z),[(x0,x1,y0,y1,*z)]
S=open(out+'.txt','w'); O=open(out+'.oracle','w'); k=0
import time; t0=time.time()
while k<n and time.time()-t0<75:
    m={c:body(c=='a') for c in 'abcdef'[:r([3,4,4,5]) if kind!='mix' else 4]}; ks=list(m); t=ks[1:]
    e={'u':('U',*ks),'i':('I',ks[0],('U',*t)) if R.random()<.5 else ('I',*ks),'d':('D',ks[0],('U',*t)),'m':('M',*ks)}.get(kind) or r([('U',('M',*ks[:2]),*ks[2:]),('I',('U',*ks[:2]),('U',*ks[2:])),('M',('U',*ks[:2]),*ks[2:]),('U',('I',*ks[:2]),*ks[2:])])
    oracle.CROSS[0]=0
    try: tb=oracle.table({a:b for a,(_,b) in m.items()},e)
    except (AssertionError,KeyError): continue
    if tb is None or not oracle.CROSS[0] or sum('{' in x for x in tb)<2: continue
    sh=lambda e:e if isinstance(e,str) else e[0]+'('+','.join(map(sh,e[1:]))+')'
    S.write(f"{sys.argv[4]}{sys.argv[1]}-{k}; "+' & '.join(f"{a}={s}" for a,(s,_) in m.items())+f"; {sh(e)}\n"); O.write(f"== {sys.argv[4]}{sys.argv[1]}-{k}\n"+'\n'.join(tb)+'\n'); k+=1
