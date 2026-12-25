import itertools,sys
out=[]
def scene(n,*l): out.append("scene "+n); out.extend(l)
XY="0 0 0 1 0 0 0 1 0"
def ring(i,R,r,seam,frame=XY): return f"ring {i} {R} {r} {seam} {frame}"
def both(n,pre,ms,post=()):
    for k,p in enumerate(itertools.permutations(ms)):
        scene(f"{n}/o{k}",*pre,"union U "+" ".join(p),*post,"eval U")
# A caps by box, various cut depth, slab level, ring sizes, frames
for (R,r) in [(1,0.3),(1.2,0.25),(2,0.5)]:
  for s in [0,20,45,75,180]:
    c=R-0.6*r
    pre=[ring("t",R,r,s),f"block k -4 -4 -2 {c} 4 2","sub cap t k",f"block b 0 -3 {0.1*r} 4 3 {2*r}"]
    both(f"A R{R} s{s}",pre,["cap","b"])
# B: cap and block that covers a side (y), oblique
for s in [0,25,90]:
    pre=[ring("t",1,0.3,s),"block k -3 -3 -1 0.75 3 1","sub cap t k","block b 0.9 0.1 -1 3 2 1"]
    both(f"B s{s}",pre,["cap","b"])
# C: ring cut by a cylinder wall (disc), then block
for s in [0,30,120]:
    pre=[ring("t",1,0.3,s),"disc d 0.7 2 -0.8 0 -1 1 0 0 0 1 0","sub arc t d","block b 0.5 -0.5 0.05 2 0.6 1"]
    both(f"C s{s}",pre,["arc","b"])
# D: three members: cap, block, second block
for s in [0,15,60]:
    pre=[ring("t",1,0.3,s),"block k -3 -3 -1 0.8 3 1","sub cap t k","block b 0 -2 0.02 3 2 1","block e 1.1 -0.4 -1 1.25 0.3 0.5"]
    both(f"D s{s}",pre,["cap","b","e"])
# E: two caps and block
for s in [0,60]:
    pre=[ring("t",1,0.3,s),"block k -3 -3 -1 0.8 3 1","sub cap t k","ring u 1 0.3 40 -1.5 0 0 1 0 0 0 1 0","block k2 -5 -3 -1 -0.7 3 1","sub cap2 u k2","block b -2 -0.5 0.05 3 0.4 1"]
    both(f"E s{s}",pre,["cap","cap2","b"])
# F: union of unions
for s in [0,30,60]:
    base=[ring("t",1,0.3,s),"block k -3 -3 -1 0.8 3 1","sub cap t k","block b 0 -2 0.02 3 2 1","block e 1.1 -0.4 -1 1.25 0.3 0.5","block g -0.5 -0.3 0.1 0.9 0.3 0.6"]
    for a in (("cap","b"),("b","cap")):
        for o in ("V e","e V","V g","g V"):
            scene(f"F s{s} {a[0]}/{o.replace(' ','')}",*base,"union V "+" ".join(a),"union U "+o,"eval V U")
    scene(f"F2 s{s}/a",*base,"union V cap b","union W e g","union U V W","eval U")
    scene(f"F2 s{s}/b",*base,"union V b cap","union W g e","union U W V","eval U")
# G: subtract: cap as body / tool, both cut slabs
for s in [0,30,60,200]:
    base=[ring("t",1,0.3,s),"block k -3 -3 -1 0.8 3 1","sub cap t k"]
    scene(f"G s{s} body",*base,"block b 0 -2 0.02 3 2 1","sub S cap b","eval S")
    scene(f"G s{s} body2",*base,"block b 0 0.2 -1 3 2 1","sub S cap b","eval S")
    scene(f"G s{s} tool",*base,"block b 0 -2 0.02 3 2 1","sub S b cap","eval S")
    scene(f"G s{s} tool2",*base,"block b 0.5 -2 -1 3 2 0.05","sub S b cap","eval S")
    scene(f"G s{s} tool2m",*base,"block b 0.5 -2 -1 3 2 0.05","block h 0.9 -0.2 -2 1 0.2 2","sub S b cap h","eval S")
    scene(f"G s{s} tool2mr",*base,"block b 0.5 -2 -1 3 2 0.05","block h 0.9 -0.2 -2 1 0.2 2","sub S b h cap","eval S")
    scene(f"G s{s} int",*base,"block b 0 -2 0.02 3 2 1","inter S b cap","eval S")
    scene(f"G s{s} intr",*base,"block b 0 -2 0.02 3 2 1","inter S cap b","eval S")
# H: whole ring through box / cylinder wall both orders
for s in [0,90,180,270]:
    pre=[ring("t",1,0.3,s),"block b -1.6 -0.45 -0.5 -0.5 0.35 0.5"]
    both(f"H s{s}",pre,["t","b"])
    pre=[ring("t",0.6,0.12,s,"-1 0 1 1 0 0 0 0 1"),"disc b 1 2 0 0 0 1 0 0 0 1 0"]
    both(f"Hc s{s}",pre,["t","b"])
    pre=[ring("t",1,0.3,s),"block w 0.6 -0.2 -1 2 0.2 1","sub gap t w","block b 0.2 -1 0.05 1.4 1 0.6"]
    both(f"Hg s{s}",pre,["gap","b"])
# I collars/cones, slotted, plus block
for s in [0,90]:
  for (r0,r1) in [(1,1),(1.2,0.9)]:
    pre=[f"rev c {r0} {r1} 2 {s} 0 0 0","block q -0.3 -2 0.6 0.4 2 1.3","sub m c q","block b 0.2 -0.5 1 2 0.7 1.6"]
    both(f"I s{s} r{r1}",pre,["m","b"])
    pre=[f"rev c {r0} {r1} 2 {s} 0 0 0","block q 0.3 -0.2 1 2 0.3 3","sub m c q","ring b 1 0.2 30 0 0 0.5 1 0 0 0 1 0"]
    both(f"J s{s} r{r1}",pre,["m","b"])
open(sys.argv[1],"w").write("\n".join(out)+"\n")
print(sum(l.startswith("scene") for l in out))
