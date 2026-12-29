"""re-read: a revolved puck, foot radius 1, whose wall leaves the foot at angle b (deg), by a notched plate's edge (or corner)
at gap g from the rim, away from the seat. Truth: distance of the edge/corner to the wall in the radial section."""
from lib import *
import itertools
def puck(doc,b,r):
    a=math.radians(b)
    if r is None:
        q=(1+.4*math.cos(a),.4*math.sin(a),0); bul=0
    else:
        sw=math.radians(80 if b<30 else 40); c=2*r*math.sin(sw/2); d=a+sw/2
        q=(1+c*math.cos(d),c*math.sin(d),0); bul=math.tan(sw/4)
    top=q[1]+.3
    return rev(doc,loop([(0,0),(1,0,bul),q,(q[0],top),(0,top)]))
def plate(doc,g,kind):
    x=1+g
    side={"edge":[(x,2),(x,-.8)],"corner":[(x+2,2),(x,0),(x+.8,-.8),],"arc":[(x+.15,1.2,math.tan(.25)),(x+.15,-.6),(x+.15,-.8)]}[kind]
    if kind=="arc":
        # bulging toward the puck: an arc through (x,0)
        h=.7; s=.2; side=[(x+s,h,s/h),(x+s,-h),(x+s,-.8)]
    pts=[(-2,-2),(4,-2),(4,2)]+([(x+s,2)] if kind=="arc" else [])+side+[(-2,-.8)]
    return ext(doc,loop(pts),1)
def dist(b,r,g,sunk):
    # section: point (g,0) against wall from (0,-sunk)
    a=math.radians(b); z=sunk
    if r is None:
        return g*math.sin(a)-z*math.cos(a) if g*math.cos(a)+z*math.sin(a)>0 else -9
    # centre of the arc, left of the start direction
    cx,cy=-r*math.sin(a),r*math.cos(a); X,Y=g-cx,z-cy
    # d = hypot - r computed stably
    s=(g*g+z*z-2*(g*cx+z*cy))
    return s/(math.sqrt(X*X+Y*Y)+r)
if __name__=="__main__":
    bad=0;n=0;q=0; tight=1e9
    r=None if sys.argv[1]=="cone" else float(sys.argv[1])
    for kind in sys.argv[2].split(","):
      for b in map(float,sys.argv[3].split(",")):
        for g in map(eval,sys.argv[4].split(",")):
          for sunk in map(float,sys.argv[5].split(",")):
            for sk in ((False,True) if len(sys.argv)<7 else (True,)):
              doc=Doc("q1"); a=puck(doc,b,r); p=plate(doc,g,kind)
              put(doc,p,I,(0,0,-1),sk); put(doc,a,mul(rot((0,0,1),.6),UP),(0,0,-sunk*EPS),sk)
              out,ev=read(doc); n+=1
              d=dist(b,r,g,sunk*EPS)/EPS
              if not out:
                  q+=1; tight=min(tight,d)
                  if d<1.0001: bad+=1
              print(kind,"b",b,"g/eps %.3g"%(g/EPS),"sunk",sunk,"T" if sk else "-","d/eps %.3g"%d,kinds(out) if out else "QUIET","<<<<BAD" if not out and d<1.0001 else "",flush=True)
    print("n",n,"quiet",q,"bad",bad,"least d of a quiet one",tight)
