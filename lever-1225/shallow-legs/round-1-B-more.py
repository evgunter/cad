import sys,math; sys.path.insert(0,'.')
import sim; from sim import *
from decimal import localcontext
R=9e-9/(32*2**-53)
def trav(up,sl): return [('at',0,0),('toward',.6,.8),('line',up),('toward',.3,-1),('line',up*.8*math.sqrt(1.09)),('toward',1,sl),('aty',sl)]
def dd(p):
    with localcontext() as c:
        c.prec=31; return run(p,'d')[-1]
for ext in (10,100,900):
  for over in (1.0,0.5):
    sl=ext/(over*R); e=w=q=0
    for k in range(200):
        p=trav(ext*(1+.0037*k)/1.75,sl); t=run(p,'d')[-1]
        e=max(e,abs(float(D(run(p,'f')[-1][0])-t[0]))/1e-9); i=run(p,'i')[-1][0]; w=max(w,i.w()/1e-9); q=max(q,abs(float(dd(p)[0]-t[0]))/1e-9)
    print("extent",ext,"lever/R",over,"slope %.2e"%sl,"f64 err %.3g eps  enclosure %.3g eps  31 digits %.2g eps"%(e,w,q))
p=trav(900,1e-6); t=run(p,'d')[-1]; print("traverse 900, 1e-6: 31 digits",float(abs(dd(p)[0]-t[0]))/1e-9,"eps")
# hairpin: line x line fillet corner, legs opening alpha, anchors at 100 m
for al in (1e-2,1e-4,1e-6):
    print("hairpin opening",al,"2*box/chord over R at 1e-9 and least eps:",2*1000/al/R,2*1000/al/3470.6)
