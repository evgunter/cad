import sys,collections
def load(p):
    rows=[]
    for l in open(p):
        f=l.rstrip("\n").split("\t")
        if f[0]=="GATE": rows.append(f)
    return rows
D="/tmp/claude-0/rev-horn/dl/"
pairs=[("before/3634.log","after/3665.log"),("before/3635.log","after/3663.log"),("before/3636.log","after/3664.log")]
for b,a in pairs:
    B,A=load(D+b),load(D+a)
    name=B[0][2]; assert A[0][2]==name
    print("==",name,len(B),len(A))
    key=lambda r:(r[6],r[8] if len(r)>8 else "")
    print(" before:",sorted(collections.Counter((r[6].split(" at ")[0]+(" at "+r[6].split(" at ")[1] if " at " in r[6] else "")) for r in B).items()))
    print(" after: ",sorted(collections.Counter(r[6] for r in A).items()))
    moved=collections.defaultdict(list)
    same=0
    for i,(x,y) in enumerate(zip(B,A)):
        assert x[4]==y[4],(i,x,y)   # same body size column
        kx=(x[6],x[7],x[8]); ky=(y[6],y[7],y[8])
        if kx==ky: same+=1
        else: moved[(kx,ky)].append(i)
    print(" same",same,"moved",sum(len(v) for v in moved.values()))
    for (kx,ky),v in sorted(moved.items(), key=lambda kv:kv[1]):
        print("  ",len(v),kx,"->",ky,v)
    tb=sum(float(r[5]) for r in B); ta=sum(float(r[5]) for r in A)
    print(" time %.0f -> %.0f"%(tb,ta))
