out=[]
def L(n,t,pts,ops,hol): out.append(f"{n} ; {t} ; {pts} ; {' ; '.join(ops)} = {' ; '.join(hol)}")
import math
for t in (1,2):
    # plain bodies for use
    L("ell",t,"38,15,10",["+box 0 40 0 15 0 20","+box 0 15 0 40 0 20"],[f"+box {t} {40-t} {t} 15 {t} {20-t}",f"+box {t} {15-t} {t} {40-t} {t} {20-t}"])
    # cone parts of a turn: flat cuts give hyperbolas
    for a in (90,120,180,270):
        L(f"cone-{a}",t,f"{15*math.cos(math.radians(a/2)):.4f},10,{-15*math.sin(math.radians(a/2)):.4f}",[f"+turn {a} 0,0 20,0 10,20 10,40 0,40"],[])
        L(f"cone-flared-{a}",t,f"{15*math.cos(math.radians(a/2)):.4f},30,{-15*math.sin(math.radians(a/2)):.4f}",[f"+turn {a} 0,0 25,0 25,20 10,20 20,40 0,40"],[])
        L(f"step-{a}",t,f"{10*math.cos(math.radians(a/2)):.4f},30,{-10*math.sin(math.radians(a/2)):.4f}",[f"+turn {a} 0,0 20,0 20,10 10,10 10,40 0,40"],[])
    for (r,off,cut) in ((8,0,0),(8,0,-5),(8,0,6),(8,5,0),(8,8,0),(14,0,0),(6,6,3)):
        L(f"tee-{r}-{off}-{cut}",t,"-14,30,-14 14,30,-14",["+cyly 0 0 0 20 -40 40",f"+cylx 0 0 {off} {r} 0 45",f"&box -50 50 -50 50 -50 {cut}"],
          [f"+cyly 0 0 0 20 {-40+t} {40-t}",f"+cylx 0 0 {off} {r-t} 0 {45-t}",f"&box -50 50 -50 50 -50 {cut-t}"])
        L(f"teecutx-{r}-{off}-{cut}",t,"-14,30,-14 14,30,-14",["+cyly 0 0 0 20 -40 40",f"+cylz 0 0 0 {r} -45 0",f"&box -50 {9+cut/3} -50 50 -50 5"],
          [f"+cyly 0 0 0 20 {-40+t} {40-t}",f"+cylz 0 0 0 {r-t} {-45+t} 0",f"&box -50 {9+cut/3-t} -50 50 -50 {5-t}"])
    # a branch near the end of a pipe, whole: foot is a quartic hole. ends within t
    for e in (0.5,1.5,3):
        L(f"tee-end-{e}",t,"-14,0,-14 14,0,-14",["+cyly 0 0 0 20 -40 40",f"+cylx 0 {40-8-e} 0 8 0 45"],[])
    # hole with a slanted cylinder through a stepped half shaft: quartic hole near step
    for k in (0.5,1.5,3):
        L(f"halfstep-round-hole-{k}",t,"0,38,-10",["+turn 180 0,0 20,0 20,10 10,10 10,40 0,40",f"-cylz 0 {10+k+4} 0 4 -30 10"],
          [f"+turn 360 0,{t} {20-t},{t} {20-t},{10-t} 10,{10-t} 10,{40-t} 0,{40-t}",f"&box -50 50 -50 50 -50 {-t}",f"-cylz 0 {10+k+4} 0 {4+t} -50 50"])
    # slanted flat riser on a cylinder: ellipse edges
    L("rod-slant-riser",t,"0,-15,30 1,-15,30",["+cylz 0 0 0 15 0 40","+prism 0 12 -20,-25 20,-25 20,0 -20,0"],[])
print("\n".join(out))
