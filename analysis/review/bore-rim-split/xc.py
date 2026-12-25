from kinds import *
def one(label,mk,kn,where=False):
    doc=Doc(); b=mk(doc); t=doc.insert(Node.split(b,kn(doc,b))); ev=evaluate(doc)
    try: hs=ev.value(t).split()
    except Exception as e: print(label,'REF',str(e)[:260]); return
    G=[]
    for k in(0,1):
        o=doc.output(t,k); g=collections.defaultdict(list)
        for v in ev.all_vertices(o):
            try: q=tuple(round(float(c.meters),7) for c in ev.vertex_position(o,v))
            except Exception: q='tied'
            g[q].append(S_(v))
        G.append({q:s for q,s in g.items() if len(s)>1 or any(x[1] in('"Outside"','"Inside"') for x in s)})
    print(label,'built',G)
from who2 import S as S_

import sys
i=int(sys.argv[1])
J=[lambda:one('cross, touch .3',cross,lambda d,b:knife(d,b,(0,0),.6,0,.3,.4)),lambda:one('cross, .02 further in .3',cross,lambda d,b:knife(d,b,(0,0),.58,0,.3,.4)),lambda:one('cross, .02 out .3',cross,lambda d,b:knife(d,b,(0,0),.62,0,.3,.4)),
 lambda:[one(f'elliptic {psi}',slant,ellknife(0,1,1,.4,psi+math.pi,lambda x:1.5+.5*x)) or one(f'elliptic- {psi}',slant,ellknife(0,1,1,.4,-psi,lambda x:1.5+.5*x)) or one(f'tilted {psi}',tilted,ellknife(0,.8/.9284766908852593,.8,.7,psi)) for psi in(.3,1.2)]]
J[i]()
