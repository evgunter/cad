"""the two defects of main at their smallest: sweeps of each property"""
import sys; sys.argv=['x','none']
from zn_gen import *
import itertools
S3=lambda a,b,c:[f'U =U{"".join(p)} '+' '.join(p) for p in itertools.permutations([a,b,c])]
# rod along Z; box along `d` turned t; ball with its axis along `pole`
for d,dn in ((Y,'y'),(X,'x'),(Z,'z')):
    for t in (0,30,45,90):
        for pole,pn in ((Y,'y'),(X,'x'),(Z,'z')):
            for rt in (0,30):
                ref=Y if d==X else X; rp=Y if pole==X else X
                rs=[rod('a',(0,0,0),Z,rt,.5,3.,X),box('b',-np.array(d)*.6,d,t,.5,.5,1.2,ref),ball('c',(0,0,0),.7,pole,0,rp)]
                scene(f'panic_{dn}{t}_pole{pn}_rod{rt}',rs,['U =Ucab c a b'])
for turn in (0,10,30,90,180):
    for r in (.5,.3):
        for pole,pn in ((Y,'y'),(Z,'z')):
            rs=[ball('a',(0,0,0),.6,pole,turn,X),rod('b',(0,0,0),Y,0,r,3.,X),ball('c',(0,0,0),.6,pole,0,X)]
            scene(f'pole_{turn}_{r}_{pn}',rs,S3('a','b','c')+['I =Iabc a b c','U =Uac a c','I =Iac a c','S =Sac a c'])
print('\n'.join(out))
