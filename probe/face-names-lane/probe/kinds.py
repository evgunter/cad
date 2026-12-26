import re,collections
kern={}
for i in range(4):
    t=None
    for l in open(f"wl{i}.kern"):
        if l.startswith("== "): t=l[3:].strip()
        else: kern[t]=l.strip()
C=collections.Counter(); ex={}; ok=0; tot=0; names=collections.Counter()
for i in range(4):
    for d in open(f"wl{i}.out").read().split("\n== "):
        d=d.lstrip("= ").strip()
        if not d.startswith("w"): continue
        tot+=1; t=d.split("\n")[0].strip(); 
        if "PANIC" in d.split("\n")[1:2][0:1] or "\nPANIC" in d: C["PANIC | "+re.sub(r"\d+","n",kern[t])[:60]]+=1; ex.setdefault("PANIC",t); continue
        last=[l for l in d.split("\n") if re.match(r"\d+ (intersect|union|prism)",l)]
        f=[l for l in last if "FAILS" in l]
        if not f: ok+=1; continue
        l=f[0]; k=l.split("FAILS ")[1]
        k=re.sub(r"(Edge|Face|Vertex|RecipeNode)\w*\(.*?\)","K",k); k=re.sub(r"\d+","n",k)
        head="Naming: "+k[:110] if k.startswith("Naming") else k[:70]
        step="last" if " intersect" in l else "union"
        mp=re.search(r"mp=(\w+)",kern[t]); C[(step,head,"mp="+(mp.group(1) if mp else "-"))]+=1; ex.setdefault((step,head),t)
print(tot,"docs",ok,"ok")
for k,n in C.most_common(40): print(n,k,ex.get(k[:2] if isinstance(k,tuple) else k))
