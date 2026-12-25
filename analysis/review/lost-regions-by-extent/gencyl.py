import random,sys
R=random.Random(int(sys.argv[1])); n=int(sys.argv[2]); out=open(sys.argv[3],'w'); r=R.randint; g=lambda v:repr(round(v,3))
def P(l,z0,dz): return f"0,0,{z0}/1,0,0/0,1,0/{dz}/"+' '.join(f"{g(x)},{g(y)}" for x,y in l)
def B(x0,x1,y0,y1,z0,z1): return P([(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1-z0)
def C(x,y,rad,z0,z1): return f"0,0,{z0}/1,0,0/0,1,0/{z1-z0}/c:{g(x)},{g(y)},{g(rad)}"
for k in range(n):
    X,Y=r(4,7),r(4,7); a,b=r(1,X-1),r(1,Y-1)
    p=R.choice([B(0,X,0,Y,0,2),P([(0,0),(X,0),(X,b),(a,b),(a,Y),(0,Y)],0,2),C(3,3,3.2,0,2)])
    m=[f"p={p}"]
    for i in range(R.choice([2,2,3])):
        z0,z1=R.choice([(0,3),(1,3),(1,4),(2,3)])
        if R.random()<.5: t=C(R.choice([r(0,X),r(0,2*X)/2]),R.choice([r(0,Y),r(0,2*Y)/2]),R.choice([.5,1,1.3,.8]),z0,z1)
        else:
            x0,y0=r(-1,6),r(-1,6); w,h=R.choice([(1,r(3,9)),(r(3,9),1)]); t=B(x0,x0+w,y0,y0+h,z0,z1)
        m.append(f"{'abc'[i]}={t}")
    ks=[x[0] for x in m]
    e=R.choice([f"U({','.join(ks)})"]*3+[f"D(p,U({','.join(ks[1:])}))"])
    out.write(f"c{sys.argv[1]}-{k}; {' & '.join(m)}; {e}\n")
