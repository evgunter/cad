"""gen.py parts <n> <seed> | edit <n> <seed>: a block (at times a rod, ball or cone) less an assembly of parts that touch, overlap, stack or are pinched, in every order of the parts, and less their union"""
import sys,os; H=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,H+'/../names-12230'); WH=sys.argv[1]; N=int(sys.argv[2]); SEED=int(sys.argv[3]); sys.argv=['x','none']
from zn_gen import *
import zn_gen
q=random.Random(SEED); G0=[0.,1.,2.,3.,1.5,2.5]
def bx(i,x0,x1,y0,y1,z0,z1): return f'ext {i} {fr(((0.,0.,z0),X,Y))} {z1-z0!r} {x0!r},{y0!r},0.0 {x1!r},{y0!r},0.0 {x1!r},{y1!r},0.0 {x0!r},{y1!r},0.0'
def pr(i,pts,z0,z1): return f'ext {i} {fr(((0.,0.,z0),X,Y))} {z1-z0!r} '+' '.join(f'{p[0]!r},{p[1]!r},0.0' for p in pts)
def part(kind,p):
    x,y,z=p['c']; a,b,h=p['s']
    if kind=='box': return lambda i:bx(i,x-a,x+a,y-b,y+b,z,z+h)
    if kind=='dia': return lambda i:pr(i,[(x-a,y),(x,y-b),(x+a,y),(x,y+b)],z,z+h)
    if kind=='tri': return lambda i:pr(i,[(x,y),(x+a+.5,y-b),(x+a+.5,y+b)] if p['k'] else [(x,y),(x-a-.5,y+b),(x-a-.5,y-b)],z,z+h)
    if kind=='rod': return lambda i:rod(i,(x,y,z+h/2),Z,p['t'],a,h,X)
    if kind=='bar': return lambda i:rod(i,(x,y,z+h/2),(1,0,0) if p['k'] else (0,1,0),p['t'],min(a,.5),4.,Z)
    if kind=='cone': return lambda i:frustum(i,(x,y,z),Z,a,a*.5,h,p['t'],X)
    return lambda i:ball(i,(x,y,z+h/2),a,Z,p['t'],X)
def draw():
    mode=q.choice(['grid','grid','stack','corner','pinch','round']); m=q.choice([2,2,3]); ps=[]
    for j in range(m):
        k=q.choice(['box','box','dia','tri','rod','bar','cone','ball'] if mode!='round' else ['rod','rod','box','bar','cone'])
        p=dict(c=[q.choice(G0),q.choice(G0),q.choice([2.,2.5,1.5])],s=[q.choice([.5,1.]),q.choice([.5,1.]),q.choice([1.,1.5,.5])],k=q.random()<.5,t=q.choice([0,0,30,90]))
        if mode=='stack': p['c'][:2]=[1.5+q.choice([0,0,.5]),1.5]; p['c'][2]=1.+j*.75+q.choice([0,.25]); p['s'][2]=.75 if q.random()<.6 else 1.25
        if mode=='corner': k=q.choice(['box','tri','dia']); s=[(1,1),(-1,1),(1,-1)][j]; p['s'][:2]=[.5,.5] if k!='tri' else p['s'][:2]; p['c'][:2]=[1.5+.5*s[0],1.5+.5*s[1]] if k=='box' else [1.5+(.5*s[0] if k=='dia' else 0.),1.5]; p['c'][2]=q.choice([2.,2.,1.5])
        if mode=='pinch': k=['tri','tri','dia'][j]; p['k']=j==0; p['c']=[1.5,1.5,2.]; 
        if mode=='round': p['c'][:2]=[1.5+q.choice([0,.5,1.]),1.5+q.choice([0,0,.5])]
        ps.append((k,p))
    return mode,ps
def emit(name,ps,body,full=True):
    S=[{'block':bx('K',0.,3.,0.,3.,0.,3.),'slab':bx('K',-1.,4.,0.,2.5,0.,2.75),'rod':rod('K',(1.5,1.5,1.5),Z,20,1.8,3.,X),'ball':ball('K',(1.5,1.5,1.5),1.9,Z,10,X)}[body]]; ids='abc'[:len(ps)]
    for i,(k,p) in zip(ids,ps): S.append(part(k,p)(i))
    A=[]
    for o in (itertools.permutations(ids) if full else [tuple(ids)]): t=''.join(o); A+=[f'A T{t} {" ".join(o)}',f'S =S{t} K T{t}']
    A+=['U V '+' '.join(ids),'S =Svv K V','S =Slist K '+' '.join(ids)]
    if full: A+=[f'I =I{ids} K T{ids}']
    scene(name,S,A)
import copy
for k in range(N):
    zn_gen.G=q.choice([np.eye(3)]*3+[rot((1,2,3),37)]); mode,ps=draw(); body=q.choice(['block']*4+['slab','slab','rod','ball']); nm='_'.join(x[0] for x in ps)
    if WH=='parts': emit(f'p{k}_{mode}_{body}_{nm}',ps,body)
    else:
        zn_gen.G=np.eye(3); emit(f'e{k}~{mode}_{body}_{nm}~base',ps,body,False); j=q.randrange(len(ps)); ax=q.randrange(3)
        for d in (.01,-.01,.2,-.2): pp=copy.deepcopy(ps); pp[j][1]['c'][ax]+=d; emit(f'e{k}~{mode}_{body}_{nm}~{d}',pp,body,False)
if WH=='lateral':
    # a rod whose lateral edges a second part touches from outside or crosses, with one end near the touch so that its wall there is open
    zn_gen.out[:]=[]; zn_gen.G=np.eye(3); k=0
    for z0,z1 in ((1.5,3.),(1.,3.),(1.7,3.),(1.5,2.5),(1.,2.5),(.5,3.5)):
        for x0,L in ((.5,4.),(-1.,5.),(1.,4.),(0.,2.)):
            for t in (0,90,30):
                for rb in (.5,.4,.6):
                    k+=1; S=[bx('K',-.5,3.5,0.,3.,0.,2.8),rod('b',(1.,1.5,(z0+z1)/2),Z,t,.5,z1-z0,X),rod('a',(x0+L/2,1.5,2.),(1,0,0),90,rb,L,Z)]
                    scene(f'l{k}_{z0}_{z1}_{x0}_{t}_{rb}',S,['A Tab a b','S =Sab K Tab','A Tba b a','S =Sba K Tba','U V a b','S =Svv K V','S =Slist K a b'])
if WH=='shift':
    # the same edits, the part moved by its frame alone, so that no profile changes; also a pocket of three walls and a square post of three parts at one corner
    zn_gen.out[:]=[]; q.seed(SEED+77); zn_gen.G=np.eye(3)
    def three():
        z=2.; return 'three',[('box',dict(c=[.5,1.5,z],s=[.5,1.,1.5],k=0,t=0)),('box',dict(c=[1.5,.75,z],s=[.5,.75,1.5],k=0,t=0)),('box',dict(c=[1.5,2.,z-q.choice([0.,.5])],s=[.5,.5,2.],k=0,t=0))]
    for k in range(N):
        mode,ps=draw() if k%8 else three(); body=q.choice(['block']*4+['slab','rod']); nm='_'.join(x[0] for x in ps); a=len(zn_gen.out); emit(f's{k}~{mode}_{body}_{nm}~base',ps,body,False); base=zn_gen.out[a:]; j=q.randrange(len(ps)); ax=q.randrange(3)
        for d in (.01,-.01,.2,-.2):
            new=list(base); new[0]=new[0].replace('~base',f'~{d}'); w=new[2+j].split(); w[2+ax]=repr(float(w[2+ax])+d); new[2+j]=' '.join(w); zn_gen.out.extend(new)
print('\n'.join(zn_gen.out))
