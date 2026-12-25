import math
H=math.pi/2
out=[]
def abut(name,R,d,ln,h,s0=0.0,thru=False):
    # big circle about (0,-R), small about (0,-(R-d)), tangent inside at (0,0)
    r=R-d
    a0=s0/R; phi=ln/R
    b0=s0/r; phj=ln/r
    # q on the small circle at arc s0 to the right of the top
    q=(r*math.sin(b0), -r+r*math.cos(b0))
    if thru:
        X=f"C 0.0 {-R!r} {R!r} {H-a0-phi!r} {H-a0+phi!r} S {q[0]!r} {-h!r}"
        ona="E0"
    else:
        X=f"C 0.0 {-R!r} {R!r} {H-a0-phi!r} {H-a0!r} S {q[0]!r} {-h!r} S 0 0"
        ona="V1"
    Y=f"C 0.0 {-r!r} {r!r} {H-b0!r} {H-b0-phj!r} S {q[0]+ln!r} {h!r} S 0 0"
    out.append(f"F {name} | {X} | {Y} | {q[0]!r} {q[1]!r} | {ona} | V0")
for R,d in ((1000.0,0.1),(1.0,1e-6),(10.0,1e-5),(1.0,1e-4)):
    reach=R*math.sqrt(2e-9/d)   # where the two stand 1 eps apart
    for frac in (0.1,0.3,0.6,3.0,30.0):
        ln=frac*reach
        if ln/R>1.2: continue
        for thru in (False,True):
            for s0f in (0.0,0.2):
                s0=s0f*reach if frac<1 else 0.0
                if s0f and frac>=1: continue
                out.append(None)
                abut(f"abut_R{R:g}_d{d:g}_len{frac:g}_s{s0f:g}_{'thru' if thru else 'cut'}",R,d,ln,min(0.5*ln,0.3),s0,thru)
open('special.txt','w').write("\n".join(o for o in out if o)+"\n")
