import numpy as np
T=np.array([[0,0],[.1,0],[0,.1]]); c=T.mean(0)
mid=lambda g:((T@g).max()+(T@g).min())/2
ex,ey=np.eye(2)
print('mm/rad: mid ex',1e3*mid(ex),'ey',1e3*mid(ey),'both',1e3*mid(ex+ey),'sum',1e3*(mid(ex)+mid(ey)),'mean',1e3*c@ex,1e3*c@ey,1e3*c@(ex+ey))
for g in([1e-17,0],[0,1e-17],[1e-17,1e-17],[1e-17,-1e-17]):
    g=np.array(g); v=T@g; hi=np.flatnonzero(v==v.max());lo=np.flatnonzero(v==v.min())
    # tangent of the middle by ex when direction noise is g (ties: first / last)
    print(g,[1e3*(T[hi[i]]+T[lo[j]])[0]/2 for i,j in((0,0),(-1,-1))])
for g in(ex,ey,-ex-ey):
    v=T@g; print('far from mean/spread',max(v.max()-c@g,c@g-v.min())/(v.max()-v.min()))
