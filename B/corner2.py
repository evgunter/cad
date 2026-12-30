# corner in 3-D, straight ends: difference from the unchamfered corner, volume in t^3; and is every point over the mouth level?
import numpy as np
from corner import P,Z,X,Y,O,h,side,ch,cut
def st(fs):
    B=np.all([P@n-c>=0 for n,c in fs],0); M=np.zeros_like(B)
    for n,c in fs:
        w=B&(P@n-c<=1)
        if n[2]<-1e-9:  # leans in: (x,y) at depth 1 must be within the wall too
            w&=(Z<-1)|((X*n[0]+Y*n[1]-n[2]-c)<=1)
        M|=w
    return M
for nm,s in(('upright',[side(0,0),side(1,0)]),('5in/upright',[side(0,5),side(1,0)]),('15in/10out',[side(0,15),side(1,-10)])):
    b=st(s)
    for k,ex in(('one',lambda c:[ch(0,c)]),('both',lambda c:[ch(0,c),ch(1,c)]),('corner',lambda c:[cut(c)])):
        print(nm,k,[round(float((st(s+ex(c))^b).sum()*h**3),3) for c in(.02,.1,.2,.4,.8)])
