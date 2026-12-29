from lib import *
import time
def scallop(n,r,cx=0,ph=0,b=.3):
    return loop([(cx+r*math.cos(ph+2*math.pi*i/n),r*math.sin(ph+2*math.pi*i/n),b) for i in range(n)])
def posts(k,over):
    def b(doc):
        hs=[circ(2*i+1,2*j+1,.4) for i in range(k) for j in range(k)]
        a=ext(doc,1,rect(0,0,2*k,2*k),*hs)
        p=ext(doc,.5,circ(0,0,.3))
        return [(a,ID)]+[(p,slid(2*i+1+(.4 if over else 1),2*j+1+(0 if over else 1) if j<k-1 or over else 2*j+.4,1)) for i in range(k) for j in range(k)]
    return b
sc={'scallop 24 on 24 shifted':lambda doc:[(ext(doc,1,scallop(24,3)),ID),(ext(doc,1,scallop(24,3,.7)),slid(0,0,1))],
 'scallop 24 on 24, wholly over (small)':lambda doc:[(ext(doc,1,scallop(24,3)),ID),(ext(doc,1,scallop(24,1.5)),slid(0,0,1))],
 'scallop 24 beside, no seat (gap .1 above)':lambda doc:[(ext(doc,1,scallop(24,3)),ID),(ext(doc,1,scallop(24,3,.7)),slid(0,0,1.1))],
 '16 posts over rims':posts(4,1)}
for t in (0,1):
  for n,b in sc.items():
    t0=time.time(); s,x,r=check(b,t); print(f'{n:45s} t{t} {time.time()-t0:7.1f}s {s} rec {r} find {len(x)}',flush=True)
