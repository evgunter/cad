import sys, collections
from oracle import *
def cls(m, eps, K=10): return 'Z' if m <= eps else ('B' if m < K*eps else 'P')
B = [l.split() for l in open(sys.argv[1])]
H = [l.rstrip("\n").split("\t") for l in open(sys.argv[2])]
Bs = [l.rstrip("\n").split("\t") for l in open(sys.argv[3])]
tot = collections.Counter(); bad = collections.Counter(); ex = {}
for i,b in enumerate(B):
    if b[1] != "cyl": continue
    x = [fr(h) for h in b[2:]]; stored = [fr(h) for h in H[i][3].split(",")]
    eps = x[0]; q = x[1:4]; n = x[4:7]; r = x[16]; lever = x[20]; o = stored[0:3]; a = stored[3:6]
    c = dot(a,n)
    # the ruled lane, judged only where the tilt is negligible beside eps at 1000 levers
    if abs(c)*(lever+r)*100 > eps/100: continue
    d = dot(sub(o,q), n); m = r - abs(d)
    k = cls(abs(m), eps)
    want = "TangentLine" if k == 'Z' else "Escalated:pc_parallel_gap" if k == 'B' else ("ParallelLines" if m > 0 else "Empty")
    T = float(fsqrt(dot(sub(q,o),sub(q,o))))
    tb = "T<1e2" if T < 1e2 else "T<1e4" if T < 1e4 else "T<1e6"
    e = min(abs(abs(m)/eps - 1), abs(abs(m)/(10*eps) - 1)); eb = "edge<10%" if e < 0.1 else "clear"
    tot[tb] += 1
    for who, o_ in (("head",H[i][2]),("base",Bs[i][2])):
        if o_ != want:
            kk = (who, tb, eb, "want "+want, "got "+o_); bad[kk] += 1; ex.setdefault(kk, (b[0], "%.3e" % float(m), "eps %.0e" % float(eps), "T %.3g" % T))
print(dict(tot))
for k,v in sorted(bad.items()): print(v,k,ex[k])
