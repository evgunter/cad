import sys, collections
from oracle import *
def cls(m, eps, K=10): return 'Z' if m <= eps else ('B' if m < K*eps else 'P')
def across(datum, swing, eps, names):
    swing = abs(swing)
    k = cls(abs(datum)+swing, eps)
    if k == 'Z': return 0, None
    if k == 'B': return None, "Escalated:"+names[0]
    k2 = cls(max(abs(datum)-swing, F(0)), eps)
    if k2 != 'P': return None, "Escalated:"+names[1]
    return (1 if datum > 0 else -1), None
def torus(x, stored, tl_scale):
    eps = F(x[0]); q = x[1:4]; n = x[4:7]; R = x[16]; r = x[17]; ext = x[18]
    c = stored[0:3]; a = stored[3:6]
    an = dot(a,n); d = dot(sub(q,c), n)
    if cls(abs(an)*ext, eps) == 'Z':
        s, err = across(d, r*an, eps, ["pt_axis_plane_gap","pt_axis_plane_gap_floor"])
        if err: return err
        if s == 0: return "MeridianCircles"
        if cls(abs(d), eps) == 'B': return "Escalated:pt_spiric_off_axis"
        s, err = across((R-r)-abs(d), an*ext, eps, ["pt_spiric_two_ovals","pt_spiric_two_ovals_floor"])
        if err: return err
        return "SpiricOvals" if s == 1 else "Err:RoutesToGeneralRung"
    sn = fsqrt(dot(cross(a,n),cross(a,n))); tl = (R+r)*tl_scale
    if cls(sn*tl, eps) != 'Z': return "Err:RoutesToGeneralRung"
    h = d/an
    s, err = across(r-abs(h), sn*tl, eps, ["pt_cap_gap","pt_cap_gap_floor"])
    if err: return err
    return {1:"ConcentricCircles", 0:"TangentCircle", -1:"Empty"}[s]
B = [l.split() for l in open(sys.argv[1])]
H = [l.rstrip("\n").split("\t") for l in open(sys.argv[2])]
Bs = [l.rstrip("\n").split("\t") for l in open(sys.argv[3])]
tot = collections.Counter(); bad = collections.Counter()
for i,b in enumerate(B):
    if b[1] != "torus": continue
    x = [fr(h) for h in b[2:]]; stored = [fr(h) for h in H[i][3].split(",")]
    w1, w2 = torus(x, stored, F(1)), torus(x, stored, F(2))
    moved = H[i][2] != Bs[i][2]
    if w1 != w2: tot["unjudged(lever)"] += 1; continue
    tot["judged"] += 1; tot["moved"] += moved
    for who, o in (("head",H[i][2]),("base",Bs[i][2])):
        if o != w1: bad[(who, "moved" if moved else "unmoved", "want "+w1, "got "+o)] += 1
print(dict(tot))
for k,v in sorted(bad.items()): print(v,k)
