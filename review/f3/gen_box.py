"""Boxes and members: a brick known to w. box lines to argv[4], members to argv[5]"""
import sys,math,random
from vol import *
seed,N,eps=int(sys.argv[1]),int(sys.argv[2]),float(sys.argv[3]); r=random.Random(seed)
B,M=open(sys.argv[4],"w"),open(sys.argv[5],"w")
lg=lambda a,b: math.exp(r.uniform(math.log(a),math.log(b)))
for i in range(N):
    k=r.choice([1.5,3,10,100]); a,c=(1.0,1/k) if r.random()<.5 else (1/k,1.0); F=3
    w=eps*r.choice([1e-3,.1,.4,1,3,lg(.01,30)])
    q=r.random()
    # only the brick's ends along z are boxes: its profile's corners share their numbers
    if q<.5:
        off=r.choice([0,0,.5,-.5,2,-2,12,-12,40,-40])*eps; z=a+off; s=[-F,F,-F,F,z,F+1]; what=f"touch off {off/eps}"
    elif q<.8:
        x=r.uniform(.05,.9); z=math.sqrt(1-x*x)-lg(20*eps,.3); s=[x*a,F,-F,F,z*a,F]; what=f"nick {x:.3g} {z!r}"
    else:
        s=[-r.uniform(.3,.95)*a,F,-r.uniform(.3,.95)*c,F,-F,r.uniform(.2,.9)*a]; what="corner"
    print(f"b{i} {what} a {a:.3g} c {c:.3g} w {w/eps:.3g} | egg {a!r} {c!r} wbrick "+" ".join(map(repr,s))+f" {w!r} ops",file=B)
    for j in range(4):
        u=s[:4]+[x+w*r.choice([-1,1,r.uniform(-1,1)])*.999 for x in s[4:]]
        print(f"b{i} {j} | egg {a!r} {c!r} wbrick "+" ".join(map(repr,u))+" 0 ops",file=M)
