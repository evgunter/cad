"""z2's M1 again: small caps by a pole whose plane leans within the band, every edge EXACTLY on the
spheroid; whole, in two arcs, and as a wedge from the pole."""
from lib import *
i=0
def foot(t,d,u):
    aa,bb=mp.cos(t),mp.sin(t)*mp.cos(u); th=mp.atan2(bb,aa)+mp.acos(d/mp.hypot(aa,bb)); return (mp.sin(th)*mp.cos(u),mp.sin(th)*mp.sin(u),mp.cos(th))
for kap in (1.5,3.0,10.0,30.0,100.0,0.1):
    for a in (1.0,0.2):
        pl=Place(a,kap)
        for d in ('0.99','0.9999','0.999999'):
            for tilt in ('1e-10','3e-10','1e-9','2e-9','1e-8','1e-7'):
                t,dd=mpf(tilt),mpf(d); lp,m=cap(t,mpf(0),dd); id='%g:%s:%s'%(kap,d,tilt)
                print(line('whole:%d:1:%s:%g'%(i,id,a),pl,[lp],[NP]))
                A,B=foot(t,dd,mpf('0.3')),foot(t,dd,mpf('2.5'))
                print(line('twoarcs:%d:1:%s:%g'%(i,id,a),pl,[[Arc(A,B,m),Arc(B,A,m)]],[NP]))
                e=lambda u:(mp.cos(u),mp.sin(u),mpf(0))
                w=[Arc(NP,A,cross(NP,e(mpf('0.3')))),Arc(A,B,m),Arc(B,NP,cross(e(mpf('2.5')),NP))]
                print(line('wedge:%d:1:%s:%g'%(i,id,a),pl,[w],[])); i+=1
