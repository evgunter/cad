"""One loop of four arcs whose consecutive edges cross again beside a vertex they share, once at a convex corner and once at
a reflex one: a loop that crosses itself twice, whose turning is a simple loop's."""
from lib import *
def S(x,y,c,k):
    x,y=mpf(x)*k,mpf(y)*k; e=unit(cross(K,c)); g=cross(c,e); r=1+x*x+y*y
    return unit(add(mul(c,(1-x*x-y*y)/r),add(mul(e,2*x/r),mul(g,2*y/r))))
i=0
for kap in (0.01,0.3,1.0,3.0,100.0):
    for c in (sph(0.4,0.3),sph(1.0,0.8)):
        pl=Place(1.0,kap); s=lambda x,y:S(x,y-0.8,c,mpf('0.2'))
        Q,P,X1,X2,B1,B2=s(-1,-1),s(1,-1),s(0,2),s(0,0),s(0,2.6),s(0,.6)
        arc=lambda a,b,c_:Arc(a,c_,cross(sub(b,a),sub(c_,b)))
        lp=[arc(Q,X2,B2),arc(B2,X2,P),arc(P,X1,B1),arc(B1,X1,Q)]
        print(line('curls:%d:%g'%(i,kap),pl,[lp],[])); i+=1
