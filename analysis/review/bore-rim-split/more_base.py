from sp import *
import os
from who2 import at_touch
def run(label,mkbody,c,r,z,psi,phi,deltas=(.002,.05,.4,5.0),ends=None):
    doc=Doc()
    try:
        b=mkbody(doc); t=doc.insert(Node.split(b,knife(doc,b,c,r,z,psi,phi) if not callable(r) else r(doc,b))); ev=evaluate(doc); v0=vol(ev.value(b).body()); hs=ev.value(t).split()
    except Exception as e: print(label,'REF',str(e)[:330]); return
    V=0; res=[]
    for k,h in enumerate(hs):
        if h is None: res.append('empty'); continue
        h.validate(); v=vol(h); V+=v; ms=[]
        for d in deltas:
            try:
                q=meshcheck(h,d,''); ms.append('OPEN' if q=='OPEN' else ('ok' if not any(q[1:]) else q[1:]) if abs(q[0]-v)<max(3*d,.02)*9 else ('VOL',round(q[0],4),round(v,4),q[1:]))
            except Exception as e: ms.append('NOMESH '+str(e)[:90])
        s='same'
        try:
            o=doc.output(t,k); names=ev.all_vertices(o); 
        except Exception as e: names=[]
        try:
            rep=import_step(__import__('pncad').export(ev,o)) if False else None
        except Exception as e: s=str(e)[:80]
        p=None if callable(r) else (c[0]+r*math.cos(phi),c[1]+r*math.sin(phi),z)
        res.append((ms,at_touch(ev,o,p) if p else ''))
    print(label,'vol ok' if abs(V-v0)<1e-8*max(1,v0) else ('VOLUME',V,v0)); [print('    ',x) for x in res]
C=lambda doc,p,r,h,x=0,y=0,z=0,n=None,ph=0: at(doc,cyl(doc,r,h,n,ph),p,x,y,z)
def two_bores(doc):
    p=box(doc,3,2,1); return sub(doc,p,C(doc,p,.7,3,x=-1.2,z=-1),C(doc,p,.7,3,x=1.2,z=-1))
# one plane that touches both rims from one side: tangent line y=-.7 on the bottom
