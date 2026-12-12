import struct, sys, subprocess
from mpmath import mp, mpf, sqrt, fabs
mp.dps = 60
f = lambda h: mpf(struct.unpack(">d", bytes.fromhex(h))[0])
dot = lambda x, y: sum(p*q for p, q in zip(x, y))
seen=set()
for l in open(sys.argv[1]):
    p = l.rstrip("\n").split("\t")
    eps, keps = mpf(p[1]), mpf(p[2])
    center=[f(x) for x in p[3].split()]; a=[f(x) for x in p[4].split()]; n=sqrt(dot(a,a)); a=[x/n for x in a]
    big, small = f(p[5]), f(p[6]); c=[f(x) for x in p[7].split()]; rs=f(p[8])
    q=[x-y for x,y in zip(c,center)]; h=dot(q,a); perp=[x-y*h for x,y in zip(q,a)]; rho=sqrt(dot(perp,perp))
    best=None
    for side in (1,-1):
        core=[cc + pp/rho*big*side for cc,pp in zip(center,perp)]
        d=sqrt(sum((x-y)**2 for x,y in zip(c,core)))
        for lv,sgn in ((small+rs,1),(fabs(small-rs), -1 if rs>small else 1)):
            g=fabs(d-lv)
            if best is None or g<best[0]:
                # touch point: on the sphere, along c->core
                t=[cx+(kx-cx)/d*rs for cx,kx in zip(c,core)]
                best=(g,t,side,lv)
    g,t,side,lv=best
    dec=p[9]
    if 'ESC' in dec: continue
    sign = 'Zero' if 'st_critical_gap:Zero' in dec else 'Positive' if 'st_critical_gap:Positive' in dec else None
    wrong = (sign=='Zero' and g>=keps) or (sign=='Positive' and g<=eps)
    key=(p[-1],p[8])
    if wrong and key not in seen:
        seen.add(key)
        inbox = all(fabs(x)<=1000 for x in t)
        tor_in = all(fabs(x)+big+small<=1000 for x in center)
        print(p[-1], p[8], "gap", mp.nstr(g,5), "read", sign, "touch", [round(float(x),1) for x in t], "touch in box", inbox, "torus ball in box", tor_in, "R", round(float(big),2), "r", round(float(small),2), "rs", round(float(rs),2))
