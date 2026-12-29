# a lip of the lower part that comes back to touch, away from the seat: every touch is on record or a finding
import lib; from lib import *
lib.FAST=False
from p3 import Prof
def show(n,o): print(f"{n:70s} findings {len(o)} {kinds(o)} on record {len(lib.UNPROVEN)}",flush=True)
def low(e,R=1.0,b=0): return loop([(0,-1),(R,-1),(R,e),(.8,-.2,b),(.6,0),(0,0)]) # sharp lip: ring at r=R
def up(r,w): return loop([(0,0),(r,0),(r+.2,w),(r+.2,1),(0,1)])
def sc(e,r,w,c,z=0):
    doc=Doc("q"); put(doc,rev(doc,low(e)),UP); put(doc,rev(doc,up(r,w)),UP,(c,0,z)); return read(doc)[0]
for e in (0,.5*EPS,-.5*EPS,-30*EPS,30*EPS):
    for r,w,c,n in ((1.0,.3,0,"rim on lip ring"),(1.3,.3,0,"lip under the face"),(.7,.3,0,"lip under the wall, clear"),(.7,.3,.3,"rim touches lip ring at a point"),(.75,.1,.4,"rims cross, seat holds none of it"),(.7,1e-3,0,"near-level wall over the lip")):
        show(f"lip {e/EPS:.1f}e; {n}",sc(e,r,w,c))
