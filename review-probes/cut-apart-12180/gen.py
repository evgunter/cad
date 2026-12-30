"""gen.py <set>: unions, cuts and meets that leave a planar face whose boundary cuts it apart at a point"""
import sys,os; sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'../names-12230')); WH=sys.argv[1]; sys.argv=['x','none']
from zn_gen import *
import zn_gen; which=WH
q=random.Random(7)
def pr(i,pts,z0,z1): return f'ext {i} {fr(((0.,0.,z0),X,Y))} {z1-z0!r} '+' '.join(f'{p[0]!r},{p[1]!r},{(p[2] if len(p)>2 else 0.)!r}' for p in pts)
def bx(i,x0,x1,y0,y1,z0,z1): return pr(i,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1)
def dia(i,cx,cy,rx,ry,z0,z1,turn=0): return pr(i,[(cx-rx,cy),(cx,cy-ry),(cx+rx,cy),(cx,cy+ry)],z0,z1)
def cyl(i,cx,cy,r,z0,z1,turn=0): return f'rod {i} {fr(((cx,cy,z0),)+tuple(tuple(v) for v in (rot(Z,turn)@np.array(X,float),rot(Z,turn)@np.array(Y,float))))} {r!r} {z1-z0!r}'
def orders(ids,n):
    a=list(itertools.permutations(ids)); return a if len(a)<=n else [tuple(ids),tuple(ids[::-1])]+q.sample(a,n-2)
def U(name,S,ids,n=6,more=()):
    for o in orders(ids,n):
        t=''.join(o); scene(f'{name}',S+list(more and []),[f'U =U{t} {" ".join(o)}'])
def UU(name,S,ids,n=6): scene(name,S,[f'U =U{"".join(o)} {" ".join(o)}' for o in orders(ids,n)])
def SS(name,S,frm,ids,n=6): scene(name,S,[f'S =S{"".join(o)} {frm} {" ".join(o)}' for o in orders(ids,n)])
wall=lambda i='w',h=3.:bx(i,0.,4.,0.,4.,0.,h)
plate=lambda i='p',e=6.:bx(i,0.,e,0.,4.,-1.,0.)
POSES=[('id',np.eye(3),np.zeros(3)),('z30',rot(Z,30),np.array([.3,-.2,.1])),('x90',rot(X,90),np.zeros(3)),('tip',rot((1,2,3),37),np.array([.3,-.7,1.1]))]
def posed(f):
    for n,R,t in POSES: zn_gen.G,zn_gen.T=R,t; f(n)
    zn_gen.G,zn_gen.T=np.eye(3),np.zeros(3)
if which=='posts':
    def f(n):
        for h in (3.,2.,5.): UU(f'post{h}_{n}',[wall(),plate(),dia('t',5.,2.,1.,1.,0.,h)],'wpt')
        UU(f'flat_{n}',[wall(),plate(),pr('t',[(4.,2.),(5.,1.),(6.,1.5),(6.,2.5),(5.,3.)],0.,3.)],'wpt')
        UU(f'edge_{n}',[wall(),plate(),pr('t',[(4.,1.5),(5.,1.),(6.,2.),(5.,3.),(4.,2.5)],0.,3.)],'wpt')
        for r in (0,30,90): UU(f'rod{r}_{n}',[wall(),plate(),cyl('t',5.,2.,1.,0.,3.,r)],'wpt')
        UU(f'lens_{n}',[wall(),plate(),pr('t',[(4.,2.,.3),(6.,2.,.3)],0.,3.)],'wpt')
        UU(f'sunk_{n}',[wall(),plate(),dia('t',5.,2.,1.,1.,-1.5,3.)],'wpt')
        UU(f'half_{n}',[wall(),plate(),dia('t',5.,2.,1.,1.,-.5,3.)],'wpt')
        UU(f'end_{n}',[bx('w',0.,4.,1.,2.,0.,3.),plate(),pr('t',[(4.,2.),(5.,1.),(6.,2.),(5.,3.)],0.,3.)],'wpt')
        UU(f'disc_{n}',[bx('w',-1.,0.,-1.,1.,0.,3.),cyl('p',0.,0.,2.,-1.,0.,15),dia('t',1.,0.,1.,.4,0.,3.)],'wpt')
    posed(f)
elif which=='many':
    for k in (2,3,4):
        for kind in ('dia','mix','rod'):
            S=[bx('w',0.,4.,0.,2.*k,0.,3.),bx('p',0.,6.,0.,2.*k,-1.,0.)]; ids='wp'
            for j in range(k):
                c=1.+2*j; i='tuvx'[j]; ids+=i
                S.append(cyl(i,5.,c,1.,0.,3.,20*j) if kind=='rod' or (kind=='mix' and j%2) else dia(i,5.,c,1.,.7,0.,3.))
            if kind=='rod': S=[l for l in S]
            UU(f'many{k}_{kind}',S,ids,10)
    # touching posts in a chain across a wide strip
    UU('chain2',[wall(),bx('p',0.,8.,0.,4.,-1.,0.),dia('t',5.,2.,1.,1.,0.,3.),dia('u',7.,2.,1.,1.,0.,3.)],'wptu',24)
    UU('chain2r',[wall(),bx('p',0.,8.,0.,4.,-1.,0.),cyl('t',5.,2.,1.,0.,3.),dia('u',7.,2.,1.,1.,0.,2.)],'wptu',24)
    # a ring of posts, corner to corner: an island
    for m,(a,b) in {'ring':(1.,1.),'ringflat':(1.,.6)}.items():
        S=[bx('p',-4.,4.,-4.,4.,-1.,0.)]; ids='p'
        for j,(cx,cy) in enumerate([(1.5,0.),(0.,1.5),(-1.5,0.),(0.,-1.5)]):
            i='tuvx'[j]; ids+=i; s=[(cx,cy-1.5),(cx+.5,cy),(cx,cy+1.5),(cx-.5*b,cy)] if cx else [(cx-1.5,cy),(cx,cy-.5),(cx+1.5,cy),(cx,cy+.5*b)]
            S.append(pr(i,s,0.,1.))
        UU(m,S,ids,16)
    # two bent walls, one or two corners
    P=bx('p',0.,8.,0.,8.,-1.,0.)
    A1=[(1.,4.),(1.,1.),(7.,1.),(7.,4.),(6.,4.),(6.,2.),(2.,2.)]; B1=[(1.,4.),(2.,6.),(6.,6.),(6.,4.),(7.,4.),(7.,7.),(1.,7.)]
    A2=[(1.,4.),(1.,1.),(7.,1.),(7.,4.),(6.,2.),(2.,2.)]; B2=[(1.,4.),(2.,6.),(6.,6.),(7.,4.),(7.,7.),(1.,7.)]
    for m,A,B in (('bent1',A1,B1),('bent2',A2,B2)):
        UU(m,[P,pr('a',A,0.,1.),pr('b',B,0.,1.)],'pab')
        # holes of the plate, in the island and outside
        for n,hs in {'in':[(4.,4.)],'out':[(.5,.5)],'both':[(4.,4.),(.5,.5),(3.,3.)],'rim':[(2.5,2.5)]}.items():
            H=[cyl(f'h{k}',x,y,.3,-2.,1.,40) for k,(x,y) in enumerate(hs)]
            scene(f'{m}_hole_{n}',[bx('P',0.,8.,0.,8.,-1.,0.),pr('a',A,0.,1.),pr('b',B,0.,1.)]+H,['S p P '+' '.join(f'h{k}' for k in range(len(hs)))]+[f'U =U{"".join(o)} {" ".join(o)}' for o in orders('pab',6)])
elif which=='holes':
    def f(n):
        for m,hs in {'left':[(5.,.5)],'right':[(5.,3.5)],'two':[(5.,.5),(5.,3.5)],'three':[(4.6,.5),(5.4,.5),(5.,3.5)]}.items():
            for sq in (0,1):
                H=[(bx(f'h{k}',x-.2,x+.2,y-.2,y+.2,-2.,.5) if sq else cyl(f'h{k}',x,y,.25,-2.,.5,30)) for k,(x,y) in enumerate(hs)]
                scene(f'hole_{m}{sq}_{n}',[wall(),plate('P'),dia('t',5.,2.,1.,1.,0.,3.)]+H,['S p P '+' '.join(f'h{k}' for k in range(len(hs)))]+[f'U =U{"".join(o)} {" ".join(o)}' for o in orders('wpt',6)])
        # posts from a hole's rim: round and square holes
        for sq in (0,1):
            for m,ts in {'one':[(5.,2.,'R')],'two':[(5.,2.,'R'),(1.,2.,'L')],'top':[(5.,2.,'R'),(3.,3.5,'T')]}.items():
                P=[bx('P',0.,6.,0.,4.5,-1.,0.),bx('h',2.,4.,1.,3.,-2.,.5) if sq else cyl('h',3.,2.,1.,-2.,.5,25)]; ids='p'
                for k,(x,y,s) in enumerate(ts):
                    i='tuv'[k]; ids+=i
                    if s=='T': P.append(pr(i,[(3.,3.),(3.4,3.7),(3.,4.5),(2.6,3.7)],0.,1.))
                    else: P.append(dia(i,x,y,1. if sq or 1 else 1.,.5,0.,1.))
                if s!='T' and m=='one' or True: scene(f'rim_{m}{sq}_{n}',P,['S p P h']+[f'U =U{"".join(o)} {" ".join(o)}' for o in orders(ids,6)])
        # a hole whose rim passes through the pinch at the plate's edge or the wall's foot
        scene(f'atrim_{n}',[wall(),plate('P'),bx('h',4.5,5.5,2.,3.,-2.,.5),pr('t',[(4.,2.),(5.,1.),(6.,2.)],0.,3.)],['S p P h']+[f'U =U{"".join(o)} {" ".join(o)}' for o in orders('wpt',6)])
        scene(f'atrim2_{n}',[wall(),plate('P'),bx('h',4.5,5.5,2.,3.,-2.,.5),pr('t',[(4.,2.),(4.6,1.),(5.,2.)],0.,3.),pr('u',[(5.,2.),(5.5,1.),(6.,2.)],0.,3.)],['S p P h']+[f'U =U{"".join(o)} {" ".join(o)}' for o in orders('wptu',12)])
    posed(f)
elif which=='near':
    for e in (0.,1e-10,-1e-10,5e-10,2e-9,-2e-9,5e-9,-5e-9,2e-8,-2e-8,1e-6,-1e-6,1e-4,-1e-4,1e-2,-1e-2):
        for m,(a,b) in {'w':(e,0.),'e':(0.,e),'we':(e,e)}.items():
            UU(f'near_{m}{e}',[wall(),plate(),pr('t',[(4.+a,2.),(5.,1.),(6.+b,2.),(5.,3.)],0.,3.)],'wpt')
        UU(f'near_rod{e}',[wall(),plate(),cyl('t',5.,2.,1.+e,0.,3.,10)],'wpt')
elif which=='cuts':
    def f(n):
        B=bx('b',0.,6.,0.,4.,-3.,0.)
        for m,ps in {'one':[dia('t',3.,2.,3.,1.,-1.,1.)],'two':[dia('t',1.5,2.,1.5,1.,-1.,1.),dia('u',4.5,2.,1.5,1.,-1.,1.)],'deep':[dia('t',1.5,2.,1.5,1.,-1.,1.),dia('u',4.5,2.,1.5,1.,-2.,1.)],'thru':[dia('t',1.5,2.,1.5,1.,-4.,1.),dia('u',4.5,2.,1.5,1.,-1.,1.)],'round':[cyl('t',1.,2.,1.,-1.,1.,20),dia('u',4.,2.,2.,1.,-1.,1.)],'rods':[cyl('t',1.5,2.,1.5,-1.,1.,20),cyl('u',4.5,2.,1.5,-1.,1.,70)],'three':[dia('t',1.,2.,1.,1.,-1.,1.),dia('u',3.,2.,1.,1.,-1.,1.),dia('v',5.,2.,1.,1.,-1.,1.)],'ring':[pr('t',[(1.,2.),(3.,.5),(5.,2.),(3.,1.)],-1.,1.),pr('u',[(5.,2.),(3.,3.5),(1.,2.),(3.,3.)],-1.,1.)],'slot':[bx('t',0.,3.,1.5,2.,-1.,1.),bx('u',3.,6.,2.,2.5,-1.,1.)]}.items():
            ids='tuv'[:len(ps)]
            SS(f'cut_{m}_{n}',[B]+ps,'b',ids)
            # one after another, and the pockets filled by a union of the rest
            if len(ids)==2: scene(f'cutseq_{m}_{n}',[B]+ps,['S c b t','S =Stu c u','S d b u','S =Sut d t','U m t u','S =Sm b m'])
        # a meet that leaves the same: a slab with a bow-tie
        for m,pts in {'bow':[(0.,0.),(6.,0.),(6.,4.),(0.,4.)]}.items():
            scene(f'meet_{n}',[B,pr('a',[(0.,0.),(3.,2.),(0.,4.)],-1.,1.),pr('c',[(6.,4.),(3.,2.),(6.,0.)],-1.,1.),bx('k',0.,6.,0.,4.,-3.,-1.)],['U m a c k','I =Ibm b m','I =Imb m b','U m2 k c a','I =Ibm2 b m2'])
    posed(f)
elif which=='more':
    S0=lambda:[wall(),plate(),dia('t',5.,2.,1.,1.,0.,3.)]
    for o in orders('wpt',6):
        t=''.join(o); B=f'U r {" ".join(o)}'
        def g(n,S,A): scene(f'{n}_{t}',S0()+S,[B]+A)
        both=lambda k:[f'S =S{k} r {k}',f'S =S{k}r {k} r',f'U =U{k} r {k}',f'U =U{k}r {k} r',f'I =I{k} r {k}',f'I =I{k}r {k} r']
        g('clear',[bx('k',4.5,5.5,-.5,.5,-2.,1.)],both('k'))
        g('hole',[cyl('k',5.,.5,.3,-2.,1.,30)],both('k'))
        g('holeR',[cyl('k',5.,3.5,.3,-2.,1.,30)],both('k'))
        g('atE',[bx('k',5.5,6.5,1.5,2.5,-2.,1.)],both('k'))
        g('atEc',[bx('k',5.5,6.5,2.,2.5,-2.,1.)],both('k'))
        g('atW',[bx('k',3.5,4.5,1.5,2.5,-2.,1.)],both('k'))
        g('cover',[bx('k',4.,6.,0.,4.,0.,1.)],both('k'))
        g('coverL',[bx('k',4.,6.,0.,1.,0.,1.)],both('k'))
        g('topoff',[bx('k',-1.,7.,-1.,5.,1.,4.)],both('k'))
        g('strip',[bx('k',-1.,7.,-1.,5.,-.5,4.)],both('k'))
        g('under',[bx('k',4.2,5.8,-1.,5.,-2.,-.5)],both('k'))
        g('trench',[bx('k',5.8,7.,-1.,5.,-.3,4.)],both('k'))
        g('split_mid',[],['P =Pz r 0. 0. -.5 0. 0. 1.','P =Pz1 r 0. 0. 1. 0. 0. 1.'])
        g('split_thru',[],['P =Py r 0. 2. 0. 0. 1. 0.','P =Py1 r 0. 1.5 0. 0. 1. 0.','P =Px r 5. 0. 0. 1. 0. 0.','P =Pd r 6. 2. 0. 1. 1. 0.','P =Pt r 0. 0. 0. 0. 0. 1.'])
        g('fil_vert',[],['F =Fv r .2 5. 1. 0. 5. 1. 3.'])
        g('fil_edgeL',[],['F =Fe r .1 6. 0. 0. 6. 2. 0.'])
        g('fil_edgeR',[],['F =Fr r .1 6. 4. 0. 6. 2. 0.'])
        g('fil_end',[],['F =Fn r .1 4. 0. 0. 6. 0. 0.','F =Fc r .1 6. 0. -1. 6. 0. 0.'])
        g('fil_foot',[],['F =Ff r .1 5. 1. 0. 6. 2. 0.','F =Fg r .1 4. 0. 0. 4. 2. 0.'])
        g('pair',[],['S c r t','U =Uct c t','U =Utc t c','U =Urt r t','I =Irp r p','I =Ipr p r','S =Srp r p','S =Srw r w'])
elif which=='merge':
    for m,c in {'mid':2.,'low':1.5,'lower':.7,'high':3.2}.items():
        for po,D in {'dia':lambda:dia('t',5.,2.,1.,1.,0.,3.),'rod':lambda:cyl('t',5.,2.,1.,0.,3.,20)}.items():
            UU(f'plates_{m}_{po}',[wall(),bx('p',0.,6.,0.,c,-1.,0.),bx('r',0.,6.,c,4.,-1.,0.),D()],'wprt',24)
    UU('plates_x',[wall(),bx('p',0.,5.,0.,4.,-1.,0.),bx('r',5.,6.,0.,4.,-1.,0.),dia('t',5.,2.,1.,1.,0.,3.)],'wprt',24)
    UU('plates_level',[wall(),bx('p',0.,6.,0.,2.,-1.,0.),bx('r',0.,6.,2.,4.,-2.,0.),dia('t',5.,2.,1.,1.,0.,3.)],'wprt',24)
    UU('walls2',[bx('w',0.,4.,0.,2.,0.,3.),bx('v',0.,4.,2.,4.,0.,3.),plate(),dia('t',5.,2.,1.,1.,0.,3.)],'wvpt',24)
    UU('walls2b',[bx('w',0.,4.,0.,2.,0.,3.),bx('v',0.,4.,2.,4.,0.,2.),plate(),dia('t',5.,2.,1.,1.,0.,3.)],'wvpt',24)
    UU('halves',[wall(),plate(),pr('t',[(4.,2.),(5.,1.),(6.,2.)],0.,3.),pr('u',[(6.,2.),(5.,3.),(4.,2.)],0.,3.)],'wptu',24)
    UU('same_heights',[wall(),bx('p',0.,6.,0.,4.,-1.,0.),dia('t',5.,2.,1.,1.,0.,3.),bx('r',6.,7.,0.,4.,-1.,0.)],'wprt',24)
    UU('sameL',[wall(),bx('p',0.,6.,0.,4.,-1.,0.),dia('t',5.,2.,1.,1.,0.,3.),bx('r',6.,7.,0.,1.5,-1.,0.)],'wprt',24)
    UU('roof',[wall(),plate(),dia('t',5.,2.,1.,1.,0.,3.),bx('r',0.,6.,0.,4.,3.,4.)],'wprt',24)
    B=bx('b',0.,6.,0.,4.,-3.,0.)
    for po,T in {'dia':[dia('t',1.5,2.,1.5,1.,-1.,1.),dia('u',4.5,2.,1.5,1.,-1.,1.)],'bar':[dia('t',3.,2.,3.,1.,-1.,1.),bx('u',1.,2.,-1.,5.,-.5,1.)]}.items():
        scene(f'joined_{po}',[bx('a',0.,6.,0.,2.,-3.,0.),bx('c',0.,6.,2.,4.,-3.,0.)]+T,['U b a c','S =Stu b t u','S =Sut b u t','S a1 a t u','S c1 c t u','U =Uac a1 c1','U =Uca c1 a1'])
elif which=='seams':
    # plates, posts and walls in parts, the joints falling anywhere about the post, round and flat, in poses
    for k in range(130):
        n,R,t=q.choice(POSES); zn_gen.G,zn_gen.T=R,t; u=lambda a,b:round(q.uniform(a,b),2)
        c=q.choice([u(.3,3.7),1.,3.,1.5,2.5]); po=q.choice(['dia','rod','rod','lens','flat']); r=q.choice([1.,1.,.8]); L=4.+2*r
        D={'dia':dia('t',4.+r,2.,r,.7,0.,3.),'rod':cyl('t',4.+r,2.,r,0.,3.,q.choice([0,20,70,180])),'lens':pr('t',[(4.,2.,.4),(L,2.,.4)],0.,3.),'flat':pr('t',[(4.,2.),(4.+r,1.),(L,1.6),(L,2.4),(4.+r,3.)],0.,3.)}[po]
        m=q.choice(['pp','pp','ww','px','third']); S=[wall(),D]; ids='wt'
        if m=='pp': S+=[bx('p',0.,L,0.,c,-1.,0.),bx('r',0.,L,c,4.,-1.,0.)]; ids+='pr'
        elif m=='ww': S=[bx('w',0.,4.,0.,c,0.,3.),bx('v',0.,4.,c,4.,0.,q.choice([3.,2.])),D,bx('p',0.,L,0.,4.,-1.,0.)]; ids='wvtp'
        elif m=='px': S+=[bx('p',0.,4.+r*c/4,0.,4.,-1.,0.),bx('r',4.+r*c/4,L,0.,4.,-1.,0.)]; ids+='pr'
        else: S+=[bx('p',0.,L,0.,4.,-1.,0.),bx('r',L,L+1,0.,c,-1.,0.)]; ids+='pr'
        UU(f'seam{k}_{m}_{po}_{c}_{r}_{n}',S,ids,8)
elif which=='seamrod':
    for c in (.7,1.5,2.3,2.5,2.8,3.2,3.5):
        for tu in range(0,180,15):
            S=[wall(),cyl('t',5.,2.,1.,0.,3.,tu),bx('p',0.,6.,0.,c,-1.,0.),bx('r',0.,6.,c,4.,-1.,0.)]
            scene(f'sr_{c}_{tu}',S,['U =Uwrtp w r t p','U =Uwtrp w t r p','U =Uwptr w p t r','U =Uwprt w p r t'])
elif which=='row':
    for k in (4,10,20):
        S=[bx('w',0.,4.,0.,2.*k,0.,3.),bx('p',0.,6.,0.,2.*k,-1.,0.)]; ids=['w']
        for j in range(k): ids.append(f't{j}'); S.append(dia(ids[-1],5.,1.+2*j,1.,.7,0.,3.))
        scene(f'row{k}',S,['U =Uw '+' '.join(ids+['p'])])
elif which=='curved':
    Yd=lambda i,ry,x0,x1,z=2.,rz=1.:f'ext {i} {fr(((x0,0.,z),Y,Z))} {x1-x0!r} '+' '.join(f'{a!r},{b!r},0.0' for a,b in ((-ry,0.),(0.,-rz),(ry,0.),(0.,rz)))
    c=cyl('c',0.,0.,1.,0.,4.,15)
    for m,co in {'collars':[cyl('a',0.,0.,1.5,0.,1.,50),cyl('b',0.,0.,1.5,3.,4.,80)],'boxes':[bx('a',-1.5,1.5,-1.5,1.5,0.,1.),bx('b',-1.5,1.5,-1.5,1.5,3.,4.)]}.items():
        for ry in (.3,.6):
            UU(f'bar_{m}_{ry}',[c]+co+[Yd('e',ry,-2.,2.)],'cabe',24)
            UU(f'pegs_{m}_{ry}',[c]+co+[Yd('e',ry,.5,2.),Yd('f',ry,-2.,-.5)],'cabef',40)
    # half columns: the wall between two flats, cut apart by one peg between the collars
    h=pr('c',[(0.,-1.,1.),(0.,1.,0.)],0.,4.)
    UU('half',[h,bx('a',-.5,1.5,-1.5,1.5,0.,1.),bx('b',-.5,1.5,-1.5,1.5,3.,4.),Yd('e',.4,.2,2.)],'cabe',24)
    UU('halfr',[h,bx('a',-.5,1.5,-1.5,1.5,-1.,0.),bx('b',-.5,1.5,-1.5,1.5,4.,5.),Yd('e',.4,.2,2.,2.,2.)],'cabe',24)
    UU('halfe',[h,bx('a',-.5,1.5,-1.5,1.5,-1.,0.),Yd('e',.4,.2,2.,2.,2.)],'cae',6)
elif which=='pairs':
    # one cut or meet that itself leaves the divided face: the operand's section comes to a point there
    for k in range(150):
        n,R,t=q.choice(POSES); zn_gen.G,zn_gen.T=R,t; S=[];A=[]
        e=0.
        left=q.choice(['box','box','rodL','low','two']); 
        if left=='box': S.append(bx('l',0.,3.,0.,4.,-2.,1.)); A.append('U L l')
        elif left=='rodL': S.append(cyl('l',2.,2.,1.,-2.,1.,q.choice([0,20,90,180]))); A.append('U L l')
        elif left=='low': S+=[bx('l',0.,3.,0.,2.,-2.,1.),bx('l2',0.,3.,2.,4.,-2.,.5)]; A.append('U L l l2')
        else: S+=[bx('l',0.,3.,0.,2.,-2.,1.),bx('l2',0.,3.,2.,4.,-2.,1.)]; A.append('U L l l2')
        r=q.choice(['tip','tip','rodR','dia'])
        if r=='tip': S.append(pr('r',[(3.,2.),(6.,q.choice([0.,1.])),(6.,q.choice([4.,3.]))],-2.,1.))
        elif r=='rodR': S.append(cyl('r',4.,2.,1.,-2.,1.,q.choice([0,20,90,180])))
        else: S.append(dia('r',4.5,2.,1.5,1.,-2.,1.))
        A.append('U B L r' if q.random()<.5 else 'U B r L')
        a=q.choice(['slab','slab','hole','step','wedge','stub','twoslab'])
        S.append(bx('sa',-1.,7.,-1.,5.,-1.,0.))
        if a=='slab': A.append('U K sa')
        elif a=='hole': S.append(cyl('sh',q.choice([1.,3.,4.6]),q.choice([1.,3.]),.3,-3.,2.,30)); A.append('S K sa sh')
        elif a=='step': S.append(bx('sb',-1.,q.choice([3.,4.,2.]),-1.,5.,0.,.5)); A.append('U K sa sb')
        elif a=='wedge': S.append(pr('sb',[(3.,2.),(5.,-1.),(1.,-1.)],0.,.4)); A.append('U K sa sb')
        elif a=='stub': S.append(bx('sb',-1.,7.,-1.,2.,0.,.5)); A.append('U K sa sb')
        else: S.append(bx('sb',-1.,7.,-1.,2.,-1.,0.)); S[-2]=bx('sa',-1.,7.,2.,5.,-1.,0.); A.append('U K sa sb')
        # the complement cut by the rest gives the same faces
        S.append(bx('z',-1.,7.,-1.,5.,-3.,3.)); A.append('S Z z B')
        A+=['I =Ikb K B','I =Ibk B K','S =Skz K Z','S =Sbk B K','S =Skb K B']
        scene(f'pair{k}_{left}_{r}_{a}_{n}',S,A)
elif which=='edit':
    for m,(xs) in {'e':[5.5,5.9,6.,6.2]}.items():
        for x in xs: UU(f'edit_{m}_{x}',[wall(),plate(),pr('t',[(4.,2.),(5.,1.),(x,2.),(5.,3.)],0.,3.)],'wpt')
        for x in (4.3,4.1,4.,3.9): UU(f'edit_w_{x}',[wall(),plate(),pr('t',[(x,2.),(5.,1.),(6.,2.),(5.,3.)],0.,3.)],'wpt')
print('\n'.join(zn_gen.out))
