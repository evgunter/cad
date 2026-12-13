import sys, struct
from mpmath import mp, mpf, sin, cos
mp.dps = 60
U = mpf(2)**-53
def f(h): return struct.unpack('>d', bytes.fromhex(h))[0]
worst = {}
def upd(key, val, ln):
    if key not in worst or val > worst[key][0]: worst[key] = (val, ln)
for ln, line in enumerate(open(sys.argv[1])):
    p = line.split(); kind, held = int(p[0]), int(p[1])
    x = [f(h) for h in p[2:]]
    at, ax, ur = x[0:3], x[3:6], x[6:9]
    a, b, c0, s0, th = x[9:14]; P, B = x[14:17], x[17:20]
    m = lambda v: [mpf(t) for t in v]
    at_, ax_, ur_ = m(at), m(ax), m(ur)
    v_ = [ax_[1]*ur_[2]-ax_[2]*ur_[1], ax_[2]*ur_[0]-ax_[0]*ur_[2], ax_[0]*ur_[1]-ax_[1]*ur_[0]]
    t = mpf(th)
    ku, kv = (cos(t)-mpf(c0), sin(t)-mpf(s0)) if held else (cos(t), sin(t))
    seam = held and c0 == 1.0 and s0 == 0.0
    if not held: terms = abs(a)+abs(b); tag = ('centre-ell','circle')[kind]
    elif seam: terms = abs(a)*min(2.0, th*th/2) + abs(b)*min(1.0, abs(th)); tag='arc-seam'
    else: terms = 2*abs(a)+2*abs(b); tag='arc-turned'
    for i in range(3):
        E = at_[i] + mpf(a)*ur_[i]*ku + mpf(b)*v_[i]*kv
        lev = abs(at_[i]) + mpf(terms)
        if lev == 0: 
            if mpf(P[i]) != E: upd((tag,'ZERO-LEVER nonzero err'), float(abs(mpf(P[i])-E)), ln)
            continue
        upd((tag,'actual/lever_i'), float(abs(mpf(P[i])-E)/(U*lev)), ln)
        upd((tag,'bound/lever_i'), float(mpf(B[i])/(U*lev)), ln)
for k in sorted(worst): print(k, '%.3f'%worst[k][0], 'line', worst[k][1])
