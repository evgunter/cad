import sys,collections
from an import load
m,Nm=load(sys.argv[1]); h,Nh=load(sys.argv[2])
import re
def cls(v): 
    if v[0]=="OK": return "OK"
    return v[0]+": "+re.sub(r"\d+v\d+","K",re.sub(r"ordinal.*?\}","",v[1]))[:95]
t=collections.Counter(); ex=collections.defaultdict(set); same=chg=0; changed=[]; lost=0
for id in h:
    if id not in m: continue
    def flat(d):
        o={}
        for (k,x),v in d[id].items(): o[(k,x)]=v[0]
        return o
    a,b=flat(m),flat(h)
    keys=set(a)|set(b)
    for k in sorted(keys):
        pa=a.get(k) or a.get((k[0],"-")); pb=b.get(k) or b.get((k[0],"-"))
        if k[1]=="-" and any(q[0]==k[0] and q[1]!="-" for q in keys): continue
        if pa is None or pb is None: continue
        c=(cls(pa),cls(pb)); t[c]+=1; ex[c].add(id)
        if pa[0]==pb[0]=="OK":
            if pa[3]==pb[3]: same+=1
            else: chg+=1; changed.append((id,k))
for c,n in t.most_common(): print(n,len(ex[c]),c,sorted(ex[c])[:12])
print("OK on both: same",same,"changed",chg,changed[:20])
