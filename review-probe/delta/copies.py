import sys, os, collections
d=sys.argv[1]; c=collections.Counter(); s=collections.Counter(); acc=collections.Counter()
for fn in os.listdir(d):
    for line in open(os.path.join(d, fn), errors="replace"):
        p=line.rstrip("\n").split("\t",3)
        if len(p)<4: continue
        if p[2]=="copy": c[(p[0],p[1])]+=1
        if p[2]=="split-begin": s[(p[0],p[1])]+=1
        if p[2]=="accounted": acc[p[3][:40]]+=1
tot=0
for k,v in sorted(c.items()):
    if s[k]: print(v, k[0], k[1], sep="\t"); tot+=v
print("TOTAL rows", tot, "splits", sum(s.values()), "accounted", dict(acc), file=sys.stderr)
