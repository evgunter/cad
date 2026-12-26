"""The excused cases of one kind: python3 look.py what fam file..."""
import sys; from oracle import *
what,fams=sys.argv[1],sys.argv[2]
out=[]
for path in sys.argv[3:]:
    for line in open(path):
        p=line.strip().split(',')
        if p[0] not in fams or not any(s.startswith('excused') for s in p[22:]): continue
        eps=float(p[1]); v=(f(p[2]),f(p[3])); hs,ls=p[4]=='1',p[5]=='1'; host,leg=p[6:14],p[14:22]
        cr,stays,end=judge(host,leg,hs,ls,v,eps)
        x,y=curve(leg,L(1),ls); far=float(np.hypot(x-v[0],y-v[1]))/eps
        real=[(round(c[0]/eps,2),round(min(c[1],c[2])/eps,8)) for c in cr if c[0]>10*eps]
        if what=='end' and end and not real: out.append((far,round(float(stays)/eps,1),p[22:],host[0]+leg[0],p[0]))
        if what=='cross' and real: out.append((max(r[1] for r in real),real,round(far),p[22:],host,leg,p[0]))
out.sort(key=lambda o:-o[0])
print(len(out)); 
for o in out[:14]: print(o)
