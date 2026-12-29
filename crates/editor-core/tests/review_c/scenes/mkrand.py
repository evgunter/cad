import random
r=random.Random(11327); S=[]
def iv(vals,lo=.01):
    while True:
        a,b=sorted(r.sample(vals,2))
        if b-a>=lo: return a,b
def f(x): return f"{x:g}"
def box(X,Y,Z): return "slab "+" ".join(f(v) for p in (X,Y,Z) for v in p)
for i in range(30): # ridge: quantised to edge, trim
    g=[.1,.3,.5,.7,.8,.9,1,1.2,1.5]; k=r.choice(["0.3 edge 1 0 1 1 1 1","0.3 edge 1 0 1 1 1 1 , edge 0 1 1 1 1 1","0.3 edge 1 0 1 1 1 1 , edge 0 1 1 1 1 1 , edge 1 1 0 1 1 1"])
    S.append(f"rr{i} | cr | slab 0 1 0 1 0 1 ; {box(iv(g),iv(g),(1,1.4))} | {k}")
for i in range(30): # crease, wall and foot and top
    g=[1.05,1.15,1.3,1.4,1.7,1.9,2,2.2]; z=[0,.2,.5,.8,1]
    w=box((1,r.choice([1.1,1.3,1.5])),iv(g),iv(z)) if r.random()<.5 else box(iv([.2,.7,1,1.1,1.3,1.5]),iv([.2,.7,1,1.1,1.3,1.5]),(1,1.3))
    S.append(f"rc{i} | cr | ell ; {w} | 0.3 edge 1 1 0 1 1 1")
for i in range(20): # rim top
    g=[-.6,-.4,-.3,-.21,-.1,.05,.2,.3,.35,.5,.7]
    S.append(f"rt{i} | cr | rod 0 0 .5 0 1 ; {box(iv(g),iv(g),(1,1.4))} | 0.2 rim 0 0 1 .5")
for i in range(20): # foot
    g=[.5,.6,.8,.9,1.2]; h=[-.9,-.5,-.1,.1,.3,.8]
    S.append(f"rf{i} | cr | both slab -2 2 -2 2 0 1 rod 0 0 .5 .5 2 ; {box(iv(g),iv(h),(1,r.choice([1.1,1.3,1.6])))} | 0.3 rim 0 0 1 .5")
for i in range(30): # room
    g=[1,1.05,1.2,1.3,1.5,1.9]; k=r.choice(["0.3 edge 1 1 1 3 1 1 , edge 1 1 1 1 3 1","0.3 edge 1 1 1 3 1 1 , edge 1 1 1 1 3 1 , edge 1 1 1 1 1 3","0.3 edge 1 1 1 3 1 1"])
    S.append(f"ro{i} | cr | less slab 0 3 0 3 0 3 slab 1 3 1 3 1 3 ; {box(iv(g),iv(g),(1,r.choice([1.1,1.3,1.6])))} | {k}")
for i in range(40): # mixed corners, block on a wall, or on top
    g=[1,1.02,1.05,1.1,1.2,1.4,1.8]; z=[0,.4,.7,.8,.85,.9,.95,1]
    e=["edge 1 1 0 1 1 1","edge 1 1 1 2 1 1","edge 1 1 1 1 2 1"]; k="0.2 "+" , ".join(e if r.random()<.6 else [e[0],r.choice(e[1:])])
    w=box((1,r.choice([1.02,1.1,1.4])),iv(g),iv(z)) if r.random()<.6 else box(iv([.3,.8,.9,1,1.1,1.3]),iv([.3,.8,.9,1,1.1,1.3]),(1,1.3))
    S.append(f"rm{i} | cr | ell ; {w} | {k}")
for i in range(30): # blended alike: two boxes sharing something, each one's or both's edges
    X=r.choice([(0,1),(.5,1),(1,2),(1,1.5)]);Y=r.choice([(0,1),(.4,1),(1,2)]);Z=r.choice([(1,2),(0,1)])
    if X[0]<1 and Y[0]<1: Z=(1,2)
    A=((0,1),(0,1),(0,1));B=(X,Y,Z)
    def edges(P):
        o=[]
        for a in range(3):
            for u in(0,1):
                for v in(0,1):
                    p=[0]*3;q=[0]*3;p[a],q[a]=P[a];b,c=[k for k in range(3) if k!=a];p[b]=q[b]=P[b][u];p[c]=q[c]=P[c][v];o.append((p,q))
        return o
    near=lambda e:min(abs(e[0][0]-1)+abs(e[0][1]-1)+abs(e[0][2]-1),abs(e[1][0]-1)+abs(e[1][1]-1)+abs(e[1][2]-1))<1e-9
    ea=[e for e in edges(A) if near(e)];eb=[e for e in edges(B) if near(e)] or edges(B)
    pick=r.sample(ea,r.choice([1,1,2,3]))+r.sample(eb,min(len(eb),r.choice([1,1,2])))
    k="0.2 "+" , ".join("edge "+" ".join(f(v) for v in p+q) for p,q in pick)
    S.append(f"ra{i} | cr | {box(*A)} ; {box(*B)} | {k}")
open('rand.txt','w').write("\n".join(S)+"\n"); print(len(S))
