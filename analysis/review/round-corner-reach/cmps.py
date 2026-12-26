import sys,collections
from cmp import load,cls
a,b=load(sys.argv[1]),load(sys.argv[2]); c=collections.Counter(); ex=collections.defaultdict(list)
key=lambda s:{k:v for k,v in s.items() if k!='seed'}
for k in a.keys()&b.keys():
    if key(a[k][0])==key(b[k][0]): t=(b[k][1],cls(a[k][3]),cls(b[k][3])); c[t]+=1; ex[t].append(k)
print(sum(c.values()),'identical'); [print(n,*t,ex[t][:6]) for t,n in sorted(c.items()) if t[1]!=t[2]]
