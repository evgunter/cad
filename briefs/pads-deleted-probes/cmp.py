import sys
from collections import Counter
b=[l.rstrip("\n").split("\t") for l in open(sys.argv[1])]; h=[l.rstrip("\n").split("\t") for l in open(sys.argv[2])]
assert len(b)==len(h)
tot=Counter(); diff=Counter(); cost={}
for x,y in zip(b,h):
    assert x[:13]==y[:13]
    fam=x[0]; tot[fam]+=1
    c=cost.setdefault(fam,[0,0,0,0]); c[0]+=int(x[14]); c[1]+=int(y[14]); c[2]+=int(x[15]); c[3]+=int(y[15])
    if x[13]!=y[13]:
        diff[(fam, x[13], '->', y[13], 'scale '+x[12])]+=1
print("poses", dict(tot))
print("class counts head", Counter((y[0], y[13].split(' tangency')[0] if y[13].startswith('built') else y[13]) for y in h).most_common(14))
for fam,c in cost.items(): print(fam, "ruling verdicts base/head", c[0], c[1], "ruling escalations base/head", c[2], c[3])
print("DIFFER", sum(diff.values()))
for k,v in diff.most_common(40): print("  ", v, k)
