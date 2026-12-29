from lib import *; from p1shapes import *
import time
def grid(n,off,r=.2):
    doc=Doc("g"); L=n*1.0
    holes=[C(i+.5,j+.5,.2) for i in range(n) for j in range(n)]
    put(doc,ext(doc,[S(0,0,L,L)]+holes,1))
    post=ext(doc,C(0,0,r),.5)
    for i in range(n):
        for j in range(n): put(doc,post,I,(i+.5+off,j+.5,1))
    assemble_world_copies(doc)
    cfg=ChecksConfig(unproven_coincidence=Advisory.Off,connectedness=Advisory.Off,unused=Advisory.Off)
    out=[]
    for f in ("","noseats","","noseats"):
        os.environ["R2_FAULT"]=f; t=time.process_time(); ev=evaluate(doc); r=run_checks(doc,ev,cfg).findings; out.append(f"{f or 'head'} {time.process_time()-t:.2f}s/{len(r)}")
    return out
for n in (3,5):
    print(n,"over rims",grid(n,.2)); print(n,"clear of holes",grid(n,.45,.05)); print(n,"above nothing touching",end=" "); 
    print()
