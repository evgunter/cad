# CAD_TOLERANCE_EPS from the environment
from lib import *
import collections
for h in (False,True):
    n=collections.Counter(); msgs=collections.Counter()
    for s in TABLE:
        D,Pt=TABLE[s]; doc=newdoc(s); b=plate(doc,"screw.diameter - screw.pitch + 0.05 mm",2.4*Pt,side=2*D) if h else cyl(doc,"screw.diameter",6*Pt)
        t=doc.thread(b,*top(doc,b),SCREW,length=3.3*Pt*mm,fit=.05*mm,hole=h); ev=evaluate(doc); e=err(ev,t.body); c=checks(ev,t)
        k="REFUSED" if e else "hold" if all(x.startswith("OK") for x in c) else "BUILT, "+str(c); n[k]+=1
        if e: msgs[e[:160]]+=1
    print(doc.epsilon,"hole" if h else "shank",dict(n),msgs.most_common(2),flush=True)
