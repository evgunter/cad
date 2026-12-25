"""genkeel.py <seed> <n> <out>: grooves, wedges and blocks whose edges and tips lie in or end on a plate's faces."""
import random,sys
R=random.Random(int(sys.argv[1])); n=int(sys.argv[2]); o=open(sys.argv[3],'w'); g=lambda v:repr(float(v)); r=R.choice
def P(l,z0,z1): return f"0,0,{g(z0)}/1,0,0/0,1,0/{g(z1-z0)}/"+' '.join(f"{g(x)},{g(y)}" for x,y in l)
def B(x0,x1,y0,y1,z0,z1): return P([(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1)
def SY(l,y0,y1): return f"0,{g(y1)},0/1,0,0/0,0,1/{g(y1-y0)}/"+' '.join(f"{g(x)},{g(z)}" for x,z in l)   # runs along y
def SX(l,x0,x1): return f"{g(x0)},0,0/0,1,0/0,0,1/{g(x1-x0)}/"+' '.join(f"{g(y)},{g(z)}" for y,z in l)     # runs along x
cuts=[-1,1,2,3,4,5,7]
def keel(up):
    w1,w2=r([1,1.5,2]),r([1,1.5,2]); c=r([2,3,4]); a,b=sorted(R.sample(cuts,2)); t=5 if up else -1
    l=[(c,2),(c-w1,t),(c+w2,t)]; l=l if not up else [l[0],l[2],l[1]]
    return (SY if R.random()<.7 else SX)(l,a,b)
for k in range(n):
    m=[f"p={B(0,8,0,6,0,2)}"]; up=R.random()<.35; q=r([2,2,2,3])
    for i in range(q):
        if i==2 and R.random()<.5:
            x,y=r([1,2,3,4]),r([1,2,3,4]); m.append(f"c={B(x,x+r([1,3]),y,y+r([1,2]),r([1,0,2]),r([3,4]))}")
        else: m.append(f"{'abc'[i]}={keel(up)}")
    ks=[x[0] for x in m]
    e=f"U({','.join(ks)})" if up else r([f"M({','.join(ks)})"]*3+[f"D(p,U({','.join(ks[1:])}))"])
    o.write(f"g{sys.argv[1]}-{k}; {' & '.join(m)}; {e}\n")
