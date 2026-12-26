"""Joints with nothing beside them that the reader names more of."""
import sys; from oracle import *
for path in sys.argv[1:]:
    for line in open(path):
        p=line.strip().split(',')
        if p[0]=='1' or not any(s=='joined-root' for s in p[22:]): continue
        eps=float(p[1]); v=(f(p[2]),f(p[3])); hs,ls=p[4]=='1',p[5]=='1'; host,leg=p[6:14],p[14:22]
        cr,stays,end=judge(host,leg,hs,ls,v,eps)
        if not [c for c in cr if c[0]>10*eps] and not end:
            print(p[0],p[1],[(round(c[0]/eps,2),c[1]/eps,c[2]/eps) for c in cr],'stays',round(float(stays)/eps,1),p[22:],host,leg)
