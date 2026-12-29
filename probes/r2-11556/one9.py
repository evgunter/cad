import p9,random; from lib import *; from p3 import oracle
seed=int(sys.argv[1]); rng=random.Random(seed*7919+9); a,b,z,sk=p9.g9(rng)
print("lower",a.rv,a.pr.pts,a.pr.b,a.w); print("upper",b.rv,b.pr.pts,b.pr.b,b.w,b.c,b.t,"z",z,"skew",sk)
N=700; best=(-9,)
for i in range(N):
    for j in range(N):
        x,y=-2+4*(i+.5)/N,-2+4*(j+.5)/N; p,q=a.h(x,y),b.h(x,y)
        if p is not None and q is not None: best=max(best,(p-q-z,x,y))
print("fine grid deepest",best)
