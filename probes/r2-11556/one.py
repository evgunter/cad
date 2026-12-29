import p3,p5,random; from lib import *
seed=int(sys.argv[2]); m=sys.argv[1]
rng=random.Random(seed*7919+(3 if m=="p3" else 5)); a,b,z,sk=(p3.g3 if m=="p3" else p5.g5)(rng)
print("lower",a.rv,a.pr.pts,a.pr.b,a.w); print("upper",b.rv,b.pr.pts,b.pr.b,b.w,b.c,b.t,"z",z,"skew",sk)
for f in ("","noseats"):
    os.environ["R2_FAULT"]=f; doc=Doc("f"); put(doc,a.build(doc),UP,(0,0,0),sk); put(doc,b.build(doc),mul(rot((0,0,1),b.t),UP),(b.c[0],b.c[1],z),sk); r=read(doc)[0]; print(f or "head",kinds(r)); [print("  ",x[:260]) for x in r[:6]]
