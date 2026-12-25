import re,sys
# argv: axis1 v1 axis2 v2
p0=[float(x) for x in sys.argv[1].split(',')]; p1=[float(x) for x in sys.argv[2].split(',')]
import math
d=[b-a for a,b in zip(p0,p1)]; n=math.sqrt(sum(x*x for x in d)); d=[x/n for x in d]
def at(p):
    v=[a-b for a,b in zip(p,p0)]; t=sum(a*b for a,b in zip(v,d)); return t, math.sqrt(max(0,sum(a*a for a in v)-t*t))
R=re.compile(r"(EdgeKey\(\w+\)) \[([^\]]*)\]-\[([^\]]*)\]")
def on(m):
    P=[[float(x) for x in m[k].split(',')] for k in (2,3)]
    a,b=at(P[0]),at(P[1])
    if a[1]<2e-3 and b[1]<2e-3: return "%s %g..%g"%(m[1][8:-1],round(a[0],3),round(b[0],3))
def ed(m): return on(m) or "off"
seen=set()
for l in sys.stdin:
    if l.startswith((" JUDGE"," STEP")): print(l.rstrip()); seen=set(); continue
    if not l.startswith("  "): continue
    if l.startswith("  LOST"):
        head,rest=l.split("::",1); b=re.findall(r"EdgeKey\((\w+)\)",head); es=[]
        for m in R.finditer(rest):
            o=on(m)
            if o: es.append(o+("*" if m[1][8:-1] in b else ""))
        if es: print("   LOST",re.sub(r" borders.*","",head[7:]),"|",", ".join(es))
        continue
    ms=list(R.finditer(l))
    if any(on(m) for m in ms):
        t="   "+l.split()[0]+" "+(l.split()[1] if "GERM" in l or "ALONG" in l else "")+" "+" | ".join(ed(m) for m in ms)
        if t not in seen: print(t); seen.add(t)
