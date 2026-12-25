from more_base import *
from kinds import cross,tilted,ellknife,slant
import pncad
def half(psi,phi,n=2,ph=1.4):
    doc=Doc(); b=PARTS['bore'][0](doc,n,ph); t=doc.insert(Node.split(b,knife(doc,b,(0,0),1,0,psi,phi))); return doc,b,t
def chk(tag,B,ds=(.002,.05,.4)):
    r=[]
    for d in ds:
        try: q=meshcheck(B,d,''); r.append(q if q=='OPEN' else 'ok' if not any(q[1:]) else q[1:])
        except Exception as e: r.append('NOMESH '+str(e)[:140])
    print('  ',tag,r,flush=True)
def near_pts(B,p,d=.05):
    P=[tuple(float(c.meters) for c in q) for q in B.tessellate(d*m).positions]; return [q for q in P if max(abs(a-b) for a,b in zip(p,q))<1e-7]
