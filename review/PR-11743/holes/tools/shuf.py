from mut import *
d=os.path.expanduser("~/w/shuf"); os.makedirs(d,exist_ok=True)
n=int(sys.argv[1]); P=[]
for p in sys.argv[2:]:
    b=os.path.basename(p)[:-5]
    for k in range(n):
        f=F(p); shuffle(f,k); P.append(save(f,f"{d}/{b}-{k}.step"))
def pts(p):
    f=F(p+".back"); return frozenset(tuple(f.vert(i)) for i in f.r if f.kind(i)=="VERTEX_POINT")
last=None
for p,r in zip(P,read(P,os.environ.get("BIN","head"))):
    q=r.split("\t"); b=os.path.basename(p)
    if q[0]=="OK":
        s=pts(p); D=0
        base=b.split("-")[0]
        if last is None or last[0]!=base: last=(base,s)
        else:
            A=np.array(list(s)); B=np.array(list(last[1])); D=np.sqrt(((A[:,None]-B[None])**2).sum(2)).min(1).max()
        print(b,"OK",q[2],"vertices equal" if s==last[1] else f"vertices differ by {D:.1e}")
    else: print(b,q[0]," ".join(q[3:])[13:190])
