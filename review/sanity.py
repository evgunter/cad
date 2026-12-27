from lib import *
import random,sys
o=open(sys.argv[1],'w')
n=0
for kap in (1.0,1.5,10,100,0.1,0.01):
    pl=Place(1.0,kap)
    for t,d in ((0.7,0.3),(0.3,0.95)):
        lp,m=cap(t,0,d); print(line('c%g_%g'%(kap,t),pl,[lp],[]),file=o)
