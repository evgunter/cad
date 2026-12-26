import math,sys
src=open('inset_docs.py').read().split('def inset')[0]; exec(src)
def u(r,a,b): return a+(b-a)*(r.n()>>11)/float(1<<53)
for part in range(4):
  out=[]
  for seed in range(part,2100,4):
    r=R(((seed*0x123456789abcdef1)&M)^h("wlong")); n=5+r.k(3); ws=[]
    for _ in range(n):
        a=45.0*r.k(8); b=a+r.of([45.0,45.0,90.0]); q1=u(r,.25,.85); q2=u(r,.25,.85); x0=.5+r.k(12)/8; ws.append((a,b,q1,q2,(x0,x0+.125*(1+r.k(11)))))
    ro=[r.k(3) for _ in range(n)]; L=[]
    s=lambda v:0.0 if abs(v)<1e-12 else v
    at=lambda d,l:(2.0+l*s(math.cos(math.radians(d))),1.0+l*s(math.sin(math.radians(d))))
    for i,(a,b,q1,q2,x) in enumerate(ws): L.append(prism(rot([(2.0,1.0),at(a,q1),at(b,q2)],ro[i]%3),x))
    acc=0
    for i in range(1,n): L.append(f"op union {acc} {i}"); acc=len(L)-1
    L.append(prism(rot([(-1.0,-.5),(5.0,-.5),(5.0,1.0),(-1.0,1.0)],ro[0]%4),(-1.0,5.0))); L.append(f"op intersect {acc} {len(L)-1}")
    out.append(f"\n==w{seed} intersect\n"+"\n".join(L))
  open(f"wl{part}.docs","w").write("".join(out))
