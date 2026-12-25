import random
out=[]
def b(x0,x1,y0,y1,z0,z1): return "b %g %g %g %g %g %g"%(x0,x1,y0,y1,z0,z1)
def sc(id,*st): out.append("; ".join([id,*st]))
def cutasm(id,frm,parts,extra=()):
    n=len(parts); idx=" ".join(str(i+1) for i in range(n))
    # handles: 0 from,1..n parts,n+1 asm,n+2 uni,n+3 cut by asm,n+4 cut by union
    sc(id,frm,*parts,"asm "+idx,"uni "+idx,f"sub 0 {n+1}",f"sub 0 {n+2}",f"vol {n+4}",f"out {n+3}",*extra)
plate=b(-1,1,-1,1,-.1,.1)
# row's poses (author's frame: plate top .1)
for dz in (0,.1,.15):
  for ox in (.33,.2,-.33,.5):
    for oy in (0,.33):
      for hw in (.4,.25):
        cutasm(f"row_{dz}_{ox}_{oy}_{hw}",b(ox-hw,ox+hw,oy-hw,oy+hw,.1-dz,.4),[plate,b(-.2,.2,-.2,.2,.1,.4 if dz else .6)])
# chains: a bar over a plate, both ends over: long edges split twice
for j,(x0,x1) in enumerate([(-2,2),(-2,.5),(-1.5,3)]):
  for k,f in enumerate([b(-3,3.5,-.5,.5,-.05,.25), b(1.2,3.5,-.5,.5,.05,.25), b(-3,3.5,-.1,.5,.05,.25), b(-1.4,1.45,-.5,.5,-.05,.25),b(-3,3.5,-.5,.5,.1,.4),b(-3,3.5,-.5,.5,.15,.4),b(-3,3.5,-.5,.5,.1,.3),b(-3,3.5,-.5,.5,.05,.3),b(-3,-1.2,-.5,.5,.05,.2),b(-3,3.5,.05,.5,.15,.4)]):
    cutasm(f"bar_{j}_{k}",f,[plate,b(x0,x1,-.2,.2,.1,.3)])
# bar over two and three supports
for k,f in enumerate([b(-3,3,-.5,.5,.05,.4),b(-3,3,-.5,.5,.05,.2),b(-.5,.5,-.5,.5,.05,.2),b(-3,3,-.5,-.1,.05,.2),b(-3,3,-.5,.5,.1,.2),b(-1.8,1.8,-.5,.5,.05,.2),b(-.5,3,-.5,.5,-.2,.2)]):
  cutasm(f"bridge2_{k}",f,[b(-1.5,-1,-1,1,-.1,.1),b(1,1.5,-1,1,-.1,.1),b(-2,2,-.2,.2,.1,.3)])
  cutasm(f"bridge3_{k}",f,[b(-1.5,-1,-1,1,-.1,.1),b(1,1.5,-1,1,-.1,.1),b(-.25,.25,-1,1,-.1,.1),b(-2,2,-.2,.2,.1,.3)])
# joined concave seam: A slab, B on it, C an L prism of the same section beside (x-y plan, extruded z)
for t,(c,frs) in enumerate([("p 1 2 0,0 1,0 1,.2 .5,.2 .5,1 0,1",[b(.3,.8,.1,.6,.4,.6),b(.3,.8,.1,.6,.4,1.6),b(.3,.8,.1,.6,1.3,1.6),b(-.2,1.2,-.2,1.2,.4,.6),b(-.2,1.2,-.2,1.2,.4,1.6),b(-.2,1.2,-.2,1.2,-.4,.6),b(-.2,1.2,-.2,1.2,1.4,2.6)])]):
  for k,f in enumerate(frs):
    cutasm(f"ell_{t}_{k}",f,[b(0,1,0,.2,0,1),b(0,.5,.2,1,0,1),c])
    cutasm(f"ell2_{t}_{k}",f,[b(0,1,0,.2,0,1),b(0,.5,.2,1,0,1)])
# equal stacks, stairs
for k,f in enumerate([b(-.5,.5,-.5,.5,.1,.5),b(0,.5,0,.5,.1,.5),b(-.5,.5,-.5,.5,-.1,.5),b(0,.5,-.5,.5,.2,.5)]):
  cutasm(f"stack_{k}",f,[b(-.3,.3,-.3,.3,0,.2),b(-.3,.3,-.3,.3,.2,.6)])
  cutasm(f"stair_{k}",f,[b(-.3,.3,-.3,.3,0,.2),b(-.3,.1,-.3,.3,.2,.6),b(-.3,-.1,-.3,.3,.6,.8)])
  cutasm(f"corner_{k}",f,[b(-.3,.3,-.3,.3,0,.2),b(-.3,0,-.3,0,.2,.6)])
# round bolts, turned blocks
for k,f in enumerate([b(0,.6,-.4,.4,0,.4),b(0,.6,-.4,.4,.1,.4),b(-.4,.4,-.4,.4,0,.4),b(.1,.6,0,.5,0,.4)]):
  cutasm(f"round_{k}",f,[plate,"c 0 0 .2 .1 .6"])
  cutasm(f"roundover_{k}",f,[b(-1,.05,-1,1,-.1,.1),"c 0 0 .2 .1 .6"])
  cutasm(f"turned_{k}",f,[plate,"r -.2 .2 -.2 .2 .1 .6 30 0 0"])
# bolt through its plate (plate with a hole: 4 slabs around -> use sub)
for k,f in enumerate([b(0,.6,-.4,.4,-.05,.4),b(0,.6,-.4,.4,-.3,.4),b(-.4,.4,-.4,.4,0,.4),b(0,.6,.05,.4,-.05,.4),b(0,.6,-.4,.4,.1,.4)]):
  sc(f"through_{k}",f,plate,b(-.2,.2,-.2,.2,-.1,.1),b(-.2,.2,-.2,.2,-.3,.5),"sub 1 2","asm 4 3","uni 4 3","sub 0 5","sub 0 6","vol 8","out 7")
  sc(f"throughhead_{k}",f,plate,b(-.2,.2,-.2,.2,-.1,.1),b(-.2,.2,-.2,.2,-.3,.1),b(-.3,.3,-.3,.3,.1,.3),"sub 1 2","asm 5 3 4","uni 5 3 4","sub 0 6","sub 0 7","vol 9","out 8")
  # assembly as the body, member of union, intersection; split of the cut; cut after a cut
  bolt=b(-.2,.2,-.2,.2,.1,.5)
  sc(f"body_{k}",f,plate,bolt,"asm 1 2","uni 1 2","sub 3 0","sub 4 0","vol 6","out 5")
  sc(f"union_{k}",f,plate,bolt,"asm 1 2","uni 1 2","uni 3 0","uni 4 0","vol 6","out 5")
  sc(f"inter_{k}",f,plate,bolt,"asm 1 2","uni 1 2","int 3 0","int 4 0","vol 6","out 5")
  sc(f"split_{k}",f,plate,bolt,"asm 1 2","sub 0 3","spl 4 .3 0 0 1 .1 0","out 4","out 5")
  sc(f"split2_{k}",f,plate,bolt,"asm 1 2","sub 0 3","spl 4 0 0 .1 0 0 1","out 4","out 5")
  for m,(t,) in enumerate([(b(.4,1,-.1,.1,.2,1),),(b(.1,.7,-.1,.5,.05,.25),),(b(-1,1,-.05,.05,-1,1),)]):
    sc(f"cutaft_{k}_{m}",f,plate,bolt,t,"asm 1 2","uni 1 2","sub 0 4","sub 6 3","sub 0 5","sub 8 3","vol 9","out 7")
    sc(f"cutbef_{k}_{m}",f,plate,bolt,t,"asm 1 2","uni 1 2","sub 0 3","sub 6 4","sub 6 5","vol 8","out 7")
    sc(f"cutlist_{k}_{m}",f,plate,bolt,t,"asm 1 2","uni 1 2","sub 0 4 3","sub 0 5 3","vol 7","out 6")
    sc(f"cutlist2_{k}_{m}",f,plate,bolt,t,"asm 1 2","uni 1 2","sub 0 3 4","sub 0 5 3","vol 7","out 6")
  sc(f"asmcut_{k}",f,plate,bolt,b(-1,1,-.05,.05,-1,1),"asm 1 2","sub 4 3","uni 1 2","sub 6 3","sub 0 5","sub 0 7","vol 9","out 8")
  # a third part standing apart; two groups apart
  cutasm(f"apart_{k}",f,[plate,bolt,b(.35,.45,-.1,.1,.2,.3)])
  cutasm(f"two_{k}",f,[plate,bolt,b(.35,.45,-.1,.1,.2,.3),b(.35,.45,-.05,.05,.3,.6)])
rnd=random.Random(11215)
def disjoint(p,q): return any(p[2*i+1]<=q[2*i]+1e-9 or q[2*i+1]<=p[2*i]+1e-9 for i in range(3))
G=[round(-1+.1*i,1) for i in range(21)]
def iv(g,lo=1,hi=8):
    i=rnd.randrange(len(g)-lo); j=min(len(g)-1,i+rnd.randint(lo,hi)); return g[i],g[j]
def rbox(z=None):
    return (*iv(G,2,12),*iv(G,2,12),*(z or iv(G[8:],1,5)))
GZ=[.2,.3,.4,.5,.6,.7]
# random assemblies: base, on it, and beside/on the others; coarse grid so much is flush
n=0
while n<420:
    base=(-.6,.6,-.6,.6,0,.2); ps=[base]
    for _ in range(rnd.choice([1,1,2,2,3])):
        for _ in range(50):
            on=rnd.choice(ps); z0=on[5] if rnd.random()<.8 else .2
            q=rbox((z0,round(z0+rnd.choice([.1,.2,.3]),1)))
            if all(disjoint(q,p) for p in ps) and q[0]<on[1] and q[1]>on[0] and q[2]<on[3] and q[3]>on[2]:
                ps.append(q);break
    if len(ps)<2: continue
    off=rnd.choice([0,.03]); f=rbox((round(rnd.choice([-.1,0,.1,.2,.3]),1),round(rnd.choice([.35,.4,.5,.6,1.2]),2)))
    f=tuple(round(v+(off if i<4 else 0),3) for i,v in enumerate(f))
    if f[4]>=f[5]: continue
    cutasm(f"rnd_{n}",b(*f),[b(*p) for p in ps]); n+=1
# big blocks that hold everything but the top: every face of the tool is kept
n=0
while n<140:
    base=(-.6,.6,-.6,.6,0,.2); ps=[base]
    for _ in range(rnd.choice([1,2,2])):
        for _ in range(50):
            q=rbox((.2,round(.2+rnd.choice([.1,.2,.3]),1)))
            if all(disjoint(q,p) for p in ps) and q[0]<.6 and q[1]>-.6 and q[2]<.6 and q[3]>-.6: ps.append(q);break
    f=(-2,2,-2,2,-.1 if n%2 else .1,rnd.choice([.25,.3,.35,1]))
    cutasm(f"big_{n}",b(*f),[b(*p) for p in ps]); n+=1
# plain tools: grooves along a tool's edge, merged tops, several tools, chained cuts and unions
for n in range(330):
    k=rnd.choice([2,3,3]); z=lambda: (rnd.choice([.1,.2,.3]),rnd.choice([.4,.5,.6]))
    bs=[rbox(z()) for _ in range(k)]; base=b(-.8,.8,-.8,.8,0,.4)
    idx=range(1,k+1); I=" ".join(map(str,idx))
    m=n%5
    if m==0: sc(f"pl_list_{n}",base,*[b(*x) for x in bs],f"sub 0 {I}",f"out {k+1}")
    elif m==1:
        st=[];prev=0
        for i in idx: st.append(f"sub {prev} {i}"); prev=k+i
        sc(f"pl_chain_{n}",base,*[b(*x) for x in bs],*st,f"out {prev}")
    elif m==2: sc(f"pl_uni_{n}",base,*[b(*x) for x in bs],f"uni {I}",f"sub 0 {k+1}",f"out {k+2}")
    elif m==3: # merged tops first, then a groove
        tops=[b(*x[:4],.2,.4) for x in bs]
        g=b(*iv(G,2,14),*iv(G,1,3),.3,.5)
        sc(f"pl_tops_{n}",base,*tops,g,f"uni 0 {I}",f"sub {k+2} {k+1}",f"out {k+2}",f"out {k+3}")
    else: sc(f"pl_int_{n}",base,*[b(*x) for x in bs],f"uni 1 2",f"int 0 {k+1}",f"uni {k+2} {k}",f"out {k+2}",f"out {k+3}")
open("scenes.txt","w").write("\n".join(out)+"\n"); print(len(out))
