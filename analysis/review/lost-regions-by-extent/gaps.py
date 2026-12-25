import sys
eps=float(sys.argv[1]); out=open(sys.argv[2],'w'); g=lambda v:repr(float(v))
def P(l,z0,z1): return f"0,0,{g(z0)}/1,0,0/0,1,0/{g(z1-z0)}/"+' '.join(f"{g(x)},{g(y)}" for x,y in l)
def B(x0,x1,y0,y1,z0,z1): return P([(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1)
p=B(0,8,0,6,0,1)
def di(x,y,r): return [(x-r,y-r),(x,y),(x-r,y+r),(x-2*r,y)]   # corner at (x,y) pointing +x
for k in (0,.5,2,5,8,20):
    e=k*eps
    w=B(4+e,5,-1,7,.5,1.5)                       # wall, a corner k eps short of it
    d=P(di(4,3,.7),.4,1.3)
    c=B(3.8,4.2,2.5,3.5,.6,1.7)                  # covers the near-contact
    n=f"k{k}"
    out.write(f"{n}-corner; p={p} & w={w} & d={d}; U(p,w,d)\n")
    out.write(f"{n}-covered; p={p} & w={w} & d={d} & c={c}; U(p,w,d,c)\n")
    out.write(f"{n}-cuts; p={p} & w={w} & d={d}; D(p,w,d)\n")
    out.write(f"{n}-cut-then-post; p={p} & w={w} & d={d}; U(D(p,w),d)\n")
    out.write(f"{n}-post-then-cut; p={p} & w={w} & d={d}; D(U(p,d),w)\n")
    # the two losses at two heights of the solid: a boss on the top, a wall standing on it with a gap between their solids off the plane
    lean=f"0,3.4,0/1,0,0/0,0,1/0.8/"+' '.join(f"{g(x)},{g(z)}" for x,z in [(2,1),(4,1),(3.5,1.5),(2,1.5)])
    lw=f"0,7,0/1,0,0/0,0,1/8.0/"+' '.join(f"{g(x)},{g(z)}" for x,z in [(4+e,1),(5,1),(5,1.5),(4.5,1.5)])
    out.write(f"{n}-lean; p={p} & w={lw} & d={lean}; U(p,w,d)\n")
    out.write(f"{n}-lean-cut; p={p} & w={w} & d={lean}; U(D(p,w),d)\n")
