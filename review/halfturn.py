"""Sectors from a pole whose two meridians are a half turn apart but for x: one smooth joint at the pole, a sound face at any x."""
from lib import *
i=0
for kap in (0.01,0.1,1.0,1.5,10.0,100.0):
    pl=Place(1.0,kap)
    for s in (-0.99,-0.881,-0.3,0.0,0.3,0.9):
        for x in ('0','1e-10','5e-10','1e-9','2e-9','5e-9','1e-8','2e-8','1e-7','1e-5','-1e-9','-3e-9','-1e-8','-1e-7'):
            u=mp.pi+mpf(x); lp=[parallel(mpf(0),u,s),meridian(u,s,1),meridian(mpf(0),1,s)]
            print(line('half:%d:1:%g:1:%g:%s'%(i,kap,s,x),pl,[lp],[])); i+=1
