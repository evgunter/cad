import sys; A_=sys.argv[1:]
from split import *
P=[]
for p in A_:
    f0=F(p); b=os.path.basename(p)[:-5]
    es=[e for e in f0.edges() if args(f0.r[e])[1]==args(f0.r[e])[2] and f0.kind(f0.curve3(ref(args(f0.r[e])[3])))=="CIRCLE"]
    print(b,"closed circles",es)
    if not es: continue
    e=es[0]; ci=f0.curve3(ref(args(f0.r[e])[3])); a=args(f0.r[ci]); ax=args(f0.r[ref(a[1])]); o=f0.pt(ref(ax[1])); z=f0.pt(ref(ax[2])); r=float(a[2]); v=f0.vert(ref(args(f0.r[e])[1])); x=v-o; y=np.cross(z,x)
    for q in (.04,.4,.5,.6,.96):
        th=2*np.pi*q
        for lie in ("honest","flip1","flip2","flipboth"):
            f=F(p); e2=split(f,e,o+np.cos(th)*x+np.sin(th)*y)
            if lie in("flip1","flipboth"): f.r[e]=f.r[e].replace(".T.",".F.")
            if lie in("flip2","flipboth"): f.r[e2]=f.r[e2].replace(".T.",".F.")
            P.append(save(f,f"{out}/flip-{b}-{q}-{lie}.step"))
for r in read(P,os.environ.get("BIN","head")): print(r[:260].replace("/root/w/split/",""))
