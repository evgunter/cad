from lib import *
import sys
from cuts import rnd,k
R=lambda:rnd(0,0,40,30,5)
MM=1e-3
def mmloop(f): return f
def two(a,ha,b,hb,at,turn=0,tilt=0):
    def f(doc):
        A=ext(doc,ha,a()); B=ext(doc,hb,b())
        fr=turnframe((0,0,1),turn,at)
        if tilt: fr=fmul(fr,turnframe((0,1,0),tilt,(0,0,0)))
        return [(A,ID),(B,fr)]
    return f
rp=lambda:rnd(0,0,4,3,.5); sq=lambda:rect(0,0,4,3)
cases={
 'two rounded plates, seated':two(rp,1,rp,.5,(0,0,1)),
 'same, sunk 0.001':two(rp,1,rp,.5,(0,0,.999)),
 'same, 0.001 above':two(rp,1,rp,.5,(0,0,1.001)),
 'same, sunk 3 eps (typing 0.999999997)':two(rp,1,rp,.5,(0,0,1-3e-9)),
 'same, turned 5 deg':two(rp,1,rp,.5,(.2,-.1,1),math.radians(5)),
 'same, tilted 0.01 deg':two(rp,1,rp,.5,(0,0,1),0,math.radians(.01)),
 'post hung over edge':two(sq,1,lambda:circ(4,1.5,.5),.5,(0,0,1)),
 'post sunk .001':two(sq,1,lambda:circ(4,1.5,.5),.5,(0,0,.999)),
 'post beside plate, touching side at a line':two(sq,1,lambda:circ(4.5,1.5,.5),.5,(0,0,.2)),
 'post beside the plate standing level with its top':two(sq,1,lambda:circ(4.5,1.5,.5),.5,(0,0,1)),
 'disc on disc':two(lambda:circ(0,0,1),1,lambda:circ(.6,0,1),1,(0,0,1)),
 'disc on disc, z forgotten (0)':two(lambda:circ(0,0,1),1,lambda:circ(.6,0,1),1,(0,0,0)),
}
for n,b in (cases.items() if __name__=='__main__' else ()):
    s,x,r=check(b,0); print('==',n,'->',s,'records',r)
    for l in sorted(set(check.full))[:4]: print('    *',l[:640])
    if s=='QUIET' and check.co: print('    (coincidence)',check.co[0])
