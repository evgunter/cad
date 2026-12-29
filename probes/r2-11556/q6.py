import sys; sys.argv=["q1",".5"]
from q1 import *
SP=float(os.environ.get("SPIN","0"))
def run(g,sunk,b=0,kind="edge",r=.5):
    doc=Doc("a"); a=puck(doc,b,r); p=plate(doc,g,kind); put(doc,p,I,(0,0,-1)); put(doc,a,mul(rot((0,0,1),SP),UP),(0,0,-sunk*EPS)); return read(doc)[0]
for sp in (0,.6,1.3,2.5):
    SP=sp
    for sunk in (0,.5):
        o=run(.5*math.sqrt(EPS),sunk); print("spin",sp,"sunk",sunk,kinds(o) if o else "QUIET")
for s in run(.5*math.sqrt(EPS),0): print(s[:260])
