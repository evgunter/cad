"""Reads the instrumented gate's dump: how far each free datum stands from its piece."""
import sys,re,collections,math
def num(s):
    v=[float(x) for x in re.findall(r"-?\d+\.?\d*(?:e-?\d+)?",s)]
    return v[0] if v else math.nan
d=collections.defaultdict(list)
for f in sys.argv[1:]:
    for l in open(f,errors="ignore"):
        c=l.rstrip("\n").split("\t")
        if len(c)!=6: continue
        l0,h0,l1,h1,far=map(num,c[1:])
        if any(map(math.isnan,(l0,h0,l1,h1,far))): continue
        gap=math.hypot(max(l0,-h0,0),max(l1,-h1,0)); size=max(math.hypot(h0-l0,h1-l1),1e-300)
        d[c[0]].append((gap,gap/size,far))
print("kind n | on the piece | gap<=piece size | gap: median,99%,max (m) | farthest coordinate (m) | held past 1 km")
for k,v in sorted(d.items()):
    g=sorted(x[0] for x in v); n=len(v)
    print(k,n,"| %.1f%% | %.1f%% |"%(100*sum(x[0]<=1e-9 for x in v)/n,100*sum(x[1]<=1 for x in v)/n),"%.3g, %.3g, %.3g"%(g[n//2],g[int(.99*n)],g[-1]),"| %.3g |"%max(x[2] for x in v),sum(x[2]>1000 for x in v))
