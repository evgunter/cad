import sys,collections,re
def load(f):
    d={}
    for l in open(f): q=eval(l); d.setdefault(q[0]['seed'],{})[q[1] if q[1] in('crosses','clear') else 'bare']=q
    return d
a,b=load(sys.argv[1]),load(sys.argv[2]); c=collections.Counter(); ex=collections.defaultdict(list)
cl=lambda q: 'none' if q is None else q[3][:3].strip()
for s in a.keys()&b.keys():
    for k in('bare','crosses','clear'):
        p,q=a[s].get(k),b[s].get(k)
        if p or q: t=(k,(q or p)[1] if k=='bare' else '',cl(p),cl(q)); c[t]+=1; ex[t].append((s,(q or p)[2] if k=='bare' else round((q or p)[2],3)))
print(len(a.keys()&b.keys()),'shapes; what, share, main, here')
for t,n in sorted(c.items()): print(n,*t,ex[t][:7])
