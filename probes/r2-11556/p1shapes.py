from lib import *
def rr(x0,y0,x1,y1,r):
    b=math.tan(math.pi/8)
    return loop([(x0+r,y0),(x1-r,y0,b),(x1,y0+r),(x1,y1-r,b),(x1-r,y1),(x0+r,y1,b),(x0,y1-r),(x0,y0+r,b)])
def slot(x0,y0,x1,r): return loop([(x0,y0-r),(x1,y0-r,1),(x1,y0+r),(x0,y0+r,1)])
S=lambda x0,y0,x1,y1: loop([(x0,y0),(x1,y0),(x1,y1),(x0,y1)])
C=lambda x,y,r: circle(P((x,y)),Formula.literal(r*m))
sq=S(0,0,4,3); plate=rr(0,0,4,3,.25)
one=loop([(0,0),(4,0),(4,2.75,math.tan(math.pi/8)),(3.75,3),(0,3)])
SCENES=[("rounded alike",plate,rr(0,0,4,3,.25),(0,0)),("rounded on square",sq,rr(0,0,4,3,.25),(0,0)),("one corner alike",one,one,(0,0)),
 ("one corner on square",sq,one,(0,0)),("smaller radius",plate,rr(0,0,4,3,.15),(0,0)),("rounded inside",plate,rr(.5,.5,3,2,.25),(0,0)),
 ("rounded offset",plate,plate,(.5,.5)),("post over edge",sq,C(4,1.5,.5),(0,0)),("post centre",sq,C(2,1.5,.5),(0,0)),("disc cross",C(0,0,1),C(.6,0,1),(0,0)),
 ("disc alike",C(0,0,1),C(0,0,1),(0,0)),("counterbore",C(0,0,.5),C(0,0,1),(0,0)),("disc tangent in",C(0,0,1),C(.5,0,.5),(0,0)),
 ("keyhole: slot on bore tangent",slot(0,0,2,.5),C(0,0,.5),(0,0)),("slot over slot cross",slot(0,0,2,.5),loop([(.5,-1),(1.5,-1),(1.5,1,1),(.5,1)]),(0,0)),
 ("slot flush in square",S(0,-.5,3,.5),slot(.6,0,2,.5),(0,0)),("slot on slot shorter",slot(0,0,3,.5),slot(1,0,2,.5),(0,0)),("half over hole",[sq,C(2,1.5,.5)],S(2,1.2,3.5,2.2),(0,0)),("rounded block flush one side",sq,rr(1,1,3,3,.25),(0,0))]
