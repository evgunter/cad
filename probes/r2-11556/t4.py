import lib; from lib import *; from p1shapes import *
def show(n,o): print(f"{n:52s} {len(o)} {kinds(o)}",flush=True)
T=rot((0,0,1),.3)
for n,a,b,at in SCENES:
    show(n,two(a,1,b,.5,(at[0],at[1],1))); show(n+" skew",two(a,1,b,.5,(at[0],at[1],1),True)); show(n+" b spun .3",two(a,1,b,.5,(.4,-.1,1),False,Mb=T))
    for z,k in ((1-1e-3,"1mm in"),(1-30*EPS,"30e in"),(1+30*EPS,"30e above"),(1+1e-3,"1mm above")):
        o=two(a,1,b,.5,(at[0],at[1],z)); w="quiet" if not o else "OVERLAP" if any(over(x) for x in o) else "loud"
        if w!=("OVERLAP" if z<1 else "quiet"): print("   ??",n,k,w,o[:1])
