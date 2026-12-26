import sys,collections,re
def load(f): return {q[0]['seed']:q for q in map(eval,open(f))}
def cls(w): return 'built' if w=='OK' else 'BASE' if w.startswith('BASE') else 'REF' if w.startswith('REF') else w[:12]
if __name__!="__main__": sys.argv=["",*sys.argv[1:]]
a,b=load(sys.argv[1]),load(sys.argv[2]); c=collections.Counter(); ex=collections.defaultdict(list)
for k in a.keys()&b.keys():
    p,q=a[k],b[k]; m=lambda w:re.sub(r'refused at .*?: ','refused: ',re.sub(r'-?\d[\d.e-]*','#',w))[:150]
    t=(q[1],cls(p[3]),cls(q[3])); c[t]+=1; ex[t].append((k,round(q[2],4),m(q[3])[12:130] if t[1]!=t[2] else ''))
print(len(a.keys()&b.keys()),'scenes: judged, first, second')
for t,n in sorted(c.items()): print(n,*t, ex[t][:40] if t[1]!=t[2] or (t[0]=='crosses' and 'built' in t) else '')
