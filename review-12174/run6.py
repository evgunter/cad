import sys; sys.path.insert(0,'/root/.local/share/cad-work/review-12174-scratch')
from meet import *
random.seed(9); N=20000; diff=off=mdiff=0
for _ in range(N):
    r0=random.uniform(.3,.8);t=random.uniform(.02,.2);H=random.uniform(1,3); th=1e-5; R=r0-t
    got=[]
    for h0,h1 in ((0.0,t),(H,H-t)):
        wall=((1.0,0.0),0.0,R-1.0*r0-0.0*h0); cap=((0.0,1.0),0.0,h1-0.0*r0-1.0*h0)
        q,_,_=meet((r0,h0),wall,cap); got.append(q[0])
    diff+=got[0]!=got[1]; off+=got[0]!=R
print("a station and a wall, solved by meet: radius differs between the edge's two ends in %d of %d, is not the moved wall's own in %d (main's Cramer: 0 and 0)"%(diff,N,off))
