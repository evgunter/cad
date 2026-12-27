import sys
from st import *
from mut import eps
for a in sys.argv[1:]:
    p,e=a.split(":"); f=F(p); e=int(e); ad=f.adj()
    if f.kind(e)=="EDGE_CURVE": es=[e]
    elif f.kind(e)=="VERTEX_POINT": es=[x for x in f.edges() if e in (ref(args(f.r[x])[1]),ref(args(f.r[x])[2]))]
    else: print(a,f.kind(e)); es=[x for x in f.edges() if ref(args(f.r[x])[3])==e]
    for x in es:
        A=args(f.r[x]); print(a,f.kind(e),x,"loop" if A[1]==A[2] else "arc",f.r[ref(A[3])][:28].split("(")[0]or"complex", [f.r[ref(args(f.r[q])[2])][:44].split(",")[0] if isinstance(q,int) else q for q in ad[x]], "eps",eps(f))
