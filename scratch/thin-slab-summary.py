import sys,re,ast,collections
from decimal import Decimal as Dc
from fractions import Fraction as F
src=open('scratch/thin-slab-oracle.py').read().split("for l in open(sys.argv[1])")[0]
exec(src)
cache={}; tab=collections.defaultdict(list); bad=[]; slab=None; mir=False; f64=True
for l in open(sys.argv[1],errors='replace'):
    if l.startswith("MIRR"): mir=True
    if l.startswith("SLAB"):
        m=re.match(r"SLAB (\w+) f=(\S+) h=(\S+) o=(.*)",l); f64=m[1]=="f64"
        x=re.search(r"x: ([-\d.e]+)",m[4]); slab=(m[2],m[3],"mirror" if mir else {"0.0":"built/turned","100.0":"100 out"}.get(x and x[1],"nondyadic")); mir=False
    if not l.startswith("PART") or not f64: continue
    l=l.strip()
    if not l.endswith("]"): continue
    if l not in cache:
        g=lambda k,e:re.search(k+"=(.*?)"+e,l).group(1)
        esc=F(float(re.search(r"band=\(.*?,(.*?)\)",l).group(1)))
        ends=[mid(r) for r in ast.literal_eval(g("ends"," plane"))]
        raw=re.search(r"verts=(.*)$",l).group(1)
        o=quad([mid(r[1]) for r in ast.literal_eval(re.sub(r"VertexKey\((\w+)\)",r"'\1'",raw))])
        p,q=ends[0],ends[-1]
        d=D(min(pttri2(p,t) if len(ends)==1 else segtri2(p,q,t) for t in(o[:3],(o[0],o[2],o[3])))).sqrt()
        cache[l]=(float(d/D(esc)-1),re.match(r"[A-Za-z]+",g("read"," band="))[0],re.sub(r"FaceKey\((\w+)\)",r"\1",g("pair"," mine")))
    x,rd,pr=cache[l]
    tab[rd].append(x)
    if (rd=="Clear" and x<0) or (rd=="InBand" and x>=0) or (rd not in("Clear","InBand") and abs(x)>1e-4): bad.append((rd,slab,pr,"%.3e"%x))
for k,v in tab.items(): print(k,len(v),"rel to Ke: min %.3e max %.3e"%(min(v),max(v)))
c=collections.Counter(bad); print("off the oracle:",len(c)); [print("  ",n,b) for b,n in sorted(c.items(),key=str)[:40]]
