"""genrest.py <seed> <n> <out> <R|I> : plates with grooves, slots and flush members: R, tools that rest on the top (a
rectangle, an L or a C); I, an intersect of the plate with members flush with its top. No oracle: orders against each other."""
import random,sys
seed,n,out,op=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3],sys.argv[4]; R=random.Random(seed); g=lambda v:repr(float(v)); W,H=9,7
def P(l,z0,dz): return f"0,0,{g(z0)}/1,0,0/0,1,0/{g(dz)}/"+' '.join(f"{g(x)},{g(y)}" for x,y in l)
def rect(x0,x1,y0,y1): return [(x0,y0),(x1,y0),(x1,y1),(x0,y1)]
def cee(x0,x1,y0,y1): m=(y1-y0)/3; return [(x0,y0),(x1,y0),(x1,y0+m),(x0+1,y0+m),(x0+1,y1-m),(x1,y1-m),(x1,y1),(x0,y1)]
def ell(x0,x1,y0,y1): return [(x0,y0),(x1,y0),(x1,y0+1),(x0+1,y0+1),(x0+1,y1),(x0,y1)]
def groove(ax,c,a,b,wl,wr):
    l=[(c,2),(c-wl,-1),(c+wr,-1)]; q=' '.join(f"{g(x)},{g(z)}" for x,z in l)
    return f"0,{g(b)},0/1,0,0/0,0,1/{g(b-a)}/{q}" if ax=='y' else f"{g(a)},0,0/0,1,0/0,0,1/{g(b-a)}/{q}"
def notch(c,wl,wr,a,b): return f"0,{g(b)},0/1,0,0/0,0,1/{g(b-a)}/"+' '.join(f"{g(x)},{g(z)}" for x,z in [(-1,-1),(c-wl,-1),(c,2),(c+wr,-1),(10,-1),(10,3),(-1,3)])
T=open(out+'.txt','w')
for k in range(n):
    m=["p="+P(rect(0,W,0,H),0,2)]; wid=[.5,.75,1.25,1.5,1.75,2.25]; R.shuffle(wid); c=R.randint(2,6); ks=['p']
    for i in range(R.choice([2,3,3])):
        nm='abc'[i]; ks.append(nm); r=R.random()
        if op=='I':
            if i==0 or r<.4: a=R.choice([-1,1]); m.append(f"{nm}={notch(R.choice([c,c+1]),wid[i],wid[i+1],a,R.choice([4,6,8]))}")
            else: x0=R.choice([-1,1,2]); y0=R.choice([-1,1,2]); m.append(f"{nm}={P(R.choice([rect,ell,cee])(x0,R.choice([6,8,10]),y0,R.choice([5,6,8])),-1,R.choice([3,3,5]))}")
        elif i==0 or r<.4:
            a=R.choice([-1,0,1,2,3]); m.append(f"{nm}={groove('y',c,a,R.choice([3,4,5,6,8]) if a<3 else 8,wid[i],wid[i+1])}")
        elif r<.8:
            x0=R.choice([0,1,c-1,c,c-2]); y0=R.choice([0,1,2,3]); m.append(f"{nm}={P(R.choice([rect,rect,ell,cee])(x0,x0+R.choice([2,3,4]),y0,y0+R.choice([2,3,4.5])),2,2)}")
        else: x0=R.choice([-1,1,2]);y0=R.choice([.5,2.5,4.5]); m.append(f"{nm}={P(rect(x0,R.choice([5,10]),y0,y0+1),1,2)}")
    T.write(f"{op}{seed}-{k}; {' & '.join(m)}; {'I' if op=='I' else 'M'}({','.join(ks)})\n")
