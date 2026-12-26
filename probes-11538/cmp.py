import sys
def rd(f): return dict(l.rstrip().split(' => ',1) for l in open(f) if ' => ' in l)
a,b=rd(sys.argv[1]),rd(sys.argv[2])
def st(p): return 'B' if 'BUILDS' in p and not any(w in p for w in('WRONG','RED','OFF','NOT-F')) else 'WRONG' if 'BUILDS' in p else 'R' if 'REFUSES' in p else '-'
from collections import Counter
c=Counter()
for k in b:
    if k not in a: continue
    for i,(x,y) in enumerate(zip(a[k].split(' || '),b[k].split(' || '))):
        c[('native','step')[i],st(x),st(y)]+=1
        if st(x)!=st(y) and st(x) in('B','WRONG') or st(y)=='WRONG': print('LOST/WRONG',k,'\n  main',x[:300],'\n  head',y[:300])
for k,v in sorted(c.items()): print(k,v)
