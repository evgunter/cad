from lib import *; from p1shapes import *
import time
cfg=ChecksConfig(unproven_coincidence=Advisory.Off,connectedness=Advisory.Off,unused=Advisory.Off)
def g(n,z,r,off,h=.5):
    best=99
    for _ in range(3):
        doc=Doc("g"); put(doc,ext(doc,[S(0,0,n,n)]+[C(i+.5,j+.5,.2) for i in range(n) for j in range(n)],1)); p=ext(doc,C(0,0,r),h)
        for i in range(n):
            for j in range(n): put(doc,p,I,(i+.5+off,j+.5,z))
        assemble_world_copies(doc); t=time.process_time(); ev=evaluate(doc); f=run_checks(doc,ev,cfg).findings; best=min(best,time.process_time()-t)
    return f"{best:.2f}s/{len(f)}"
print(pncad.__file__[-20:],"hover over rims",g(5,1.1,.2,.2),"pegs in holes, clear",g(5,.3,.1,0,2),"seated clear of holes",g(5,1,.05,.4),"over rims",g(5,1,.2,.2))
