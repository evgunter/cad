"""A parallel moved along the axis by a third of the band: how far the f64 area stands from the area inside its feet."""
from lib import *
i=0
for kap in (0.01,0.03,0.1,0.3,1.0,3.0,10.0,100.0):
    pl=Place(1.0,kap)
    for s in (0.05,0.3,0.7,0.95):
        lp,m=cap(mpf(0),mpf(0),mpf(s)); lp[0].pert=lambda pl,c,p,q:(add(c,mul(pl.k,mpf('3e-10'))),p,q)
        print(line('cap-up:%d:1:%g:%g'%(i,kap,s),pl,[lp],[NP])); i+=1
