"""second sweep: what each of the two defects needs"""
import sys; sys.argv=['x','none']
from zn_gen import *
import itertools
S3=lambda a,b,c:[f'U =U{"".join(p)} '+' '.join(p) for p in itertools.permutations([a,b,c])]
bx=lambda t,h,hz=.6,o=0.: box('b',(o,-hz,0),Y,t,h,h,2*hz,X)
def P(n,t=30,rb=.5,h=.5,R=.7,hz=.6,o=0.,pole=Z,seam=0,rt=0,L=3.,ask='U =Ucab c a b',extra=()):
    scene('pan_'+n,[rod('a',(0,0,0),Z,rt,rb,L,X),bx(t,h,hz,o),ball('c',(0,0,0),R,pole,seam,X)],[ask,*extra])
scene('pan_orders',[rod('a',(0,0,0),Z,0,.5,3.,X),bx(30,.5),ball('c',(0,0,0),.7,Z,0,X)],['U p c a','U q a b','U r c b','U =Upb p b','U =Ubp b p','U =Uqc q c','U =Urc r a','U =Uab a b','U =Ucb c b','U =Uca c a'])
for p in itertools.permutations('abc'): P('order_'+''.join(p),ask=f'U =U{"".join(p)} '+' '.join(p))
for t in (5,15,45,60,75): P(f'turn{t}',t=t)
for h in (.3,.4,.45,.55): P(f'half{h}',h=h); P(f'half{h}_turn0',h=h,t=0)
for rb in (.3,.4): P(f'rod{rb}',rb=rb)
for hz in (.3,.5,.8,1.): P(f'len{hz}',hz=hz)
for R in (.6,.8,1.): P(f'ball{R}',R=R)
for s in (30,90): P(f'seam{s}',seam=s)
P('pole_y',pole=Y); P('off',o=.1); P('short',L=1.2); P('noturn',t=0)
P('int',ask='I =Icab c a b'); P('cut',ask='S =Scab c a b'); P('cut2',ask='S =Sacb a c b')
for r in (.5,.3):
    for i,(pa,pc) in enumerate([(Z,Y),(Y,Z),(Z,X),(X,Z),(X,Y)]):
        n='xyz'[[X,Y,Z].index(pa)]+'xyz'[[X,Y,Z].index(pc)]
        for tn,seam in ((0,0),(30,0)):
            s=[ball('a',(0,0,0),.6,pa,tn,Z if pa!=Z else X),rod('b',(0,0,0),Y,0,r,3.,X),ball('c',(0,0,0),.6,pc,seam,X if pc!=X else Y)]
            scene(f'two_{n}_{r}_{tn}',s,S3('a','b','c')+['I =Iabc a b c','U =Uac a c','I =Iac a c'])
print('\n'.join(out))
